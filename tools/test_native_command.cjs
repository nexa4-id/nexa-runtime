// Run the VS Code command with a test double. The separate LSP test uses a real process.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const root = path.join(__dirname, '..', 'editors', 'vscode');
const commands = new Map();
const tasks = [];
const file = {languageId:'nexa',uri:{scheme:'file'},fileName:'a b.nx',isDirty:true};
let destination = {scheme:'file',fsPath:'example app'};
const noop = () => {};
const vscode = {
    window:{activeTextEditor:{document:file},showSaveDialog:async()=>destination,
        createOutputChannel:noop},
    workspace:{isTrusted:false,textDocuments:[],getConfiguration:()=>({get:()=>'/tools/nexa'}),
        onDidOpenTextDocument:noop,onDidCloseTextDocument:noop,onDidChangeTextDocument:noop},
    commands:{registerCommand:(key,fn)=>commands.set(key,fn)},
    languages:{createDiagnosticCollection:noop,registerDocumentFormattingEditProvider:noop,
        registerCompletionItemProvider:noop},
    TaskScope:{Workspace:1},Uri:{file:noop},
    Task:class {constructor(info,scope,name,source,execution){this.execution=execution;}},
    ProcessExecution:class {constructor(exe,args){this.exe=exe;this.args=args;}},
    tasks:{executeTask:async t=>tasks.push(t)}
};
const stub = {start:()=>({request:async()=>({}),send:noop,dispose:noop})};
const mod = {};
vm.runInNewContext(fs.readFileSync(path.join(root,'extension.js'),'utf8'),
    {module:mod,require:key=>key==='vscode'?vscode:stub,process});
(async()=>{
    await mod.exports.activate({subscriptions:[]});
    const run = commands.get('nexa.buildNative');
    assert.ok(require(path.join(root,'package.json')).contributes.commands.some(c=>c.command==='nexa.buildNative'));
    await run();
    vscode.workspace.isTrusted=true;
    file.save=async()=>false;
    await run();
    file.save=async()=>true;
    await run();
    destination=undefined;
    await run();
    assert.equal(tasks.length,1);
    assert.equal(tasks[0].execution.exe,'/tools/nexa');
    assert.deepEqual(Array.from(tasks[0].execution.args),['build','a b.nx','--direct','--output','example app']);
    console.log('Native build command, cancellation and trust checks passed');
})().catch(error=>{console.error(error);process.exitCode=1;});
