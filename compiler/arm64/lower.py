"""Lower the small instruction vocabulary of values.asm to position-independent AArch64.
This build-time tool handles only that file. Unknown instructions stop generation.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "x64/values.asm"
REG = dict(zip("rax rbx rcx rdx rsi rdi r8 r9 r10 r11 r12 r13 r14 r15".split(),
               [9,10,11,12,13,14,15,16,17,19,20,21,22,23]))
REG.update({"rsp":31,"xmm0":0,"xmm1":1,"al":9,"dl":12,"cl":11})
for name, reg in list(REG.items())[:14]:
    REG["e"+name[1:] if name[1].isalpha() else name+"d"] = reg
CC = dict(e=0,z=0,ne=1,nz=1,ae=2,c=2,b=3,s=4,ns=5,o=6,a=8,g=12,l=11)
words, labels, fix, patches = [], {}, [], {}
def put(*items):
    words.extend(items)
def label(name):
    assert name not in labels
    labels[name]=len(words)
def branch(name,cc=None,link=False):
    fix.append((len(words),name,cc,link))
    put(0)
def push(r):
    put(0xf81f0fe0+r)
def pop(r):
    put(0xf84107e0+r)
def move(d,n):
    if d!=n:
        put(0xaa0003e0+(n<<16)+d)
def imm(d,x):
    if x<0:
        assert x==-1
        put(0x92800000+d)
    else:
        assert x<2**32
        put(0xd2800000+(x&65535)*32+d)
        if x>>16:
            put(0xf2a00000+(x>>16)*32+d)
def triple(base,d,n,m):
    put(base+d+32*n+65536*m)
def offset(d,n,k):
    shift = int(abs(k)>4095)
    if shift and k%4096:
        offset(d,n,k-k%4096);offset(d,d,k%4096);return
    put((0xd1000000 if k<0 else 0x91000000)+(shift<<22)+
        ((abs(k)>>(shift*12))<<10)+32*n+d)
def address(s):
    fields=re.split(r"(?=[+-])",s.split("[")[1].split("]")[0])
    r=REG[fields.pop(0)]
    if fields and fields[0][1:] in REG:
        triple(0x8b000000,28,r,REG[fields.pop(0)[1:]])
        r=28
    k=int(fields.pop(0)) if fields else 0
    assert not fields
    return r,k
def width(s):
    if s.startswith("byte") or s in ("al","dl","cl"): return 1
    if s.startswith("dword") or s.startswith("e") or s.endswith("d"): return 4
    return 8
def mem(s,r,read,size=None):
    n,k=address(s)
    assert -256<=k<256
    base={1:0x38000000,4:0xb8000000,8:0xf8000000,16:0x3c800000}[size or width(s)]
    put(base+(read<<22)+((k&511)<<12)+32*n+r)
def src(s,r):
    if "[" in s: mem(s,r,1)
    elif s in REG:return REG[s]
    else:imm(r,int(s[:-1],16) if s.endswith("h") else int(s))
    return r
def dest(s,r):
    if "[" in s:mem(s,r,0)
    else:move(REG[s],r)
def osword(linux,mac):
    if linux!=mac: patches[len(words)]=mac
    put(linux)
def syscall(nlinux,nmac):
    move(27,16)
    osword(0xd2800008+nlinux*32,0xd2800010+nmac*32)
    osword(0xd4000001,0xd4001001)
    move(16,27)
    # Darwin sets carry on failure, Linux returns negative errno.
    # Linux negative return, Darwin carry set. Keep target code sizes identical.
    osword(0xf100001f,0xd503201f)
    patches[len(words)] = "carry"
    branch("nx_fail",4)
def system(key):
    if key=="init":
        put(0xd1008bff + (1<<22)) # sub sp,sp,#34,lsl #12
        offset(20,31,4096)
        offset(21,20,256)
        move(23,21)
        for k in range(0,80,8):mem("[r12+"+str(k)+"]",31,0)
        branch("user_code")
    elif key=="exit":
        move(0,14);syscall(93,1);put(0xd4200000)
    elif key=="raw_alloc":
        imm(0,0);move(1,11);imm(2,3)
        osword(0xd2800443,0xd2820043)
        imm(4,-1);imm(5,0);syscall(222,197)
        move(9,0);put(0xd65f03c0)
    elif key=="raw_free":
        move(0,9);move(1,11);syscall(215,73);put(0xd65f03c0)
    elif key=="read":
        imm(0,0);move(1,13);move(2,14);syscall(63,3);move(9,0)
    elif key=="write":
        imm(0,1);move(1,13);move(2,14);syscall(64,4)
        triple(0xeb000000,31,0,14);branch("nx_fail",1);put(0xd65f03c0)
    else:raise ValueError(key)

def repeat(op):
    # CBZ, loads/stores, ADD and SUB without flags preserve the comparison.
    start=len(words)
    put(0)
    amount=1 if op.endswith("b") else 8
    if op=="stosq": value=9
    else:
        mem("[rsi]",25,1,amount)
        offset(13,13,amount)
        value=25
    if op=="cmpsb":
        mem("[rdi]",26,1,1);triple(0xeb000000,31,25,26)
    else:mem("[rdi]",value,0,amount)
    offset(14,14,amount)
    offset(11,11,-1)
    if op=="cmpsb":put(0x54000041)
    put(0x14000000+((start-len(words))&0x3ffffff))
    words[start]=0xb400000b+(len(words)-start)*32

def convert(op,a="",b="",c=""):
    if op=="jmp":branch(a)
    elif op.startswith("j"):
        if a=="nx_fail" and op=="jo" and words[-1]==0xeb1b035f:
            branch(a,1)
        else:branch(a,CC[op[1:]])
    elif op=="call":
        push(30);branch(a,link=True);pop(30)
    elif op=="ret":put(0xd65f03c0)
    elif op=="push":push(REG[a])
    elif op=="pop":pop(REG[a])
    elif op in ("save_regs","restore_regs"):
        regs=[10,11,12,13,14,15,16,17,19]
        if op=="save_regs":
            for r in regs:push(r)
        else:
            for r in regs[::-1]:pop(r)
    elif op=="lea":
        n,k=address(b);offset(REG[a],n,k)
    elif op=="movdqu":
        if "[" in a:mem(a,REG[b],0,16)
        else:mem(b,REG[a],1,16)
    elif op=="movsd":mem(b,25,1,8);put(0x9e670000+25*32+REG[a])
    elif op=="movapd":put(0x1e604000+REG[b]*32+REG[a])
    elif op=="movq":
        put((0x9e670000 if a.startswith("xmm") else 0x9e660000)+REG[b]*32+REG[a])
    elif op in ("mov","movzx","movsx"):
        if "[" in b and op=="mov":
            mem(b,REG[a],1,width(a))
            return
        n=src(b,25)
        if op=="movsx":put(0x93401c00+n*32+REG[a])
        elif "[" in a:mem(a,n,0,width(a) if "ptr" in a else width(b))
        elif b in ("al","dl","cl") or a.startswith("e") or a.endswith("d"):
            put(0xd3400000+((7 if b in ("al","dl","cl") else 31)<<10)+n*32+REG[a])
        else:dest(a,n)
    elif op in ("cmp","test"):
        n=src(a,25);m=src(b,26)
        triple(0xeb000000 if op=="cmp" else 0xea000000,31,n,m)
    elif op.startswith("set"):
        put(0x9a9f07e0+((CC[op[3:]]^1)<<12)+25);dest(a,25)
    elif op=="cmova":put(0x9a800000+(REG[a]<<16)+(8<<12)+REG[b]*32+REG[a])
    elif op in ("inc","dec","add","sub","and","or","xor","neg"):
        n=src(a,25)
        m=src(b or "1",26)
        if op=="neg":m=n;n=31
        base={"add":0xab,"inc":0xab,"sub":0xeb,"dec":0xeb,"neg":0xeb,
              "and":0xea,"or":0xaa,"xor":0xca}[op]<<24
        bits=width(a)
        if bits==4:base-=0x80000000
        triple(base,25,n,m)
        if op in ("or","xor"):triple(0xea000000,31,25,25)
        dest(a,25)
    elif op in ("shl","shr"):
        n=src(a,25);k=int(b)
        put(0xd3400000+(((64-k)<<16)+((63-k)<<10) if op=="shl" else (k<<16)+(63<<10))+n*32+25)
        dest(a,25)
        if a=="rax":triple(0xea000000,31,25,25)
    elif op=="loop":
        offset(11,11,-1);put(0xb400004b);branch(a)
    elif op in ("rep","repe"):repeat(a)
    elif op=="imul":
        n=REG[b] if c else REG[a];m=src(c or b,25)
        if a=="eax":triple(0x1b007c00,9,n,m)
        else:
            triple(0x9b407c00,26,n,m)
            triple(0x9b007c00,9,n,m)
            put(0x937ffd3b)
            triple(0xeb000000,31,26,27)
    elif op=="cqo":pass
    elif op=="idiv":triple(0x9ac00c00,9,9,REG[a])
    elif op=="div":
        triple(0x9ac00800,25,9,REG[a])
        triple(0x9b008000+9*1024,12,25,REG[a]);move(9,25)
    elif op in ("btc","btr"):
        n=src(a,25);assert b=="63"
        if op=="btc":imm(26,1);triple(0xca000000+(63<<10),25,n,26)
        else:put(0x9240f800+n*32+25)
        dest(a,25)
    elif op=="ucomisd":put(0x1e612000)
    elif op in ("cvtsi2sd","cvttsd2si","cvtsd2si","sqrtsd"):
        base={"cvtsi2sd":0x9e620000,"cvttsd2si":0x9e780000,"cvtsd2si":0x9e600000,"sqrtsd":0x1e61c000}[op]
        put(base+src(b,25)*32+REG[a])
    elif op in ("addsd","subsd","mulsd","divsd"):
        triple({"addsd":0x1e602800,"subsd":0x1e603800,"mulsd":0x1e600800,"divsd":0x1e601800}[op],REG[a],REG[a],REG[b])
    elif op=="system":system(a)
    else:raise ValueError((op,a,b,c))

def replace_body(text,start,end,code):
    left,rest=text.split(start,1)
    _,right=rest.split(end,1)
    return left+start+"\n"+code+"\n"+end+right

def generate():
    s=SOURCE.read_text()
    s=s[s.index("entrypoint nx_init"):]
    s=replace_body(s,"entrypoint nx_init","entrypoint nx_fail","system init")
    s=replace_body(s,"terminate:","entrypoint nx_frame","system exit")
    s=replace_body(s,"save_regs MACRO","trace_range:","raw_alloc:\nsystem raw_alloc\nraw_free:\nsystem raw_free")
    s=replace_body(s,"read_more:","read_count:","system read")
    s=replace_body(s,"output_bytes:","user_code LABEL NEAR","system write")
    s=s.replace("save_regs MACRO","").replace("user_code LABEL NEAR","user_code:")
    for line in s.splitlines():
        line=line.split(";")[0].strip()
        if not line or line=="END":continue
        if line.endswith(":"):label(line[:-1]);continue
        if line.startswith("entrypoint "):label(line.split()[1]);continue
        op,_,args=line.partition(" ")
        try:convert(op,*args.split(","))
        except Exception as e:raise ValueError(line) from e
    for pc,name,cc,link in fix:
        delta=labels[name]-pc
        assert abs(delta)<262144
        if cc is None:words[pc]=(0x94000000 if link else 0x14000000)+(delta&0x3ffffff)
        else:words[pc]=0x54000000+32*(delta&0x7ffff)+cc
    for i in patches:
        if patches[i]=="carry":
            patches[i]=(words[i]&~15)|2
    assert all(0<=x<=0xffffffff for x in words)

def render():
    out=["fn arm_value_symbols(){","    let m=map();"]
    for name,pos in sorted(labels.items()):
        if name.startswith("nx_"):
            out.append(f'    m=put(m,"{name[3:]}",{pos*4});')
    out+=["    return m;","}","fn arm_value_runtime(emit,mac){","    if(emit){"]
    for i in range(0,len(words),48):
        values=[]
        for n,word in enumerate(words[i:i+48],i):
            if n in patches:values.append(f"darwin_word(mac,{word},{patches[n]})")
            else:values.append(str(word))
        out.append("        print(words(["+",".join(values)+"]));")
    out+=["    }",f"    return {len(words)*4};","}"]
    return "\n".join(out)+"\n"

if __name__=="__main__":
    generate()
    print(len(words),"instructions",len(render()),"characters")
    path=ROOT/"machine.nx"
    marker="// Generated by arm64/lower.py"
    old=path.read_text(encoding="utf8").split(marker)[0].rstrip()
    path.write_bytes((old+"\n\n"+marker+"\n"+render()).encode())
