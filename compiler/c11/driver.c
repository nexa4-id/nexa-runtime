#define _POSIX_C_SOURCE 200809L
// Host for the three generated Nexa stages. No temporary files between stages.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifndef _WIN32
#include <sys/stat.h>
#include <unistd.h>
#endif
#ifdef __APPLE__
#include <sys/wait.h>
#endif

void frontend(const char *);
void machine(const char *);
void emit_c(const char *);

static char *data;
static size_t used, capacity;

static void error(const char *message){
    fprintf(stderr,"nexac: %s\n",message);
    exit(1);
}

void emit_bytes(const char *s,size_t n){
    if(n>16777216-used)error("compiler output exceeds 16 MiB");
    if(used+n+1>capacity){
        capacity=(used+n+1)*2;
        data=realloc(data,capacity);
        if(!data)error("out of memory");
    }
    memcpy(data+used,s,n);
    used+=n;
    data[used]=0;
}

static const char *host(void){
#if defined(_WIN64) && defined(_M_X64)
    return "windows-x64";
#elif defined(__linux__) && defined(__x86_64__)
    return "linux-x64";
#elif defined(__linux__) && defined(__aarch64__)
    return "linux-arm64";
#elif defined(__APPLE__) && defined(__aarch64__)
    return "macos-arm64";
#else
    return "";
#endif
}

int main(int argc,char **argv){
    if(argc==2 && !strcmp(argv[1],"--version")){
        puts("nexac 0.29.0-alpha.1");
        return 0;
    }
    const char *target=host(), *output=NULL, *source=NULL;
    int c=0, explicit_target=0;
    for(int i=1;i<argc;i++){
        if(!strcmp(argv[i],"--emit-c"))c=1;
        else if(!strcmp(argv[i],"--target") && i+1<argc){
            target=argv[++i];explicit_target=1;
        }else if(!strcmp(argv[i],"-o") && i+1<argc)output=argv[++i];
        else if(!source && argv[i][0]!='-')source=argv[i];
        else error("invalid argument");
    }
    if(!source || !output || (c && explicit_target))
        error("usage: nexac FILE.nx -o OUTPUT [--target PLATFORM | --emit-c]");
    if(!c && strcmp(target,"windows-x64") && strcmp(target,"linux-x64") &&
       strcmp(target,"linux-arm64") && strcmp(target,"macos-arm64"))
        error("unknown target");
    FILE *in=fopen(source,"rb");
    if(!in)error("cannot read source");
    static char buf[65537];
    size_t n=0;
    int ch,cr=0;
    while((ch=fgetc(in))!=EOF){
        if(cr && ch=='\n'){cr=0;continue;}
        if(!ch || n==65536)error("source exceeds 64 KiB or contains NUL");
        cr=ch=='\r';
        buf[n++]=cr?'\n':(char)ch;
    }
    if(ferror(in))error("source read failed");
    fclose(in);
    if(!c){emit_bytes(target,strlen(target));emit_bytes("\n",1);}
    frontend(buf);
    if(!used)error("empty intermediate representation");
    if(!c && data[used-1]=='\n')data[used-1]=0;
    char *ir=data;
    data=NULL;used=capacity=0;
    if(c)emit_c(ir);else machine(ir);
    free(ir);
    if(!used)error("empty output");
    FILE *out=fopen(output,"wbx");
    if(!out)error("choose a new writable output file");
    int ok=fwrite(data,1,used,out)==used;
    free(data);
#ifndef _WIN32
    if(!c && fchmod(fileno(out),0755))ok=0;
#endif
    if(fclose(out) || !ok){remove(output);error("output write failed");}
#ifdef __APPLE__
    if(!c && !strcmp(target,"macos-arm64")){
        pid_t child=fork();
        if(child==0){
            execl("/usr/bin/codesign","codesign","-s","-","-i","org.nexa.core","--",output,(char *)NULL);
            _exit(1);
        }
        int status;
        if(child<0 || waitpid(child,&status,0)!=child || !WIFEXITED(status) || WEXITSTATUS(status))
            error("ad hoc signing failed");
    }
#endif
    return 0;
}
