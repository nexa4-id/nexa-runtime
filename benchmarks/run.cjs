// Run from repository root after cargo build --release --locked.
const fs = require('node:fs'), os = require('node:os'), path = require('node:path');
const {spawnSync} = require('node:child_process');
const {performance} = require('node:perf_hooks');
const executable = name => name + (process.platform === 'win32' ? '.exe' : '');
const folder = 'target/benchmark';
fs.mkdirSync(folder, {recursive:true});
const write = (name, data) => {
  const file = path.join(folder,name);
  fs.writeFileSync(file,data);
  return file;
};
const rounds = 9, count = 16, iterations = 50000;
const seeds = Array.from({length:count},(_,i)=>i+1);
const expected = seeds.map(seed=>{
  let x=seed;
  for(let i=0;i<iterations;i++) x=(3*x+1)%1000003;
  return x;
}).join(' ');
const kernel = 'fn mix(x) {\n let i = 0;\n while (i < '+iterations+') {\n'+
' x = x * 3 + 1;\n if (x >= 1000003) { x = x - 1000003; }\n'+
' if (x >= 1000003) { x = x - 1000003; }\n i = i + 1;\n }\n return x;\n}\n';
const serial = write('serial.nx',kernel+'fn main() {\n'+seeds.map(n=>'print(mix('+n+'));').join('\n')+'\n}\n');
const parallel = write('parallel.nx',kernel+'fn main() {\n'+seeds.map(n=>'let t'+n+' = worker.submit { mix('+n+') };').join('\n')+'\n'+seeds.map(n=>'print(worker.wait(t'+n+'));').join('\n')+'\n}\n');
const python=process.env.PYTHON||'python';
const py=write('serial.py','def mix(x):\n    i = 0\n    while i < '+iterations+':\n        x = x * 3 + 1\n        if x >= 1000003: x -= 1000003\n        if x >= 1000003: x -= 1000003\n        i += 1\n    return x\nfor x in range(1,'+(count+1)+'): print(mix(x))\n');
const js=write('serial.cjs','function mix(x) { let i=0; while(i<'+iterations+'){ x=x*3+1; if(x>=1000003)x-=1000003; if(x>=1000003)x-=1000003; i+=1; } return x; }\nfor(let x=1;x<=' +count+';x++) console.log(mix(x));\n');
const rs=write('serial.rs','fn main(){for seed in 1..='+count+' {let mut x=std::hint::black_box(seed as i64); let mut i=0; while i<'+iterations+'{x=x*3+1; if x>=1000003{x-=1000003;} if x>=1000003{x-=1000003;} i+=1;}println!("{}",x);}}\n');
const rust=path.join(folder,executable('native'));
const nexa=executable('target/release/nexa');
function run([cmd,...args]){
  const log=path.join(folder,'stdout.txt');
  const fd=fs.openSync(log,'w');
  const t=performance.now();
  const p=spawnSync(cmd,args,{stdio:['ignore',fd,'inherit'],timeout:30000,windowsHide:true});
  const ms=performance.now()-t;
  fs.closeSync(fd);
  if(p.error||p.status!==0) throw Error(p.error||cmd+' failed');
  return {ms,out:fs.readFileSync(log,'utf8').trim().replace(/\s+/g,' ')};
}
run(['rustc','-O',rs,'-o',rust]);
const info={cpu:os.cpus()[0].model,os:os.version(),logical:os.availableParallelism(),node:process.version,python:run([python,'--version']).out,rust:run(['rustc','--version']).out,nexa:run([nexa,'--version']).out.split(' nexa run')[0],binarySHA256:require('node:crypto').createHash('sha256').update(fs.readFileSync(nexa)).digest('hex'),rounds,count,iterations,expected};
const cases={};
const nx=(file,w)=>[nexa,'run',file,'--workers',String(w)];
cases.serial=nx(serial,1);
if(process.env.NEXA_COMPARE) {
    cases.previousSerial=[process.env.NEXA_COMPARE,'run',serial,'--workers','1'];
    cases.previousPool16=[process.env.NEXA_COMPARE,'run',parallel,'--workers','16'];
    cases.jit=[nexa,'jit',serial];
}
for(const w of [1,2,4,8,16]) cases['pool'+w]=nx(parallel,w);
cases.python=[python,py]; cases.node=[process.execPath,js]; cases.rust=[rust];
cases.shortNexa=nx(write('tiny.nx','fn main(){ print(42); }\n'),1);
cases.shortPython=[python,write('tiny.py','print(42)\n')];
cases.shortNode=[process.execPath,write('tiny.cjs','console.log(42);\n')];
const data=Object.fromEntries(Object.keys(cases).map(k=>[k,[]]));
let seed=21371;
for(let r=-1;r<rounds;r++){
  const order=Object.keys(cases);
  for(let i=order.length-1;i>0;i--){
    seed=(seed*16807)%2147483647;
    const j=seed%(i+1); [order[i],order[j]]=[order[j],order[i]];
  }
  for(const k of order){
    const {ms,out}=run(cases[k]);
    if(out!==(k.startsWith('short')?'42':expected)) throw Error(k+' mismatch: '+out);
    if(r>=0) data[k].push(ms);
  }
  console.log('completed',r+1);
}
const summary={};
for(const [k,row] of Object.entries(data)){
  const a=[...row].sort((x,y)=>x-y);
  summary[k]={median:a[4],min:a[0],max:a[8]};
}
write('results.json',JSON.stringify({info,data,summary},null,2));
console.table(summary);
