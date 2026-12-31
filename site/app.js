const get = id => document.getElementById(id);
const code = get("code");
const samples = [code.value, 'fn main() {\n    let name = "Nexa";\n    print("Hello, " + name + "!");\n}', 'fn main() {\n    print((100 - 16) / 2);\n}'];
get("sample").onchange = event => {
    code.value = samples[event.target.selectedIndex];
    get("output").textContent = "Press Run to try the code.";
};
get("run").onclick = () => {
    try { get("output").textContent = runNexa(code.value) || "(no output)"; }
    catch (error) { get("output").textContent = error.message; }
};
