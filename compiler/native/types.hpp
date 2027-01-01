#pragma once
// Generic arguments bind per invocation, including nested concrete types.
struct Bindings {
    std::vector<string> order;
    std::map<string,string> bounds,actual;
    static std::vector<string> split(const string& text){
        std::vector<string> fields;
        if(text.empty())return fields;
        size_t start=0,level=0;
        for(size_t i=0;i<text.size();++i){
            if(text[i]=='<')++level;
            else if(text[i]=='>'){if(!level)throw Failure("invalid type");--level;}
            else if(!level&&text[i]==','){fields.push_back(text.substr(start,i-start));start=i+1;}
        }
        if(level)throw Failure("incomplete type");
        fields.push_back(text.substr(start));
        return fields;
    }
    explicit Bindings(const string& spec){
        for(auto& p:split(spec)){
            auto pos=p.find(':');auto name=p.substr(0,pos);
            order.push_back(name);
            bounds[name]=pos==string::npos?"":p.substr(pos+1);
        }
    }
    string type_of(const V& v){
        if(v.is<I>())return "int";
        if(v.is<double>())return "float";
        if(v.is<Text>())return "string";
        if(v.is<bool>())return "bool";
        if(!v.is<Ref>())return "null";
        auto& o=v.obj();
        if(o.kind==Instance)return o.type+o.type_args;
        if(o.kind==Array){
            if(o.items.empty())return "array";
            auto t=type_of(o.items.front());
            for(auto& item:o.items)if(type_of(item)!=t)throw Failure("heterogeneous generic array");
            return "array<"+t+">";
        }
        if(o.kind==Callable)return "closure";
        return o.kind==Map?"map":"task";
    }
    void bind(const string& name,const string& type){
        auto& bound=bounds.at(name);
        bool numeric=type=="int"||type=="float";
        if((bound=="number"&&!numeric)||(bound=="scalar"&&!numeric&&type!="string"&&type!="bool"))
            throw Failure("generic bound "+name);
        auto [it,fresh]=actual.emplace(name,type);
        if(!fresh&&it->second!=type)throw Failure("generic type mismatch "+name);
    }
    void match(const string& pattern,const string& type){
        if(bounds.count(pattern)){bind(pattern,type);return;}
        if(pattern==type)return;
        auto left=pattern.find('<'),right=type.find('<');
        if(left==string::npos||right==string::npos||pattern.substr(0,left)!=type.substr(0,right))
            throw Failure("expected "+pattern+", got "+type);
        auto args=split(pattern.substr(left+1,pattern.size()-left-2));
        auto values=split(type.substr(right+1,type.size()-right-2));
        if(args.size()!=values.size())throw Failure("generic arity");
        for(size_t i=0;i<args.size();++i)match(args[i],values[i]);
    }
    V verify(const string& pattern,const V& value){
        if(pattern.empty())return value;
        if(pattern.rfind("array<",0)==0){
            if(!value.is<Ref>()||value.obj().kind!=Array)throw Failure("expected array");
            auto inner=pattern.substr(6,pattern.size()-7);
            for(auto& v:value.obj().items)verify(inner,v);
        }else if(bounds.count(pattern)||pattern.find('<')!=string::npos)match(pattern,type_of(value));
        else if(types().count(pattern))checked(pattern,value);
        else if(pattern!=type_of(value)&&pattern!="array")throw Failure("expected "+pattern);
        else if(pattern=="array")checked(pattern,value);
        return value;
    }
    string arguments(){
        string out;
        for(auto& key:order){
            if(!actual.count(key))throw Failure("cannot infer generic "+key);
            if(!out.empty())out+=",";
            out+=actual.at(key);
        }
        return out.empty()?"":"<"+out+">";
    }
};
