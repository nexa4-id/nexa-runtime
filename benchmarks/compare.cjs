// Usage: node benchmarks/compare.cjs OLD_EXECUTABLE NEW_EXECUTABLE
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const { performance } = require('node:perf_hooks');
const [before,after]=process.argv.slice(2);
if (!before || !after) throw Error('Specify old and new Nexa binaries');
const dir='target/benchmark';
fs.mkdirSync(dir,{recursive:true});
const source=dir+'/sum.nx';
fs.writeFileSync(source,`fn main(){
    let n=1000000;
    let i=0;
    let total=0;
    while(i<n) {
        i=i+1;
        total=total+i;
    }
    print(total);
}`);
const rows={before:[],after:[]};
for(let round=0;round<12;round++){
    const order=Object.entries({before,after});
    if(round%2)order.reverse();
    for(const [name,exe] of order){
        const file=dir+'/sum.out';
        const fd=fs.openSync(file,'w');
        const start=performance.now();
        const p=spawnSync(exe,['run',source,'--workers','1'],{stdio:['ignore',fd,'inherit'],timeout:30000,windowsHide:true});
        const elapsed=performance.now()-start;
        fs.closeSync(fd);
        if(p.status!==0 || fs.readFileSync(file,'utf8').trim()!=='500000500000') throw Error('Incorrect sum or failed process: '+name);
        if(round>=2)rows[name].push(elapsed);
    }
}
const median=a=>{const b=[...a].sort((x,y)=>x-y);return (b[4]+b[5])/2;};
const report={rows,old_ms:median(rows.before),new_ms:median(rows.after),speedup:median(rows.before)/median(rows.after)};
fs.writeFileSync(dir+'/sum.json',JSON.stringify(report,null,2));
console.log(report);
