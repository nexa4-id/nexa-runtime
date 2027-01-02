'use strict';
const assert=require('node:assert/strict');
const {once}=require('node:events');
const {WebSocket}=require('ws');
const {gateway}=require('./server.cjs');

async function test(){
    const port=Number(process.argv[2]);
    const server=gateway(0,port,':memory:');
    await once(server,'listening');
    try {
        const base='http://127.0.0.1:'+port+'/api/';
        const predict=await fetch(base+'score',{method:'POST',body:'[[3,2],[1,7]]'});
        assert.equal(predict.status,200);
        assert.deepEqual(await predict.json(),[[4],[0]]);
        assert.equal(predict.headers.get('cache-control'),'no-store');
        const missing=await fetch(base+'missing');
        assert.equal(missing.status,404);
        assert.notEqual(missing.headers.get('x-nexa-request-id'),predict.headers.get('x-nexa-request-id'));
        const ws=new WebSocket('ws://127.0.0.1:'+server.address().port+'/ws/api/restock');
        await once(ws,'open');
        ws.send(JSON.stringify({stock:2,minimum:8}));
        const [data]=await once(ws,'message');
        assert.deepEqual(JSON.parse(data),{status:200,output:{order:6}});
        ws.close();
    } finally { server.shutdown(); }
}
test().catch(error=>{console.error(error);process.exitCode=1;});
