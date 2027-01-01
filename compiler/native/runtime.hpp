#pragma once
// Nexa native ABI. Generated functions use typed values and direct C++ control flow.
#include <algorithm>
#include <atomic>
#include <cctype>
#include <charconv>
#include <cmath>
#include <cstdint>
#include <fstream>
#include <filesystem>
#include <type_traits>
#include <functional>
#include <future>
#include <iostream>
#include <iterator>
#include <limits>
#include <map>
#include <memory>
#include <mutex>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <variant>
#include <vector>
using std::string;
using I = std::int64_t;
using Failure = std::runtime_error;
struct Object;
using Ref = std::shared_ptr<Object>;
using Text = std::shared_ptr<const string>;
struct V {
    std::variant<I,double,bool,Text,Ref,std::monostate> data{I(0)};
    V()=default;
    explicit V(I i):data(i){}
    explicit V(bool b):data(b){}
    explicit V(double d):data(d){if(!std::isfinite(d))throw Failure("non-finite number");}
    explicit V(Text t):data(std::move(t)){}
    explicit V(Ref r):data(std::move(r)){}
    template<class T> bool is() const {return std::holds_alternative<T>(data);}
    template<class T> const T& as() const {
        if(!is<T>())throw Failure("unexpected value type");
        return std::get<T>(data);
    }
    const string& text()const{return *as<Text>();}
    double real()const{return is<I>()?double(as<I>()):as<double>();}
    Object& obj()const{return *as<Ref>();}
};
using Args=std::vector<V>;
using Body=V(*)(const Args&);
using Closure=V(*)(const Args&,const Args&);
enum Kind {Array,Map,Instance,Callable,Task};
struct Object {
    Kind kind;
    string type,type_args;
    Args items;
    std::map<string,V> fields;
    Closure fn=nullptr;
    size_t arity=0;
    std::future<V> task;
    std::mutex wait_lock;
    explicit Object(Kind k):kind(k){}
};
V txt(string s){return V(std::make_shared<const string>(std::move(s)));}
V number(const string& s){
    size_t n=0;
    if(s.find_first_of(".eE")!=string::npos){
        double x=std::stod(s,&n);
        if(n!=s.size())throw Failure("invalid float");
        return V(x);
    }
    I x=std::stoll(s,&n);
    if(n!=s.size())throw Failure("invalid integer");
    return V(x);
}
bool truth(const V& v){return v.is<bool>()?v.as<bool>():v.as<I>()!=0;}

// Reference counting handles acyclic objects immediately. For a tracing pass,
// subtract internal edges and the collector's snapshot from each use count.
// Roots include stack locals, temporaries and references owned by other threads.
struct Heap {
    std::vector<std::weak_ptr<Object>> tracked;
    size_t limit=512;
    size_t reclaimed=0;
    size_t collect(){
        std::vector<Ref> nodes;
        std::unordered_map<Object*,size_t> index;
        for(auto& weak:tracked)if(auto p=weak.lock()){
            index[p.get()]=nodes.size();nodes.push_back(std::move(p));
        }
        std::vector<long> internal(nodes.size());
        std::vector<bool> marked(nodes.size());
        std::vector<size_t> work;
        auto edges=[&](size_t i,auto visit){
            auto edge=[&](const V& v){
                if(!v.is<Ref>())return;
                auto it=index.find(v.as<Ref>().get());
                if(it!=index.end())visit(it->second);
            };
            for(auto& v:nodes[i]->items)edge(v);
            for(auto& kv:nodes[i]->fields)edge(kv.second);
        };
        for(size_t i=0;i<nodes.size();++i)edges(i,[&](size_t j){++internal[j];});
        auto mark=[&](size_t i){if(!marked[i]){marked[i]=true;work.push_back(i);}};
        for(size_t i=0;i<nodes.size();++i)if(nodes[i].use_count()>internal[i]+1)mark(i);
        while(!work.empty()){auto i=work.back();work.pop_back();edges(i,mark);}
        tracked.clear();
        size_t dead=0;
        for(size_t i=0;i<nodes.size();++i){
            if(marked[i])tracked.push_back(nodes[i]);
            else {nodes[i]->fields.clear();nodes[i]->items.clear();++dead;}
        }
        limit=512+tracked.size()*2;
        reclaimed+=dead;
        return dead;
    }
    Ref alloc(Kind kind){
        if(tracked.size()>=limit)collect();
        auto p=std::make_shared<Object>(kind);
        tracked.push_back(p);
        return p;
    }
};
thread_local Heap heap;
V array_value(Args items){
    auto p=heap.alloc(Array);p->items=std::move(items);return V(p);
}
V closure(Args captures,size_t count,Closure fn){
    auto p=heap.alloc(Callable);p->fn=fn;p->items=std::move(captures);p->arity=count;return V(p);
}
V invoke(const V& v,const Args& args){
    auto& o=v.obj();
    if(!o.fn||args.size()!=o.arity)throw Failure("invalid closure call");
    return o.fn(o.items,args);
}
std::atomic<unsigned> active{0};
std::mutex sharing;
template<class F> V submit(F fn){
    auto p=heap.alloc(Task);
    std::lock_guard<std::mutex> guard(sharing);
    if(active>=64)throw Failure("too many active native tasks");
    ++active;
    try{
        p->task=std::async(std::launch::async,[fn=std::move(fn)](){
            struct End{~End(){heap.collect();--active;}} end;
            return fn();
        });
    }catch(...){--active;throw;}
    return V(p);
}
template<class F> V attempt(F fn){
    auto result=heap.alloc(Map);
    try{
        result->fields["value"]=fn();
        result->fields["ok"]=V(true);
    }catch(const std::exception& e){
        result->fields["ok"]=V(false);
        result->fields["error"]=txt(e.what());
    }
    return V(result);
}
V wait_task(const V& v){
    auto& o=v.obj();
    std::unique_lock<std::mutex> lock(o.wait_lock);
    if(o.kind!=Task||!o.task.valid())throw Failure("invalid or reused task");
    auto future=std::move(o.task);lock.unlock();return future.get();
}
string escaped(const string& s){
    string out="\"";
    for(char c:s){
        switch(c){
            case '\n':out+="\\n";break;
            case '\r':out+="\\r";break;
            case '\t':out+="\\t";break;
            case '"':case '\\':out+='\\';out+=c;break;
            default:
                if((unsigned char)c<32){
                    const char* hex="0123456789abcdef";
                    out+="\\u00";out+=hex[c>>4];out+=hex[c&15];
                }else out+=c;
        }
    }
    return out+"\"";
}
string render(const V& v,unsigned depth=0){
    if(v.is<std::monostate>())return "null";
    if(depth>48)throw Failure("cyclic or deeply nested output");
    if(v.is<I>())return std::to_string(v.as<I>());
    if(v.is<bool>())return v.as<bool>()?"true":"false";
    if(v.is<Text>())return depth?escaped(v.text()):v.text();
    if(v.is<double>()){
        char b[64];auto end=std::to_chars(b,b+64,v.as<double>(),std::chars_format::general);
        if(end.ec!=std::errc())throw Failure("cannot format float");
        string formatted(b,end.ptr);
        if(depth&&formatted.find_first_of(".eE")==string::npos)formatted+=".0";
        return formatted;
    }
    auto& o=v.obj();
    if(o.kind==Instance&&o.fields.empty()&&o.type.find('.')!=string::npos)
        return depth?escaped(o.type):o.type;
    bool arr=o.kind==Array;
    if(o.kind==Callable||o.kind==Task)throw Failure("unprintable value");
    string out=arr?"[":"{";
    auto append=[&](const string& s){if(out.size()>1)out+=",";out+=s;};
    for(auto& v:o.items)append(render(v,depth+1));
    for(auto& kv:o.fields)append(escaped(kv.first)+":"+render(kv.second,depth+1));
    return out+(arr?"]":"}");
}
void output(const V& v){std::cout<<render(v)<<'\n';}

I checked_int(char op,I a,I b){
    constexpr I lo=std::numeric_limits<I>::min(),hi=std::numeric_limits<I>::max();
    if(op=='+'){
        if((b>0&&a>hi-b)||(b<0&&a<lo-b))throw Failure("overflow");
        return a+b;
    }
    if(op=='-'){
        if((b<0&&a>hi+b)||(b>0&&a<lo+b))throw Failure("overflow");
        return a-b;
    }
    if(op=='*'){
        if((a>0&&((b>0&&a>hi/b)||(b<0&&b<lo/a)))||
           (a<0&&((b>0&&a<lo/b)||(b<0&&a<hi/b))))throw Failure("overflow");
        return a*b;
    }
    if(!b||(a==lo&&b==-1))throw Failure("invalid division");
    return a/b;
}
template<class T> V numeric(const string& op,T a,T b){
    if(op=="==")return V(a==b);
    if(op=="!=")return V(a!=b);
    if(op=="<")return V(a<b);
    if(op==">")return V(a>b);
    if(op=="<=")return V(a<=b);
    if(op==">=")return V(a>=b);
    if constexpr(std::is_same_v<T,I>)return V(checked_int(op.at(0),a,b));
    else return V(op=="+"?a+b:op=="-"?a-b:op=="*"?a*b:a/b);
}
V binary(const string& op,const Args& args){
    auto& a=args.at(0);auto& b=args.at(1);
    if(a.is<I>()&&b.is<I>())return numeric(op,a.as<I>(),b.as<I>());
    if(a.is<double>()||b.is<double>())return numeric(op,a.real(),b.real());
    if(op=="+")return txt(a.text()+b.text());
    if(op!="=="&&op!="!=")throw Failure("unexpected operands");
    bool equal=a.is<Text>()?a.text()==b.text():a.as<bool>()==b.as<bool>();
    return V(equal==(op=="=="));
}
struct Proc{size_t arity;Body body;};
std::map<string,Proc>& functions(){static std::map<string,Proc> table;return table;}
struct Register{
    Register(const string& name,size_t n,Body body){
        if(!functions().emplace(name,Proc{n,body}).second)throw Failure("duplicate function "+name);
    }
};
struct Type;
std::map<string,const Type*>& types(){static std::map<string,const Type*> table;return table;}
struct Type{
    string name,parent,contract,spec;
    std::vector<string> fields;
    bool interface_type;
    Type(string n,string base,string iface,std::vector<string> names,bool is_interface=false,string params=""):
        name(n),parent(base),contract(iface),spec(params),fields(std::move(names)),interface_type(is_interface){
        if(!types().emplace(n,this).second)throw Failure("duplicate type "+n);
    }
};
std::vector<const Type*> lineage(string name){
    std::vector<const Type*> result;
    while(!name.empty()){
        auto it=types().find(name);
        if(it==types().end()||result.size()>=types().size())throw Failure("invalid inheritance "+name);
        result.push_back(it->second);name=it->second->parent;
    }
    return result;
}
bool isa(const V& v,const string& type){
    if(!v.is<Ref>()||v.obj().kind!=Instance)return false;
    for(auto* t:lineage(v.obj().type))if(t->name==type||t->contract==type)return true;
    return false;
}
V checked(const string& name,const V& v){
    if(name=="int"?v.is<I>():name=="float"?v.is<double>():name=="string"?v.is<Text>():
       name=="bool"?v.is<bool>():name=="array"?(v.is<Ref>()&&v.obj().kind==Array):
       types().count(name)?isa(v,name):true)return v;
    throw Failure("expected "+name);
}
#include "types.hpp"
V field(const V& v,const string& key){
    auto& fields=v.obj().fields;
    auto it=fields.find(key);
    if(it==fields.end())throw Failure("missing field "+key);
    return it->second;
}
V index_value(const Args& args){
    auto& a=args.at(0);auto& k=args.at(1);
    if(k.is<Text>())return field(a,k.text());
    auto idx=k.as<I>();auto& items=a.obj().items;
    if(idx<0||size_t(idx)>=items.size())throw Failure("array index");
    return items[size_t(idx)];
}
V call(string key,const Args& args,const string& module="");
V method(const string& name,const Args& args){
    for(auto t:lineage(args.at(0).obj().type)){
        auto key=t->name+"."+name;
        if(functions().count(key))return call(key,args);
    }
    return call(name,args);
}
V source;
namespace fs=std::filesystem;
fs::path root;
string read_source(const fs::path& path){
    std::ifstream in(path,std::ios::binary);
    if(!in)throw Failure("cannot read source");
    string s(std::istreambuf_iterator<char>(in),{});
    for(size_t i=0;(i=s.find("\r\n",i))!=string::npos;)s.erase(i,1);
    return s;
}
V imported(const string& name){
    static size_t bytes=0;
    auto path=fs::u8path(name);
    if(root.empty()||path.is_absolute()||path.has_root_name()||path.extension()!=".nx"||
        name.find_first_of("\\:")!=string::npos||name.find('\0')!=string::npos)throw Failure("invalid import path");
    auto file=fs::canonical(root/path);
    auto relative=file.lexically_relative(root);
    if(relative.empty()||*relative.begin()==".."||!fs::is_regular_file(file))throw Failure("import outside source directory");
    if(fs::file_size(file)>1048576-bytes)throw Failure("import budget");
    auto data=read_source(file);bytes+=data.size();
    return txt(std::move(data));
}
struct Utf8 {
    std::vector<size_t> offsets;
    size_t size;
    explicit Utf8(const string& s):size(s.size()){
        for(size_t i=0;i<s.size();++i){
            if((static_cast<unsigned char>(s[i])&192)==128){
                if(offsets.empty()){for(size_t k=0;k<i;++k)offsets.push_back(k);}
            }else if(!offsets.empty())offsets.push_back(i);
        }
        if(!offsets.empty()){size=offsets.size();offsets.push_back(s.size());}
    }
    size_t pos(size_t n)const{return offsets.empty()?n:offsets.at(n);}
};
const Utf8& utf8(const V& v){
    static const Utf8 main_text(source.is<Text>()?source.text():"");
    if(source.is<Text>()&&v.as<Text>()==source.as<Text>())return main_text;
    thread_local Utf8 temp("");
    temp=Utf8(v.text());return temp;
}
#include "science.hpp"
#include "json.hpp"
V builtin(const string& key,const Args& a){
    auto arity=[&](size_t count){if(a.size()!=count)throw Failure("arity of "+key);};
    if(key=="input"){arity(0);return source;}
    if(key=="map"||key=="std.map.empty"){arity(0);return V(heap.alloc(Map));}
    if(key=="std.gc.collect"){arity(0);return V(I(heap.collect()));}
    if(key=="std.gc.reclaimed"){arity(0);return V(I(heap.reclaimed));}
    if(a.empty())throw Failure("unknown function or missing arguments "+key);
    auto& x=a[0];
    if(key=="std.json.parse"||key=="json_parse"){arity(1);return Json{x.text()}.parse();}
    if(key=="std.json.stringify"||key=="json_stringify"){arity(1);return txt(render(x,1));}
    if(key=="std.json.is_null"){arity(1);return V(x.is<std::monostate>());}
    if(key.rfind("std.tensor.",0)==0||key.rfind("std.ai.",0)==0||key=="std.data.column")
        return science::apply(key,a);
    if(key=="std.source.read"){arity(1);return imported(x.text());}
    if(key=="await"){arity(1);return wait_task(x);}
    if(key=="str"||key=="std.convert.string"){arity(1);return txt(render(x));}
    if(key=="std.convert.float"){arity(1);return V(x.is<Text>()?number(x.text()).real():x.real());}
    if(key=="std.convert.int"){
        arity(1);
        if(x.is<I>())return x;
        if(x.is<Text>())return V(number(x.text()).as<I>());
        double val=x.real();
        if(val<-9223372036854775808.0||val>=9223372036854775808.0)throw Failure("integer overflow");
        return V(I(val));
    }
    if(key=="len"||key=="std.text.len"||key=="std.array.len"||key=="std.map.len"){
        arity(1);
        if(x.is<Text>())return V(I(utf8(x).size));
        return V(I(x.obj().kind==Array?x.obj().items.size():x.obj().fields.size()));
    }
    if(key=="get"||key=="std.map.get"||key=="std.array.get"){arity(2);return index_value(a);}
    if(key=="std.map.has"){arity(2);return V(x.obj().fields.count(a[1].text())!=0);}
    if(key=="std.map.keys"||key=="std.map.values"){
        arity(1);Args items;
        for(auto& [k,v]:x.obj().fields)items.push_back(key=="std.map.keys"?txt(k):v);
        return array_value(std::move(items));
    }
    if(key=="put"||key=="std.map.put"||key=="std.map.link"){
        arity(3);
        if(x.obj().kind!=Map)throw Failure("expected map");
        if(key=="std.map.link"){
            // Explicit mutation for graph edges. Persistent put remains unchanged.
            std::lock_guard<std::mutex> guard(sharing);
            if(active!=0)throw Failure("shared graph mutation during worker execution");
            if(!a[2].is<Ref>()||a[2].obj().kind!=Map)throw Failure("link requires map target");
            x.obj().fields[a[1].text()]=a[2];return x;
        }
        auto out=heap.alloc(Map);out->fields=x.obj().fields;out->fields[a[1].text()]=a[2];
        return V(out);
    }
    if(key=="append"||key=="std.array.append"){
        arity(2);auto items=x.obj().items;items.push_back(a[1]);return array_value(std::move(items));
    }
    if(key=="std.text.slice"||key=="std.array.slice"){
        arity(3);I start=a[1].as<I>(),end=a[2].as<I>();
        if(start<0||end<start)throw Failure("slice bounds");
        if(key=="std.text.slice"){
            auto& u=utf8(x);
            if(size_t(end)>u.size)throw Failure("slice bounds");
            return txt(x.text().substr(u.pos(start),u.pos(end)-u.pos(start)));
        }
        auto& items=x.obj().items;
        if(size_t(end)>items.size())throw Failure("slice bounds");
        return array_value(Args(items.begin()+start,items.begin()+end));
    }
    if(key=="std.array.reverse"){
        arity(1);auto& items=x.obj().items;return array_value(Args(items.rbegin(),items.rend()));
    }
    if(key=="std.array.sum"){
        arity(1);V sum;for(auto& y:x.obj().items)sum=binary("+",{sum,y});return sum;
    }
    if(key=="std.text.utf8"){arity(1);Args bytes;for(unsigned char c:x.text())bytes.emplace_back(I(c));return array_value(bytes);}
    if(key=="std.text.contains"){arity(2);return V(x.text().find(a[1].text())!=string::npos);}
    if(key=="std.text.starts_with"){arity(2);return V(x.text().rfind(a[1].text(),0)==0);}
    if(key=="std.text.ends_with"){
        arity(2);auto& s=x.text();auto& t=a[1].text();return V(s.size()>=t.size()&&s.compare(s.size()-t.size(),t.size(),t)==0);
    }
    if(key=="std.text.trim"){
        arity(1);auto& s=x.text();size_t first=s.find_first_not_of(" \r\n\t");
        return txt(first==string::npos?"":s.substr(first,s.find_last_not_of(" \r\n\t")-first+1));
    }
    if(key=="std.text.lower"||key=="std.text.upper"){
        arity(1);auto s=x.text();
        bool lower=key=="std.text.lower";
        for(size_t i=0;i<s.size();++i){
            unsigned char c=s[i];
            if(c<128)s[i]=char(lower?std::tolower(c):std::toupper(c));
            else if(c==0xc3&&i+1<s.size()){
                unsigned char next=s[++i];
                if(lower&&next>=128&&next<=158&&next!=151)s[i]=char(next+32);
                if(!lower&&next>=160&&next<=190&&next!=183)s[i]=char(next-32);
            }
        }
        return txt(s);
    }
    if(key=="std.text.join"){
        arity(2);string out;bool first=true;
        for(auto& item:x.obj().items){if(!first)out+=a[1].text();out+=item.text();first=false;}
        return txt(out);
    }
    if(key=="std.text.split"||key=="std.text.replace"){
        bool split=key=="std.text.split";arity(split?2:3);
        auto& s=x.text();auto& sep=a[1].text();if(sep.empty())throw Failure("empty separator");
        Args items;string out;size_t pos=0;
        while(true){
            auto at=s.find(sep,pos);auto part=s.substr(pos,at-pos);
            if(split)items.push_back(txt(part));else out+=part;
            if(at==string::npos)break;
            if(!split)out+=a[2].text();pos=at+sep.size();
        }
        return split?array_value(std::move(items)):txt(out);
    }
    if(key=="dot"||key=="std.math.dot"||key=="std.math.multiply"){
        arity(2);auto& left=x.obj().items;auto& right=a[1].obj().items;
        if(left.size()!=right.size())throw Failure("vector length");
        Args items;double sum=0;
        for(size_t i=0;i<left.size();++i){
            double product=left[i].real()*right[i].real();
            if(key=="std.math.multiply")items.emplace_back(product);else sum+=product;
        }
        return key=="std.math.multiply"?array_value(std::move(items)):V(sum);
    }
    if(key=="std.math.min"||key=="std.math.max"||key=="std.math.pow"){
        arity(2);
        if(key=="std.math.pow")return V(std::pow(x.real(),a[1].real()));
        return truth(binary(key=="std.math.min"?"<":">",a))?x:a[1];
    }
    if(a.size()==1){
        if(key=="std.math.abs")return truth(binary("<",{x,V()}))?binary("-",{V(),x}):x;
        if(key=="std.math.sqrt")return V(std::sqrt(x.real()));
        if(key=="std.math.floor")return V(std::floor(x.real()));
        if(key=="std.math.ceil")return V(std::ceil(x.real()));
        if(key=="std.math.round")return V(std::round(x.real()));
        if(key=="sigmoid"||key=="std.math.sigmoid")return V(1.0/(1.0+std::exp(-x.real())));
    }
    throw Failure("unknown function "+key);
}
V call(string key,const Args& args,const string& module){
    if(!module.empty()&&(functions().count(module+key)||types().count(module+key)))key=module+key;
    auto it=functions().find(key);
    if(it!=functions().end()){
        if(it->second.arity!=args.size())throw Failure("arity of "+key);
        static thread_local unsigned depth=0;
        if(depth>=128)throw Failure("native recursion limit");
        struct Guard{unsigned& d;~Guard(){--d;}} guard{depth};
        ++depth;
        return it->second.body(args);
    }
    if(types().count(key)){
        auto chain=lineage(key);auto p=heap.alloc(Instance);p->type=key;size_t i=0;
        for(auto t=chain.rbegin();t!=chain.rend();++t){
            if((*t)->interface_type)throw Failure("cannot construct interface");
            Bindings generic((*t)->spec);
            for(auto& descriptor:(*t)->fields){
                auto pos=descriptor.find(':');
                string field=descriptor.substr(0,pos);
                string annotation=pos==string::npos?"":descriptor.substr(pos+1);
                if(i>=args.size())throw Failure("constructor arity");
                p->fields[field]=generic.verify(annotation,args[i++]);
            }
            if(*t==chain.front())p->type_args=generic.arguments();
        }
        if(i!=args.size())throw Failure("constructor arity");
        return V(p);
    }
    return builtin(key,args);
}
int main(int argc,char** argv){
    try{
        for(auto& kv:types()){
            auto chain=lineage(kv.first);
            if(kv.second->contract.empty())continue;
            auto iface=types().at(kv.second->contract);
            if(!iface->interface_type)throw Failure("expected interface");
            for(auto& method:iface->fields){
                bool found=false;
                for(auto t:chain)if(functions().count(t->name+"."+method))found=true;
                if(!found)throw Failure("missing method "+method);
            }
        }
        string s;
        if(argc==2){
            auto path=fs::canonical(argv[1]);
            root=path.parent_path();
            s=read_source(path);
        }
        if(argc==3&&string(argv[1])=="--input"){
            auto data=read_source(fs::canonical(argv[2]));
            source=Json{data}.parse();
        }else if(argc==1)source.data=std::monostate{};
        else if(argc==2)source=txt(std::move(s));
        else throw Failure("expected --input FILE.json");
        call("main",{});
        heap.collect();
        return 0;
    }catch(const std::exception& e){
        std::cerr<<"Nexa: "<<e.what()<<'\n';
        heap.collect();return 1;
    }
}
