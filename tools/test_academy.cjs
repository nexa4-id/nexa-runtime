// Offline browser-controller tests. Pass a Nexa binary to also verify every sample in the VM.
const fs = require("node:fs");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const path = require("node:path");
const {execFileSync} = require("node:child_process");
const solutions = [
    "print(score);",
    "print(hours * 60);",
    "print(stock - sold);",
    "print(\"Hi, \" + name + \"!\");",
    "print(first);\nprint(last);",
    "print((width + height) * 2);",
    "print(items / capacity);",
    "print(items - items / capacity * capacity);",
    "print((a + b) / 2);",
    "print(c * 9 / 5 + 32);",
    "print(n * (n - 1) / 2);",
    "print(n * (n + 1) / 2);",
    "print(price * qty);",
    "print(cents - discount);",
    "print(cents * percent / 100);",
    "print(product + \" x \" + size);",
    "print((price - discount) * qty);",
    "print(price * qty);\nprint(price * qty + shipping);",
    "print(a*a + b*b);",
    "print(left + middle + right);",
    "print((jobs + workers - 1) / workers);",
    "print((jobs + workers - 1) / workers * workers - jobs);",
    "print(serial * 100 / elapsed);",
    "print(index * size);\nprint((index+1) * size);",
    "print(weight * x + bias);",
    "print(x1*w1 + x2*w2);",
    "print((prediction-target)*(prediction-target));",
    "print(2 * (w*x-y) * x);",
    "print(\"/\" + resource + \"/\" + id);",
    "print(instances * perInstance);\nprint(queued - instances * perInstance);"
];
const answers = [1,2,0,1,0,2,1,0,1,2,0,1,0,1,2,0,1,2,0,1];
const read = name => fs.readFileSync("site/" + name, "utf8");
const ids = Array.from(read("academy.html").matchAll(/ id="([^"]+)"/g), m => m[1]);
assert.equal(ids.length,new Set(ids).size);
const storage = new Map();
let printed = "";
function node() {
    return {
        children: [], style: {setProperty(){}}, classList: {toggle(){}},
        append(value) { this.children.push(value); },
        replaceChildren() { this.children=[]; },
        setAttribute(){}, removeAttribute(){}, focus(){}
    };
}
function open(lang, blocked = false) {
    const nodes = Object.fromEntries(ids.map(id => [id,node()]));
    nodes.storage.hidden = nodes.certificate.hidden = true;
    const context = vm.createContext({
        URLSearchParams, innerWidth: 980, location:{search:"?lang="+lang, hash:""},
        document:{querySelector:()=>null,getElementById:id=>nodes[id],createElement:node,documentElement:{}},
        window:{scrollTo(){}, addEventListener(){}, print(){
            assert.equal(nodes.certificate.hidden,false);
            printed = nodes.recipient.textContent;
        }},
        localStorage:{
            getItem(k){ if (blocked) throw Error("storage blocked"); return storage.get(k)||null; },
            setItem(k,v){ if (blocked) throw Error("storage blocked"); storage.set(k,v); }
        },
        FormData:class { constructor(form){this.form=form;} get(){return this.form.choice;} }
    });
    for (const f of ["play.js","course.js","academy.js"]) vm.runInContext(read(f),context);
    const evaluate = code=>vm.runInContext(code,context,{timeout:1500});
    const go = n=>{context.location.hash="#"+n;evaluate("render()");};
    return {nodes,go,evaluate};
}
const submit = {preventDefault(){}};
fs.mkdirSync("target",{recursive:true});
const temp = fs.mkdtempSync(path.resolve("target/academy-test-"));
const example = path.join(temp,"lesson.nx");
try {
    const {nodes,go,evaluate} = open("en");
    const lessons = evaluate("course");
    assert.equal(lessons.length,50);
    assert.equal(new Set(lessons.map(x=>x.title)).size,50);
    go("progress");
    assert.equal(nodes.issue.hidden,true);
    nodes.name.value="Ada";
    nodes.issue.onsubmit(submit);
    assert.equal(printed,"");
    let code=0,quiz=0;
    for (const [index,lesson] of lessons.entries()) {
        go(index+1);
        for (const t of [lesson.title,lesson.prompt,lesson.hint]) assert.equal(t.split("|").length,2);
        if (lesson.cases) {
            assert.equal(lesson.cases.length,3);
            nodes.code.value = "print(1/0);";
            nodes.check.onclick();
            assert.match(nodes.feedback.textContent,/Division by zero/);
            nodes.code.value = "print("+JSON.stringify(lesson.cases[0].at(-1))+");";
            nodes.check.onclick();
            assert.equal(evaluate("done(current)"),false);
            nodes.code.value = solutions[code++];
            nodes.code.oninput();
            nodes.run.onclick();
            assert.equal(nodes.output.textContent,String(lesson.cases[0].at(-1)));
            assert.equal(evaluate("done(current)"),false);
            nodes.check.onclick();
            if (process.argv[2]) {
                for (let j=0;j<3;j++) {
                    fs.writeFileSync(example,evaluate("program(item.cases["+j+"])"));
                    const result = path.join(temp,"result.txt");
                    const fd = fs.openSync(result,"w");
                    try {
                        execFileSync(path.resolve(process.argv[2]),["run",example,"--workers","1"],
                            {stdio:["ignore",fd,"inherit"],timeout:10000});
                    } finally { fs.closeSync(fd); }
                    const output = fs.readFileSync(result,"utf8");
                    assert.equal(output.trim().replaceAll("\r\n","\n"),String(lesson.cases[j].at(-1)));
                }
            }
        } else {
            const correct = answers[quiz++];
            assert.equal(lesson.options.length,3);
            for (let i=0;i<3;i++) if (i!==correct) {
                nodes.quiz.choice=String(i);
                nodes.quiz.onsubmit(submit);
                assert.equal(evaluate("done(current)"),false);
            }
            nodes.quiz.choice=String(correct);
            nodes.quiz.onsubmit(submit);
            nodes.quiz.onsubmit(submit);
        }
        assert.equal(evaluate("state.passed.length"),index+1,lesson.title+" "+nodes.feedback.textContent);
    }
    assert.deepEqual([code,quiz],[30,20]);
    const restored = open("id");
    restored.go(1);
    assert.equal(restored.nodes.code.value, solutions[0]);
    assert.equal(restored.nodes.title.textContent,"Keluaran pertama");
    restored.go("progress");
    assert.equal(restored.nodes.ring.textContent,"100%");
    assert.equal(restored.nodes.issue.hidden,false);
    restored.nodes.name.value = "  Ada  ";
    restored.nodes.issue.onsubmit(submit);
    assert.equal(printed,"Ada");
    assert.equal(open("en",true).nodes.storage.hidden,false);
    console.log("50 lessons, 90 inputs, quiz scoring, progress, draft and certificate checks passed");
} finally {
    fs.rmSync(temp,{recursive:true,force:true});
}
