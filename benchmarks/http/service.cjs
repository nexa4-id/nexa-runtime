'use strict';
const http = require('node:http');
function dispatch(path, body) {
    switch (path) {
    case '/api/health': return {ready:true};
    case '/api/echo': return body;
    case '/api/invoice': {
        let total=0, missing=0;
        for (const [price,qty,stock] of body) {
            const subtotal=price*qty;
            total+=subtotal+Math.floor(subtotal*11/100);
            missing+=Math.max(0,qty-stock);
        }
        return [total,missing];
    }
    case '/api/predict':
        return body.map(([a,b,c])=>[Math.max(0,2*a+b-c+1),Math.max(0,-a+2*b+c-2),Math.max(0,3*a-2*b+c)]);
    default: throw Error('unknown path');
    }
}
const server=http.createServer(async (req,res)=>{
    const parts=[];
    for await (const part of req) parts.push(part);
    const input=parts.length ? JSON.parse(Buffer.concat(parts).toString('utf8')) : null;
    const data=JSON.stringify(dispatch(req.url,input));
    res.writeHead(200,{'content-type':'application/json','content-length':Buffer.byteLength(data)});
    res.end(data);
});
server.keepAliveTimeout=120000;
server.listen(0,'127.0.0.1',()=>console.error('PORT '+server.address().port));
