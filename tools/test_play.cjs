const fs = require("node:fs");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const html = fs.readFileSync("site/index.html", "utf8");
const elements = Object.fromEntries([...html.matchAll(/ id="([^"]+)"/g)].map(m => [m[1], {}]));
elements.code.value = html.split('rows="8">')[1].split("</textarea>")[0];
elements["registry-setup"].textContent = html.split('id="registry-setup">')[1].split("</pre>")[0];
const context = vm.createContext({URL, location: new URL("https://nexa.example/"), document: {getElementById: id => elements[id]}});
for (const name of ["play", "app"])
    vm.runInContext(fs.readFileSync("site/" + name + ".js", "utf8"), context, {timeout: 1000});
assert.equal(elements["registry-setup"].textContent.split("https://nexa.example").length, 3);
for (const [selectedIndex, text] of ["Hello, Nexa!\n42", "Hello, Nexa!", "42"].entries()) {
    elements.sample.onchange({target:{selectedIndex}});
    elements.run.onclick();
    assert.equal(elements.output.textContent, text);
}
elements.code.value = "fn main(){print(1/0);}";
elements.run.onclick();
assert.match(elements.output.textContent, /zero/);
console.log("Playground example switching, execution and errors passed");
