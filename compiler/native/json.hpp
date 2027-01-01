#pragma once
// JSON decoding with bounded nesting and explicit surrogate-pair handling.
struct Json {
    const string& data;
    size_t i=0;
    char peek()const{return i<data.size()?data[i]:0;}
    bool take(char c){if(peek()!=c)return false;++i;return true;}
    void need(char c){if(!take(c))throw Failure("invalid JSON at byte "+std::to_string(i));}
    void space(){while(peek()==' '||peek()=='\r'||peek()=='\n'||peek()=='\t')++i;}
    void digits(){
        if(!std::isdigit((unsigned char)peek()))throw Failure("expected JSON digit");
        while(std::isdigit((unsigned char)peek()))++i;
    }
    unsigned unit(){
        unsigned code=0;
        for(int n=0;n<4;++n){
            int c=std::tolower((unsigned char)peek());
            if(c>='0'&&c<='9')code=code*16+c-'0';
            else if(c>='a'&&c<='f')code=code*16+c-'a'+10;
            else throw Failure("invalid unicode escape");
            ++i;
        }
        return code;
    }
    void unicode(string& s){
        unsigned u=unit();
        if(u>=0xd800&&u<=0xdbff){
            need('\\');need('u');unsigned low=unit();
            if(low<0xdc00||low>0xdfff)throw Failure("invalid low surrogate");
            u=0x10000+((u-0xd800)<<10)+(low-0xdc00);
        }else if(u>=0xdc00&&u<=0xdfff)throw Failure("unpaired surrogate");
        auto tail=[&](unsigned v){s+=char(128|(v&63));};
        if(u<128)s+=char(u);
        else if(u<2048){s+=char(192|(u>>6));tail(u);}
        else if(u<65536){s+=char(224|(u>>12));tail(u>>6);tail(u);}
        else {s+=char(240|(u>>18));tail(u>>12);tail(u>>6);tail(u);}
    }
    string text(){
        need('"');string out;
        while(!take('"')){
            if((unsigned char)peek()<32)throw Failure("invalid JSON string");
            if(!take('\\')){out+=data[i++];continue;}
            auto c=peek();++i;
            switch(c){
                case '"':case '\\':case '/':out+=c;break;
                case 'n':out+='\n';break;
                case 'r':out+='\r';break;
                case 't':out+='\t';break;
                case 'b':out+='\b';break;
                case 'f':out+='\f';break;
                case 'u':unicode(out);break;
                default:throw Failure("invalid JSON escape");
            }
        }
        return out;
    }
    V value(unsigned depth){
        if(depth>48)throw Failure("JSON nesting limit");
        space();
        if(peek()=='"')return txt(text());
        if(take('[')){
            Args out;space();
            if(!take(']')){
                do{out.push_back(value(depth+1));space();}while(take(','));
                need(']');
            }
            return array_value(std::move(out));
        }
        if(take('{')){
            auto obj=heap.alloc(Map);space();
            if(!take('}')){
                do{space();auto key=text();space();need(':');obj->fields[key]=value(depth+1);space();}while(take(','));
                need('}');
            }
            return V(obj);
        }
        if(data.compare(i,4,"null")==0){i+=4;V v;v.data=std::monostate{};return v;}
        if(data.compare(i,4,"true")==0){i+=4;return V(true);}
        if(data.compare(i,5,"false")==0){i+=5;return V(false);}
        auto start=i;take('-');
        if(!take('0'))digits();
        if(take('.'))digits();
        if(take('e')||take('E')){if(!take('-'))take('+');digits();}
        return number(data.substr(start,i-start));
    }
    V parse(){V result=value(0);space();if(i!=data.size())throw Failure("trailing JSON");return result;}
};
