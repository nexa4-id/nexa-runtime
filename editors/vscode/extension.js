'use strict';
const vscode = require('vscode');
const {start} = require('./client');
const range = r => new vscode.Range(r.start.line,r.start.character,r.end.line,r.end.character);

async function activate(context) {
    const diagnostics = vscode.languages.createDiagnosticCollection('nexa');
    const output = vscode.window.createOutputChannel('Nexa');
    context.subscriptions.push(diagnostics,output);
    const server = start(vscode.workspace.getConfiguration('nexa').get('executable'),(method,p)=>{
        if (method !== 'textDocument/publishDiagnostics') return;
        diagnostics.set(vscode.Uri.parse(p.uri),p.diagnostics.map(d=>
            new vscode.Diagnostic(range(d.range),d.message,vscode.DiagnosticSeverity.Error)));
    },line=>output.appendLine(line));
    context.subscriptions.push({dispose:server.dispose});
    try {
        await server.request('initialize',{processId:process.pid,capabilities:{},rootUri:null});
    } catch (error) {
        vscode.window.showErrorMessage('Cannot start Nexa. Check nexa.executable. '+error.message);
        return;
    }
    server.send('initialized',{});
    const doc = d => ({uri:d.uri.toString(),version:d.version});
    function sync(d,action) {
        if (d.languageId !== 'nexa') return;
        const p = {textDocument:doc(d)};
        if (action==='didOpen') Object.assign(p.textDocument,{text:d.getText(),languageId:'nexa'});
        if (action==='didChange') p.contentChanges=[{text:d.getText()}];
        try { server.send('textDocument/'+action,p); } catch(e) { output.appendLine(e.message); }
    }
    context.subscriptions.push(
        vscode.workspace.onDidOpenTextDocument(d=>sync(d,'didOpen')),
        vscode.workspace.onDidCloseTextDocument(d=>sync(d,'didClose')),
        vscode.workspace.onDidChangeTextDocument(e=>sync(e.document,'didChange')),
        vscode.languages.registerDocumentFormattingEditProvider('nexa',{
            async provideDocumentFormattingEdits(d,options) {
                const version=d.version;
                const edits=await server.request('textDocument/formatting',{textDocument:doc(d),options});
                if(d.version!==version)return [];
                return edits.map(e=>vscode.TextEdit.replace(range(e.range),e.newText));
            }
        }),
        vscode.languages.registerCompletionItemProvider('nexa',{
            async provideCompletionItems(d,position) {
                const items=await server.request('textDocument/completion',{textDocument:doc(d),position});
                const prefix=d.lineAt(position.line).text.slice(0,position.character).match(/[\w.]+$/)?.[0]||'';
                return items.map(i=>{
                    const item=new vscode.CompletionItem(i.label,i.kind===3?vscode.CompletionItemKind.Function:vscode.CompletionItemKind.Keyword);
                    item.detail=i.detail;
                    item.range=new vscode.Range(position.translate(0,-prefix.length),position);
                    return item;
                });
            }
        },'.')
    );
    vscode.workspace.textDocuments.forEach(d=>sync(d,'didOpen'));
}
module.exports={activate};
