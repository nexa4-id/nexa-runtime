'use strict';
const assert=require('node:assert/strict');
const {once}=require('node:events');
const {WebSocket}=require('ws');
const {gateway}=require('./server.cjs');
async function test(){
    const port=Number(process.argv[2]||8080);
    const file=process.argv[3]||':memory:';
    const server=gateway(0,port,file);
    await once(server,'listening');
    const base='127.0.0.1:'+server.address().port;
    const post=(body,headers={})=>fetch('http://'+base+'/run',{method:'POST',headers:{'content-type':'application/json',...headers},body});
    try{
        assert.equal((await post('bad')).status,400);
        assert.equal((await post('{}',{origin:'https://example.com'})).status,403);
        assert.equal((await post('a'.repeat(66000))).status,413);
        const input=JSON.stringify({a:19,b:23});
        const expected={status:200,output:['42']};
        assert.deepEqual(await (await post(input)).json(),expected);
        const ws=new WebSocket('ws://'+base+'/ws');
        await once(ws,'open');
        for(const [payload,result] of [['bad',{status:400}],[input,expected]]){
            ws.send(payload);
            const [msg]=await once(ws,'message');
            assert.deepEqual(JSON.parse(msg.toString()),result);
        }
        ws.close();
        const rows=await (await fetch('http://'+base+'/metrics')).json();
        assert.deepEqual(rows.map(r=>r.transport),['http','ws']);
        assert.ok(rows.every(r=>r.status===200 && r.requests===1));
        console.log('HTTP, WebSocket and SQLite checks passed');
    } finally {server.shutdown();}
}
const timer=setTimeout(()=>{throw Error('gateway test timed out');},30000);
test().finally(()=>clearTimeout(timer));
