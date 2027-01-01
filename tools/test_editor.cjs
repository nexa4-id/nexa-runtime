const assert = require('node:assert/strict');
const path = require('node:path');
const {start} = require('../editors/vscode/client');
const timer = setTimeout(() => { throw Error('LSP timeout'); },15000);
async function test(){
    const diagnostics = [];
    const client = start(path.resolve(process.argv[2]),(method,p) => {
        if (method === 'textDocument/publishDiagnostics') diagnostics.push(p.diagnostics);
    },console.error);
    try {
        const init = await client.request('initialize',{});
        assert.ok(init.capabilities.documentFormattingProvider);
        client.send('initialized',{});
        const uri = 'file:///demo.nx';
        const textDocument = {uri};
        client.send('textDocument/didOpen',{textDocument:{uri,languageId:'nexa',version:1,text:'fn main( {'}});
        const items = await client.request('textDocument/completion',{textDocument,position:{line:0,character:0}});
        assert.ok((items.items || items).some(item => item.label === 'fn'));
        assert.ok(diagnostics[0].length);
        client.send('textDocument/didChange',{textDocument:{uri,version:2},contentChanges:[{text:'// café\nfn main() {\nprint(1);\n}'}]});
        const edits = await client.request('textDocument/formatting',{textDocument,options:{tabSize:4,insertSpaces:true}});
        assert.deepEqual(diagnostics[1],[]);
        assert.ok(edits[0].newText.includes('    print'));
        const source = "fn twice(n){let value=n*2;print(value);}\nfn main(){}";
        client.send('textDocument/didChange',{textDocument:{uri,version:3},contentChanges:[{text:source}]});
        const scoped = await client.request('textDocument/completion',{textDocument,position:{line:0,character:32}});
        for (const [label, kind] of [['twice',3],['n',6],['value',6]])
            assert.ok(scoped.some(item=>item.label===label && item.kind===kind));
        client.send('textDocument/didClose',{textDocument});
        console.log('Editor protocol OK');
    } finally { await client.dispose(); }
}
test().finally(() => clearTimeout(timer));
