// Small browser interpreter for the introductory subset. Never evaluate JS input.
function runNexa(source) {
    if (source.length > 4096) throw Error("Limit is 4096 characters");
    const token = /\s+|\/\/[^\n]*|"(?:\\["\\nrt]|[^"\\\r\n])*"|[A-Za-z_]\w*|\d+|[()+*/{};=\-]/y;
    const tokens = [];
    for (let i = 0; i < source.length;) {
        token.lastIndex = i;
        const found = token.exec(source);
        if (!found) throw Error("Unexpected character at " + (i + 1));
        if (!/^\s|^\/\//.test(found[0])) tokens.push(found[0]);
        i = token.lastIndex;
    }
    let pos = 0, budget = 65536;
    const locals = new Map(), lines = [];
    const peek = () => tokens[pos];
    function take(expected) {
        if (peek() !== expected) throw Error("Expected " + expected + " at token " + (pos + 1));
        pos++;
    }
    function checked(x) {
        if (typeof x === "bigint" && BigInt.asIntN(64, x) !== x) throw Error("Integer overflow");
        if (typeof x === "string" && (budget -= x.length) < 0) throw Error("Text limit exceeded");
        return x;
    }
    function expr(min = 1, depth = 0) {
        if (depth > 48) throw Error("Expression too deep");
        const t = tokens[pos++];
        let x;
        if (t === "(") { x = expr(1, depth + 1); take(")"); }
        else if (t === "-") {
            x = expr(3, depth + 1);
            if (typeof x !== "bigint") throw Error("Expected integer");
            x = checked(-x);
        } else if (t && t.startsWith('"')) x = JSON.parse(t);
        else if (t && /^\d+$/.test(t)) x = checked(BigInt(t));
        else if (locals.has(t)) x = locals.get(t);
        else throw Error("Expected an integer, string or declared variable at token " + pos);
        while (true) {
            const op = peek();
            const rank = op === "+" || op === "-" ? 1 : op === "*" || op === "/" ? 2 : 0;
            if (rank < min) return x;
            pos++;
            const y = expr(rank + 1, depth + 1);
            if (typeof x !== typeof y || (typeof x === "string" && op !== "+"))
                throw Error("Use integers or join two strings with +");
            if (op === "/" && y === 0n) throw Error("Division by zero");
            x = checked(op === "+" ? x + y : op === "-" ? x - y : op === "*" ? x * y : x / y);
        }
    }
    for (const t of ["fn", "main", "(", ")", "{"]) take(t);
    while (peek() !== "}") {
        if (peek() === "let") {
            take("let");
            const name = tokens[pos++];
            if (!name || !/^[A-Za-z_]\w*$/.test(name) || locals.has(name) ||
                /^(fn|let|print|if|else|while|return|break|continue|true|false|null)$/.test(name))
                throw Error("Invalid or duplicate variable");
            take("=");
            locals.set(name, expr());
        } else {
            take("print"); take("(");
            lines.push(String(checked(expr())));
            take(")");
        }
        take(";");
    }
    take("}");
    if (pos !== tokens.length) throw Error("Only one main function is supported");
    return lines.join("\n");
}
if (typeof module !== "undefined") module.exports = runNexa;
