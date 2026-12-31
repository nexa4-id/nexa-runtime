// Compile the browser subset to bounded operations. Source never becomes JavaScript.
function compileNexa(source) {
    if (source.length > 4096) throw Error("Limit is 4096 characters");
    const token = /\s+|\/\/[^\n]*|"(?:\\["\\nrt]|[^"\\\r\n])*"|[A-Za-z_]\w*|\d+|==|!=|<=|>=|[<>,()+*/{};=\-]/y;
    const tokens = [];
    for (let i = 0; i < source.length;) {
        token.lastIndex = i;
        const found = token.exec(source);
        if (!found) throw Error("Unexpected character at " + (i + 1));
        if (!/^\s|^\/\//.test(found[0])) tokens.push(found[0]);
        i = token.lastIndex;
    }
    const functions = new Map(), calls = [];
    let pos = 0, scopes, slots, code, loops;
    const peek = () => tokens[pos];
    const fail = message => { throw Error(message + " at token " + (pos + 1)); };
    function take(t) {
        if (peek() !== t) fail("Expected " + t);
        pos++;
    }
    function identifier() {
        const t = peek();
        if (!t || !/^[A-Za-z_]\w*$/.test(t) ||
            /^(fn|let|print|if|else|while|return|break|continue|true|false|null|worker|submit|wait)$/.test(t))
            fail("Expected identifier");
        pos++;
        return t;
    }
    function declare(name) {
        const scope = scopes.at(-1);
        if (scope.has(name)) throw Error("Invalid or duplicate variable");
        scope.set(name, slots);
        return slots++;
    }
    function lookup(name) {
        for (let i = scopes.length - 1; i >= 0; i--)
            if (scopes[i].has(name)) return scopes[i].get(name);
        fail("Unknown variable " + name);
    }
    function emit(op, arg) { return code.push({op, arg}) - 1; }
    function patch(at) { code[at].arg = code.length; }
    const precedence = new Map([["==",1],["!=",1],["<",2],["<=",2],[">",2],[">=",2],
        ["+",3],["-",3],["*",4],["/",4]]);
    function expr(min = 1, depth = 0) {
        if (depth > 48) throw Error("Expression too deep");
        const t = peek();
        if (!t) fail("Expected expression");
        if (t === "(") { pos++; expr(1, depth + 1); take(")"); }
        else if (t === "-") { pos++; expr(5, depth + 1); emit("neg"); }
        else if (t.startsWith('"')) { pos++; emit("const", JSON.parse(t)); }
        else if (/^\d+$/.test(t)) {
            pos++;
            const n = BigInt(t);
            if (n > 9223372036854775807n) throw Error("Integer overflow");
            emit("const", n);
        } else if (t === "true" || t === "false") { pos++; emit("const", t === "true"); }
        else {
            const name = identifier();
            if (peek() !== "(") emit("load", lookup(name));
            else {
                pos++;
                let arity = 0;
                if (peek() !== ")") {
                    for (;;) {
                        expr(1, depth + 1);
                        arity++;
                        if (peek() !== ",") break;
                        pos++;
                    }
                }
                take(")");
                calls.push({name, arity});
                emit("call", name);
            }
        }
        while (precedence.get(peek()) >= min) {
            const op = tokens[pos++];
            expr(precedence.get(op) + 1, depth + 1);
            emit(op);
        }
    }
    function conditional(depth) {
        if (depth > 48) throw Error("Block too deep");
        take("if"); take("("); expr(); take(")");
        const no = emit("false");
        block(depth + 1);
        const end = emit("jump");
        patch(no);
        if (peek() === "else") {
            pos++;
            if (peek() === "if") conditional(depth + 1);
            else block(depth + 1);
        }
        patch(end);
    }
    function block(depth) {
        if (depth > 48) throw Error("Block too deep");
        take("{");
        if (depth) scopes.push(new Map());
        while (peek() !== "}") {
            const t = peek();
            if (t === "if") { conditional(depth); continue; }
            if (t === "while") {
                pos++;
                const start = code.length;
                take("("); expr(); take(")");
                const exit = emit("false");
                loops.push({start, exits:[exit]});
                block(depth + 1);
                emit("jump",start);
                loops.pop().exits.forEach(patch);
                continue;
            }
            if (t === "break" || t === "continue") {
                if (!loops.length) fail(t + " outside loop");
                pos++;
                if (t === "break") loops.at(-1).exits.push(emit("jump"));
                else emit("jump", loops.at(-1).start);
            } else if (t === "let") {
                pos++;
                const name = identifier();
                take("="); expr(); emit("store",declare(name));
            } else if (t === "print") {
                pos++; take("("); expr(); take(")"); emit("print");
            } else if (t === "return") {
                pos++; expr(); emit("return");
            } else {
                const slot = lookup(identifier());
                take("="); expr(); emit("store", slot);
            }
            take(";");
        }
        take("}");
        scopes.pop();
    }
    while (pos < tokens.length) {
        take("fn");
        const name = identifier();
        if (functions.has(name)) fail("Duplicate function " + name);
        scopes = [new Map()]; slots = 0; code = []; loops = [];
        take("(");
        if (peek() !== ")") {
            for (;;) {
                declare(identifier());
                if (peek() !== ",") break;
                pos++;
            }
        }
        take(")");
        const arity = slots;
        block(0);
        emit("const",0n); emit("return");
        functions.set(name,{arity,code});
    }
    for (const {name,arity} of [...calls,{name:"main",arity:0}]) {
        const fn = functions.get(name);
        if (!fn) throw Error("Unknown function " + name);
        if (fn.arity !== arity) throw Error(name + " expects " + fn.arity + " arguments");
    }
    return functions;
}

function runNexa(source) {
    const functions = compileNexa(source);
    const lines = [];
    let steps = 100000, budget = 65536;
    function text(s) {
        if ((budget -= s.length + 1) < 0) throw Error("Text limit exceeded");
        return s;
    }
    function integer(x) {
        if (typeof x !== "bigint") throw Error("Expected integer");
        if (BigInt.asIntN(64,x) !== x) throw Error("Integer overflow");
        return x;
    }
    function binary(op,a,b) {
        if (typeof a !== typeof b) throw Error("Expected matching types");
        if (op === "==") return a === b;
        if (op === "!=") return a !== b;
        if (op === "+" && typeof a === "string") return text(a+b);
        integer(a); integer(b);
        switch (op) {
            case "<": return a < b;
            case "<=": return a <= b;
            case ">": return a > b;
            case ">=": return a >= b;
            case "+": return integer(a+b);
            case "-": return integer(a-b);
            case "*": return integer(a*b);
            case "/":
                if (b === 0n) throw Error("Division by zero");
                return integer(a/b);
            default: throw Error("Unknown operation");
        }
    }
    function execute(name, locals, depth) {
        if (depth > 64) throw Error("Call depth exceeded");
        const {code} = functions.get(name);
        const stack = [];
        let pc = 0;
        while (pc < code.length) {
            if (--steps < 0) throw Error("Execution limit exceeded");
            const {op,arg} = code[pc++];
            switch (op) {
                case "const": stack.push(arg); break;
                case "load": stack.push(locals[arg]); break;
                case "store": locals[arg] = stack.pop(); break;
                case "neg": stack.push(integer(-integer(stack.pop()))); break;
                case "jump": pc = arg; break;
                case "false": {
                    const value = stack.pop();
                    if (typeof value === "string") throw Error("Expected integer or boolean");
                    if (!value) pc = arg;
                    break;
                }
                case "call": {
                    const args = stack.splice(stack.length - functions.get(arg).arity);
                    stack.push(execute(arg,args,depth+1));
                    break;
                }
                case "print": lines.push(text(String(stack.pop()))); break;
                case "return": return stack.pop();
                default: {
                    const b = stack.pop();
                    stack.push(binary(op,stack.pop(),b));
                }
            }
        }
    }
    execute("main",[],0);
    return lines.join("\n");
}
if (typeof module !== "undefined") module.exports = runNexa;
