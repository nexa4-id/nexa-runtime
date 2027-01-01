// Single-threaded Core runtime. Collection occurs only at instruction boundaries.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <errno.h>
#include <inttypes.h>
enum { INT, BOOL, REAL, TEXT, ARRAY, MAP, SLOTS=128, LIMIT=65536 };
typedef struct Obj Obj;
typedef struct { int kind; union {int64_t i; double f; Obj *o;}; } V;
struct Obj { Obj *next, *grey; int marked; size_t n, chars; V *items; char *str; };
static Obj *heap;
static V stack[LIMIT];
static int sp, depth;
static size_t allocated;
#ifdef NEXA_STAGE
static const char *stage_input;
extern void emit_bytes(const char *s,size_t n);
#else
static const char *input_path;
#endif
static void fail(const char *s){fprintf(stderr,"%s\n",s);exit(1);}
static void *alloc_mem(size_t n){
    void *p=calloc(1,n?n:1);
    if(!p)fail("out of memory");
    allocated+=n;
    return p;
}
static void mark(V v, Obj **grey){
    if(v.kind<TEXT || v.o->marked)return;
    v.o->marked=1;
    v.o->grey=*grey;
    *grey=v.o;
}
static int64_t collect(void){
    Obj *grey=NULL;
    for(int i=0;i<sp;i++)mark(stack[i],&grey);
    while(grey){
        Obj *p=grey;
        grey=p->grey;
        if(p->items)for(size_t j=0;j<p->n;j++)mark(p->items[j],&grey);
    }
    int64_t count=0;
    Obj **slot=&heap;
    while(*slot){
        Obj *p=*slot;
        if(p->marked){p->marked=0;slot=&p->next;}
        else{
            *slot=p->next;
            free(p->str);free(p->items);free(p);
            count++;
        }
    }
    allocated=0;
    return count;
}
static V integer(int64_t n){V v={INT};v.i=n;return v;}
static V boolean(int n){V v=integer(n!=0);v.kind=BOOL;return v;}
static V real(double n){if(!isfinite(n))fail("invalid float");V v={REAL};v.f=n;return v;}
static V decimal(const char *s){
    errno=0;
    char *end;
    int64_t i=strtoll(s,&end,10);
    if(errno || *end)fail("invalid integer");
    return integer(i);
}
static V object(int kind,size_t n){
    Obj *p=alloc_mem(sizeof(Obj));
    p->next=heap;heap=p;p->n=n;
    if(kind==TEXT)p->str=alloc_mem(n+1);
    else p->items=alloc_mem(n*sizeof(V));
    V v={0};v.kind=kind;v.o=p;return v;
}
static V span(const char *s,size_t n){
    V v=object(TEXT,n);
    memcpy(v.o->str,s,n);
    for(size_t i=0;i<n;i++)if((s[i]&192)!=128)v.o->chars++;
    return v;
}
static V text(const char *s){return span(s,strlen(s));}
static const char *string(V v){if(v.kind!=TEXT)fail("expected text");return v.o->str;}
static int64_t number(V v){if(v.kind!=INT)fail("expected integer");return v.i;}
static double numeric(V v){return v.kind==REAL?v.f:(double)number(v);}
static int truth(V v){if(v.kind==BOOL)return v.i!=0;return numeric(v)!=0;}
static void push(V v){
    if(sp==LIMIT)fail("stack overflow");
    stack[sp++]=v;
    if(allocated>1048576)collect();
}
static V pop(void){if(!sp)fail("empty stack");return stack[--sp];}
static int enter(int n){
    if(++depth>256 || n>SLOTS || sp<n || sp+SLOTS>LIMIT)fail("frame limit");
    int base=sp-n;
    memset(stack+sp,0,(SLOTS-n)*sizeof(V));
    sp=base+SLOTS;
    return base;
}
static void leave(int base){V r=pop();sp=base;depth--;push(r);}
static V local(int base,int i){if(i>=SLOTS)fail("slot limit");return stack[base+i];}
static void store(int base,int i){if(i>=SLOTS)fail("slot limit");stack[base+i]=pop();}
static void array(int n){
    if(n>sp)fail("array size");
    V v=object(ARRAY,n);
    sp-=n;memcpy(v.o->items,stack+sp,n*sizeof(V));push(v);
}
static void display(V v){
#ifdef NEXA_STAGE
#ifdef NEXA_MACHINE
    if(v.kind!=ARRAY)fail("expected machine bytes");
    for(size_t i=0;i<v.o->n;i++){
        int64_t byte=number(v.o->items[i]);
        if(byte<0 || byte>255)fail("invalid machine byte");
        unsigned char b=(unsigned char)byte;
        emit_bytes((const char *)&b,1);
    }
#else
    emit_bytes(string(v),v.o->n);
    emit_bytes("\n",1);
#endif
    return;
#endif
    switch(v.kind){
    case INT: printf("%" PRId64 "\n",v.i);break;
    case REAL: printf("%.15g\n",v.f);break;
    case BOOL: puts(v.i?"true":"false");break;
    case TEXT: puts(string(v));break;
    case ARRAY:
        putchar('[');
        for(size_t i=0;i<v.o->n;i++){
            if(i)putchar(',');
            printf("%" PRId64,number(v.o->items[i]));
        }
        puts("]");
        break;
    default: fail("print expects scalar");
    }
}
static void negate(void){
    V v=pop();
    if(v.kind==REAL){push(real(-v.f));return;}
    if(number(v)==INT64_MIN)fail("overflow");
    push(integer(-v.i));
}
static int64_t checked(int64_t a,int64_t b,char op){
    switch(op){
    case '+':
        if((b>0 && a>INT64_MAX-b)||(b<0 && a<INT64_MIN-b))fail("overflow");
        return a+b;
    case '-':
        if((b<0 && a>INT64_MAX+b)||(b>0 && a<INT64_MIN+b))fail("overflow");
        return a-b;
    case '*':
        if(a>0 ? (b>INT64_MAX/a || b<INT64_MIN/a) :
           a<0 && (b>0 ? a<INT64_MIN/b : b<INT64_MAX/a))fail("overflow");
        return a*b;
    default:
        if(!b || (a==INT64_MIN && b==-1))fail("division error");
        return a/b;
    }
}
static void binary(const char *op){
    V b=pop(),a=pop();
    if(*op=='+' && a.kind==TEXT && b.kind==TEXT){
        V v=object(TEXT,a.o->n+b.o->n);
        memcpy(v.o->str,string(a),a.o->n);
        memcpy(v.o->str+a.o->n,string(b),b.o->n);
        v.o->chars=a.o->chars+b.o->chars;
        push(v);return;
    }
    if(strchr("+-*/",*op)){
        if(a.kind==REAL || b.kind==REAL){
            double x=numeric(a),y=numeric(b);
            if(*op=='/' && !y)fail("division by zero");
            push(real(*op=='+'?x+y:*op=='-'?x-y:*op=='*'?x*y:x/y));
        }else push(integer(checked(number(a),number(b),*op)));
        return;
    }
    int c;
    if(a.kind==TEXT && b.kind==TEXT)c=strcmp(string(a),string(b));
    else if(a.kind==REAL || b.kind==REAL)c=(numeric(a)>numeric(b))-(numeric(a)<numeric(b));
    else if(a.kind==b.kind && a.kind<=BOOL)c=(a.i>b.i)-(a.i<b.i);
    else fail("invalid comparison");
    push(boolean(*op=='='?c==0:*op=='!'?c!=0:*op=='<'?(op[1]?c<=0:c<0):(op[1]?c>=0:c>0)));
}
static V extend(V a,size_t n){
    V v=object(a.kind,a.o->n+n);
    memcpy(v.o->items,a.o->items,a.o->n*sizeof(V));return v;
}
static V lookup(const char *name,V *args){
    V a=args[0],key=args[1];
    if(a.kind==ARRAY){
        int64_t i=number(key);
        if(strcmp(name,"get") || i<0 || (uint64_t)i>=a.o->n)fail("array index");
        return a.o->items[i];
    }
    if(a.kind!=MAP)fail("expected map");
    const char *k=string(key);
    size_t i=0;
    while(i<a.o->n && strcmp(string(a.o->items[i]),k))i+=2;
    int found=i<a.o->n;
    if(!strcmp(name,"std.map.has"))return boolean(found);
    if(!strcmp(name,"get")){
        if(!found)fail("missing key");
        return a.o->items[i+1];
    }
    V v=extend(a,found?0:2);
    v.o->items[i]=key;v.o->items[i+1]=args[2];
    if(!strcmp(name,"std.map.link")){
        free(a.o->items);
        a.o->items=v.o->items;a.o->n=v.o->n;
        v.o->items=NULL;v.o->n=0;
        return a;
    }
    return v;
}
static size_t offset(const char *s,int64_t count){
    if(count<0)fail("negative slice");
    size_t i=0;
    while(count--){
        if(!s[i])fail("slice bounds");
        do{i++;}while((s[i]&192)==128);
    }
    return i;
}
static V apply(const char *name,V *args){
#define IS(s) (!strcmp(name,s))
    if(IS("input")){
#ifdef NEXA_STAGE
        V v=text(stage_input);
#else
        if(!input_path)fail("missing input file");
        FILE *fp=fopen(input_path,"rb");
        if(!fp)fail("open input");
        char *buf=alloc_mem(1048577);
        size_t n=fread(buf,1,1048577,fp);
        if(n>1048576 || ferror(fp) || memchr(buf,0,n))fail("invalid input");
        fclose(fp);
        V v=span(buf,n);free(buf);
#endif
#ifdef NEXA_MACHINE
        V parts[2]={v,text("\n")};
        V lines=apply("std.text.split",parts);
        if(lines.o->n<2)fail("missing Core IR");
        V config=object(ARRAY,2);
        config.o->items[0]=lines.o->items[0];
        memmove(lines.o->items,lines.o->items+1,(lines.o->n-1)*sizeof(V));
        lines.o->n--;
        config.o->items[1]=lines;
        return config;
#else
        return v;
#endif
    }
    if(IS("map"))return object(MAP,0);
    if(IS("std.gc.collect"))return integer(collect());
    V a=args[0];
    if(IS("len")){
        if(a.kind==ARRAY)return integer(a.o->n);
        if(a.kind==MAP)return integer(a.o->n/2);
        string(a);
        return integer(a.o->chars);
    }
    if(IS("str")){
        char buf[64];snprintf(buf,sizeof buf,"%" PRId64,number(a));return text(buf);
    }
    if(IS("get") || IS("put") || IS("std.map.has") || IS("std.map.link"))return lookup(name,args);
    if(IS("append")){
        if(a.kind!=ARRAY)fail("expected array");
        V v=extend(a,1);v.o->items[a.o->n]=args[1];return v;
    }
    if(IS("std.math.sqrt"))return real(sqrt(numeric(a)));
    if(IS("std.array.sum")){
        if(a.kind!=ARRAY)fail("expected array");
        V sum=integer(0);
        for(size_t i=0;i<a.o->n;i++){
            V b=a.o->items[i];
            sum=sum.kind==REAL || b.kind==REAL?real(numeric(sum)+numeric(b)):
                integer(checked(number(sum),number(b),'+'));
        }
        return sum;
    }
    if(IS("std.convert.int"))return decimal(string(a));
    if(IS("std.text.starts_with")){
        const char *prefix=string(args[1]);
        return boolean(!strncmp(string(a),prefix,strlen(prefix)));
    }
    if(IS("std.text.utf8")){
        const unsigned char *s=(const unsigned char *)string(a);
        V bytes=object(ARRAY,a.o->n);
        for(size_t i=0;i<a.o->n;i++)bytes.o->items[i]=integer(s[i]);
        return bytes;
    }
    if(IS("std.text.contains"))return boolean(strstr(string(a),string(args[1]))!=NULL);
    if(IS("std.text.slice")){
        const char *s=string(a);
        int64_t left=number(args[1]),right=number(args[2]);
        if(left<0 || right<left || (uint64_t)right>a.o->chars)fail("slice bounds");
        if(a.o->chars==a.o->n)return span(s+left,right-left);
        size_t start=offset(s,left),end=offset(s,right);
        if(end<start)fail("slice order");
        return span(s+start,end-start);
    }
    if(IS("std.text.split")){
        const char *s=string(a),*sep=string(args[1]),*p;
        size_t step=strlen(sep),n=1;
        if(!step)fail("empty separator");
        for(p=s;(p=strstr(p,sep))!=NULL;p+=step)n++;
        V list=object(ARRAY,n);
        for(size_t i=0;i<n;i++){
            p=strstr(s,sep);
            list.o->items[i]=span(s,p?(size_t)(p-s):strlen(s));
            if(p)s=p+step;
        }
        return list;
    }
    fail("unknown builtin");return integer(0);
#undef IS
}
static void builtin(const char *name,int n){
    if(n>sp)fail("invalid call");
    V result=apply(name,stack+sp-n);
    sp-=n;push(result);
}
static void nx_main(void);
#ifdef NEXA_STAGE
void NEXA_STAGE(const char *source){
    stage_input=source;
    nx_main();
    sp=0;collect();
}
#else
int main(int argc,char **argv){
    input_path=argc>1?argv[1]:NULL;
    nx_main();
    sp=0;collect();
    return 0;
}
#endif
