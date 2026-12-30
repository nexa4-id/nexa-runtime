// Run from the Nexa source root after cargo build --release.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const {performance}=require('node:perf_hooks');
const exe=path.resolve('target/release/nexa'+(process.platform==='win32'?'.exe':''));
const root=fs.mkdtempSync(path.resolve('target/registry-bench-'));
const db=path.join(root,'catalog');
fs.mkdirSync(db);
fs.copyFileSync('catalog/dist/index.json',path.join(db,'index.json'));
const env={...process.env,NEXA_REGISTRY:'http://127.0.0.1:19738'};
delete env.NEXA_TOKEN;
const child=cp.spawn(exe,['registry',db,'19738'],{env,stdio:'inherit',windowsHide:true});
const rows={};
function measure(dir,args,name,record=true){
  const log=path.join(root,'stdout');
  const fd=fs.openSync(log,'w');
  const start=performance.now();
  const result=cp.spawnSync(exe,args,{env,cwd:dir,stdio:['ignore',fd,'inherit'],windowsHide:true,timeout:20000});
  const ms=performance.now()-start;
  fs.closeSync(fd);
  if(result.status!==0)throw Error('Failure: '+args);
  if(record)(rows[name]??=[]).push(ms);
  return fs.readFileSync(log,'utf8').trim();
}
async function main(){
  await new Promise(r=>setTimeout(r,600));
  if(child.exitCode!==null)throw Error('server failed');
  const tasks=[];
  for(let i=-2;i<15;i++){
    const now=performance.now();
    const response=await fetch(env.NEXA_REGISTRY+'/index.json');
    const data=await response.json();
    const ms=performance.now()-now;
    if(!response.ok||data.length!==4)throw Error('catalog mismatch');
    if(i>=0)(rows.index??=[]).push(ms);
    const app=path.join(root,'app'+i);
    tasks.push(app);
    measure(root,['init',app],'init',i>=0);
    fs.copyFileSync('examples/registry/metrics.nx',path.join(app,'main.nx'));
    measure(app,['install','metrics@1.0.0'],'install',i>=0);
    const pkgs=JSON.parse(fs.readFileSync(path.join(app,'nexa.registry.lock'))).packages;
    if(!pkgs.numbers||!pkgs.metrics)throw Error('missing transitive package');
  }
  await new Promise(resolve=>{child.once('exit',resolve);child.kill()});
  for(const [i,app] of tasks.entries()){
    measure(app,['install','--locked'],'offline',i>=2);
    measure(app,['verify'],'verify',i>=2);
    const out=JSON.parse(measure(app,['run','--workers','1'],'run',i>=2));
    if(out.mean!==20||out.count!==3)throw Error('wrong output');
  }
  const summary={};
  for(const [k,x] of Object.entries(rows)){
    const a=[...x].sort((a,b)=>a-b);
    summary[k]={min:a[0],median:a[7],max:a[14]};
  }
  console.table(summary);
  fs.writeFileSync('target/benchmark/registry.json',JSON.stringify({rows,summary},null,2));
}
main().finally(()=>{if(!child.killed)child.kill()});
