'use strict';
const vscode = require('vscode');
const {start} = require('./client');
const range = r => new vscode.Range(r.start.line,r.start.character,r.end.line,r.end.character);

async function activate(context) {
    const diagnostics = vscode.languages.createDiagnosticCollection('nexa');
    const output = vscode.window.createOutputChannel('Nexa');
    context.subscriptions.push(diagnostics,output);
    async function buildNative() {
        if (!vscode.workspace.isTrusted) return;
        const file = vscode.window.activeTextEditor?.document;
        if (!file || file.languageId !== 'nexa' || file.uri.scheme !== 'file')
            return vscode.window.showWarningMessage('Open a local .nx file first.');
        if (file.isDirty && !await file.save()) return;
        const suffix = process.platform === 'win32' ? '.exe' : '';
        const target = await vscode.window.showSaveDialog({
            title: 'Choose a new executable path',
            defaultUri: vscode.Uri.file(file.fileName.replace(/\.nx$/i, '') + suffix)
        });
        if (!target || target.scheme !== 'file') return;
        const exe = vscode.workspace.getConfiguration('nexa').get('executable');
        const args = ['build', file.fileName, '--direct', '--output', target.fsPath];
        const task = new vscode.Task({type:'nexa',mode:'build'},vscode.TaskScope.Workspace,
            'Build Native Executable','Nexa',new vscode.ProcessExecution(exe,args));
        await vscode.tasks.executeTask(task);
    }
    async function runActive(debug) {
        const file=vscode.window.activeTextEditor?.document;
        if (!file || file.languageId!=='nexa' || file.uri.scheme!=='file')
            return vscode.window.showWarningMessage('Open a local .nx file first.');
        if (file.isDirty && !await file.save()) return;
        const args=[debug?'debug':'dev',file.fileName];
        if (debug) {
            const lines=vscode.debug.breakpoints.filter(b=>b instanceof vscode.SourceBreakpoint &&
                b.enabled && b.location.uri.toString()===file.uri.toString()).map(b=>b.location.range.start.line+1);
            if (!lines.length) return vscode.window.showWarningMessage('Set a Nexa statement breakpoint first.');
            args.push('--break',lines.join(','));
        }
        const exe=vscode.workspace.getConfiguration('nexa').get('executable');
        const task=new vscode.Task({type:'nexa',mode:args[0]},vscode.TaskScope.Workspace,
            'Nexa '+args[0],'Nexa',new vscode.ProcessExecution(exe,args));
        await vscode.tasks.executeTask(task);
    }
    context.subscriptions.push(
        vscode.commands.registerCommand('nexa.buildNative', buildNative),
        vscode.commands.registerCommand('nexa.debugFile',()=>runActive(true)),
        vscode.commands.registerCommand('nexa.devFile',()=>runActive(false))
    );
    const server = start(vscode.workspace.getConfiguration('nexa').get('executable'),(method,p)=>{
        if (method !== 'textDocument/publishDiagnostics') return;
        const current = vscode.workspace.textDocuments.find(d=>d.uri.toString()===p.uri);
        if (!current) { diagnostics.delete(vscode.Uri.parse(p.uri)); return; }
        if (Number.isInteger(p.version) && current.version!==p.version) return;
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
        if (action==='didClose') diagnostics.delete(d.uri);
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
                const version=d.version;
                const items=await server.request('textDocument/completion',{textDocument:doc(d),position});
                if (version!==d.version) return [];
                const prefix=d.lineAt(position.line).text.slice(0,position.character).match(/[\w.]+$/)?.[0]||'';
                return items.map(i=>{
                    const item=new vscode.CompletionItem(i.label,i.kind===3?vscode.CompletionItemKind.Function:i.kind===6?vscode.CompletionItemKind.Variable:vscode.CompletionItemKind.Keyword);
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
