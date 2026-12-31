'use strict';
const {spawn} = require('node:child_process');
const path = require('node:path');

function start(executable, notify, log) {
    if (executable !== 'nexa' && !path.isAbsolute(executable)) {
        throw Error('Set nexa.executable to an absolute path or nexa.');
    }
    const proc = spawn(executable, ['lsp'], {cwd: __dirname, windowsHide: true});
    let sequence = 0, buffer = Buffer.alloc(0), closed = false;
    const pending = new Map();
    function stop(error) {
        if (closed) return;
        closed = true;
        for (const p of pending.values()) p.reject(error);
        pending.clear();
        log(error.message);
    }
    proc.on('error', stop);
    proc.stdin.on('error', stop);
    proc.on('close', () => stop(Error('Nexa language server closed.')));
    proc.stderr.on('data', data => log(data.toString()));
    proc.stdout.on('data', data => {
        buffer = Buffer.concat([buffer, data]);
        try {
            for (;;) {
                const index = buffer.indexOf('\r\n\r\n');
                if (index < 0) return;
                const length = Number(buffer.toString('ascii',0,index).match(/Content-Length:\s*(\d+)/i)[1]);
                const end = index + 4 + length;
                if (buffer.length < end) return;
                const msg = JSON.parse(buffer.toString('utf8',index+4,end));
                buffer = buffer.subarray(end);
                const reply = pending.get(msg.id);
                if (reply) {
                    pending.delete(msg.id);
                    if (msg.error) reply.reject(Error(msg.error.message));
                    else reply.resolve(msg.result);
                } else if (msg.method) notify(msg.method,msg.params);
            }
        } catch (error) { stop(error); proc.kill(); }
    });
    function send(method,params,id) {
        if (closed) throw Error('Nexa server unavailable');
        const body = Buffer.from(JSON.stringify({jsonrpc:'2.0',method,params,id}));
        proc.stdin.write('Content-Length: '+body.length+'\r\n\r\n');
        proc.stdin.write(body);
    }
    function request(method,params) {
        return new Promise((resolve,reject) => {
            const id = ++sequence;
            pending.set(id,{resolve,reject});
            try { send(method,params,id); }
            catch (e) { pending.delete(id); reject(e); }
        });
    }
    async function dispose() {
        if (closed) return;
        const timer = setTimeout(() => proc.kill(),2000);
        timer.unref();
        try { await request('shutdown'); send('exit'); proc.stdin.end(); }
        catch { proc.kill(); }
    }
    return {request,send,dispose};
}
module.exports = {start};
