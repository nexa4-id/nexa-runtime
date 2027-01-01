'use strict';
// One persistent connection per client. No retries or pipelining.
const http = require('node:http');
const {performance} = require('node:perf_hooks');
const assert = require('node:assert/strict');
const [port, count, rounds] = process.argv.slice(2).map(Number);
const forecast=process.argv[5]==='forecast';
const agents = Array.from({length:count}, () =>
    new http.Agent({keepAlive:true, maxSockets:1, maxFreeSockets:1}));
function send(agent, id) {
    const warming = id === null;
    const data = warming ? '' : JSON.stringify(forecast ? {id,cents:100000+id} : {id, text:'Nexa-東京', flags:[true,false,null]});
    const start = performance.now();
    return new Promise((resolve, reject)=>{
        const req = http.request({
            agent, host:'127.0.0.1', port, method:warming?'GET':'POST',
            path:warming?'/health':forecast?'/api/forecast':'/api/echo',
            headers:{'Content-Type':'application/json','Content-Length':Buffer.byteLength(data)}
        }, res=>{
            let text='';
            res.setEncoding('utf8');
            res.on('error',reject);
            res.on('data',chunk=>{text+=chunk;});
            res.on('end',()=>{
                const elapsed=performance.now()-start;
                try {
                    if (warming) {
                        assert.equal(res.statusCode,200);
                        assert.ok(JSON.parse(text).instances);
                    } else if (res.statusCode===200) {
                        const expected=JSON.parse(data);
                        if (forecast) {
                            for(let i=0;i<3600;i++) expected.cents+=Math.floor(expected.cents/10000);
                        }
                        assert.deepEqual(JSON.parse(text),expected);
                    } else {
                        assert.equal(res.statusCode,503);
                    }
                    resolve({elapsed,status:res.statusCode,reused:req.reusedSocket});
                } catch(err) {reject(err);}
            });
        });
        req.setTimeout(20000,()=>req.destroy(new Error('socket timeout')));
        req.on('error',reject);
        req.end(data);
    });
}
async function main(){
    try {
        for(let i=0;i<count;i+=32){
            await Promise.all(agents.slice(i,i+32).map(agent=>send(agent,null)));
        }
        for(let round=0;round<rounds;round++){
            const start=performance.now();
            const jobs=agents.map((agent,i)=>send(agent,round*count+i));
            const launchMs=performance.now()-start;
            const results=await Promise.all(jobs);
            const batchMs=performance.now()-start;
            const ok=results.filter(x=>x.status===200).map(x=>x.elapsed).sort((a,b)=>a-b);
            const pct=p=>ok[Math.ceil(ok.length*p)-1]??null;
            console.log(JSON.stringify({round,clients:count,ok:ok.length,rejected:count-ok.length,
                reused:results.filter(x=>x.reused).length,launchMs,batchMs,
                p50:pct(.50),p95:pct(.95),p99:pct(.99),successfulPerSecond:1000*ok.length/batchMs}));
            await new Promise(resolve=>setTimeout(resolve,100));
        }
    } finally {
        for(const agent of agents) agent.destroy();
    }
}
main().catch(err=>{console.error(err); process.exitCode=1;});
