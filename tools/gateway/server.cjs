'use strict';
const http = require('node:http');
const {DatabaseSync} = require('node:sqlite');
const {WebSocketServer, WebSocket} = require('ws');

const LIMIT = 65536;
function gateway(port, upstream, file) {
    if (![port, upstream].every(n => Number.isInteger(n) && n>=0 && n<=65535) ||
        !upstream || port===upstream) throw Error('Invalid ports');
    const db = new DatabaseSync(file);
    db.exec(`PRAGMA busy_timeout=1000;
        CREATE TABLE IF NOT EXISTS runs(
        id INTEGER PRIMARY KEY, time TEXT DEFAULT CURRENT_TIMESTAMP,
        transport TEXT NOT NULL, status INTEGER NOT NULL, ms INTEGER NOT NULL);
        CREATE TRIGGER IF NOT EXISTS trim_runs AFTER INSERT ON runs BEGIN
            DELETE FROM runs WHERE id <= NEW.id-10000;
        END;`);
    const log = db.prepare('INSERT INTO runs(transport,status,ms) VALUES(?,?,?)');
    const summary = db.prepare('SELECT transport,status,count(*) AS requests FROM runs GROUP BY transport,status');
    let active=0;
    async function execute(input, transport, route='/run') {
        if (active>=32) return {status:503};
        const start=performance.now();
        active++;
        let status=502;
        try {
            const upstreamResponse=await fetch('http://127.0.0.1:'+upstream+route,{
                method:'POST',headers:{'content-type':'application/json'},
                body:input,redirect:'error',signal:AbortSignal.timeout(15000)
            });
            if (!upstreamResponse.ok) {
                await upstreamResponse.body?.cancel();
                status=upstreamResponse.status;
                return {status};
            }
            const chunks=[];
            let bytes=0;
            for await (const chunk of upstreamResponse.body) {
                bytes+=chunk.length;
                if(bytes>1048576) return {status:502};
                chunks.push(chunk);
            }
            const output=JSON.parse(Buffer.concat(chunks).toString('utf8'));
            status=upstreamResponse.status;
            return {status,output};
        } catch(e) {
            status=e.name==='TimeoutError'?504:502;
            return {status};
        } finally {
            active--;
            try { log.run(transport,status,Math.round(performance.now()-start)); }
            catch { console.error('Failed to record metrics'); }
        }
    }
    function local(req) {
        return req.headers.origin===undefined &&
            req.headers.host==='127.0.0.1:'+server.address().port;
    }
    const server=http.createServer({requestTimeout:15000},async(req,res)=>{
        function reply(status,obj={status}){
            res.writeHead(status,{'content-type':'application/json','cache-control':'no-store'});
            res.end(JSON.stringify(obj));
        }
        if(!local(req)) return reply(403);
        if(req.method==='GET' && req.url==='/metrics'){
            try {return reply(200,summary.all());} catch {return reply(503);}
        }
        if(req.method!=='POST'||req.url!=='/run')return reply(404);
        if(req.headers['content-type']?.split(';')[0]!=='application/json')return reply(415);
        const chunks=[];
        let bytes=0;
        try {
            for await(const chunk of req){
                bytes+=chunk.length;
                if(bytes>LIMIT) return reply(413);
                chunks.push(chunk);
            }
            const input=Buffer.concat(chunks);
            JSON.parse(input.toString('utf8'));
            const result=await execute(input,'http');
            reply(result.status,result);
        } catch {reply(400);}
    });
    const sockets=new WebSocketServer({noServer:true,maxPayload:LIMIT,perMessageDeflate:false});
    server.on('upgrade',(req,socket,head)=>{
        const route=req.url==='/ws'?'/run':(/^\/ws\/api(?:\/[A-Za-z0-9_-]{1,64}){1,8}$/.test(req.url)?req.url.slice(3):null);
        if(!local(req)||!route||sockets.clients.size>=64)return socket.destroy();
        sockets.handleUpgrade(req,socket,head,ws=>{
            let busy=false;
            ws.on('error',()=>ws.terminate());
            ws.on('message',async(data,binary)=>{
                if(binary)return ws.close(1003);
                if(busy || ws.bufferedAmount>1048576)return ws.close(1008);
                busy=true;
                let result;
                try {
                    JSON.parse(data.toString('utf8'));
                    result=await execute(data,'ws',route);
                } catch {result={status:400};}
                if(ws.readyState===WebSocket.OPEN)ws.send(JSON.stringify(result));
                busy=false;
            });
        });
    });
    server.on('close',()=>db.close());
    server.shutdown=()=>{for(const ws of sockets.clients)ws.terminate();server.close();};
    return server.listen(port,'127.0.0.1');
}
module.exports={gateway};
if(require.main===module) {
    const app=gateway(Number(process.argv[2]||8090),Number(process.argv[3]||8080),process.argv[4]||'nexa.sqlite');
    app.on('listening',()=>console.log('Nexa gateway on 127.0.0.1:'+app.address().port));
    process.once('SIGINT',()=>app.shutdown());
}
