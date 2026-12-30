// Run after run.cjs. Reuse the exact same kernels in a persistent process.
const fs=require('node:fs'),path=require('node:path'),{execFileSync}=require('node:child_process');
const dir='target/benchmark/';
const read=file=>fs.readFileSync(dir+file,'utf8');
const write=(file,text)=>fs.writeFileSync(dir+file,text);
const {info,data,summary}=JSON.parse(read('results.json'));
function run(command,args){
  const fd=fs.openSync(dir+'warm.stdout','w');
  try{execFileSync(command,args,{stdio:['ignore',fd,'inherit'],windowsHide:true,timeout:60000});}
  finally{fs.closeSync(fd);}
  return read('warm.stdout').trim().split(/\r?\n/);
}
write('warm.py',read('serial.py').split('for x in range')[0]+
`from time import perf_counter_ns
for r in range(12):
    start=perf_counter_ns()
    results=[mix(n) for n in range(1,17)]
    elapsed=(perf_counter_ns()-start)/1e6
    if r>=3: print("python",elapsed,*results)
`);
write('warm.cjs',read('serial.cjs').split('for(let x=1')[0]+
`for(let r=0;r<12;r++){
 const start=performance.now();
 const results=Array.from({length:16},(_,i)=>mix(i+1));
 const elapsed=performance.now()-start;
 if(r>=3) console.log('node',elapsed,...results);
}`);
const kernel=read('serial.rs').split('let mut x=')[1].split('println!')[0];
write('warm.rs',`use nexa_runtime::{compiler,Vm};
use std::time::Instant;
fn main(){
 for r in 0..12{
 let start=Instant::now();
 let values:Vec<i64>=(1..=16).map(|seed|{let mut x=${kernel}x}).collect();
 let ms=start.elapsed().as_secs_f64()*1000.0;
 if r>=3{println!("rust {} {}",ms,values.iter().map(i64::to_string).collect::<Vec<_>>().join(" "));}
 }
 let seq=compiler::compile(include_str!("serial.nx")).unwrap();
 let par=compiler::compile(include_str!("parallel.nx")).unwrap();
 let mut vms=[0,1,2,4,8,16].map(|n|(n,Vm::new(n.max(1)).unwrap()));
 for r in 0..12{
 vms.rotate_left(1);
 for (n,vm) in &mut vms {
 let (name,code)=if *n==0{("serial".to_string(),&seq)}else{(format!("pool{}",n),&par)};
 let start=Instant::now();
 let out=vm.run(code).unwrap();
 let ms=start.elapsed().as_secs_f64()*1000.0;
 if r>=3{println!("{} {} {}",name,ms,out.join(" "));}
 }
 }
}`);
const exe='target/release/nexa-warm'+(process.platform==='win32'?'.exe':'');
write('Cargo.toml',`[package]
name="nexa-warm"
version="0.1.0"
edition="2021"
[dependencies]
nexa-runtime={path="../.."}
[[bin]]
name="nexa-warm"
path="warm.rs"
[workspace]
`);
run('cargo',['build','--release','--offline','--manifest-path',dir+'Cargo.toml','--target-dir','target']);
const rows=[...run(exe,[]),...run(process.execPath,[dir+'warm.cjs']),...run(process.env.PYTHON||'python',[dir+'warm.py'])];
const warm={};
for(const row of rows){
 const [k,ms,...out]=row.split(' ');
 if(out.join(' ')!==info.expected||!(Number(ms)>0))throw Error(row);
 (warm[k]??=[]).push(Number(ms));
}
const table={};
const csv=['case,mode,trial,ms'];
for(const [mode,raw] of Object.entries({cli:data,warm})){
 for(const [k,values] of Object.entries(raw))values.forEach((v,i)=>csv.push([k,mode,i+1,v.toFixed(6)].join(',')));
}
for(const k of Object.keys(summary)){
 if(k.startsWith('short')||k.startsWith('previous')||k==='jit')continue;
 if(warm[k]?.length!==9)throw Error(k);
 const sorted=warm[k].slice().sort((a,b)=>a-b);
 table[k]={cli_ms:+summary[k].median.toFixed(3),warm_ms:+sorted[4].toFixed(3),warm_min:sorted[0],warm_max:sorted[8]};
}
console.table(table);
write('samples.csv',csv.join('\n')+'\n');
write('warm.json',JSON.stringify({info,warm,table},null,2));
