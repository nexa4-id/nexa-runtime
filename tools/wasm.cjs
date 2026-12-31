// Run a trusted Nexa Wasm module with integer output.
const fs = require('node:fs');
const buffer = fs.readFileSync(process.argv[2]);
const lines = [];
const app = new WebAssembly.Instance(new WebAssembly.Module(buffer), {
    env: {print(value) { lines.push(value.toString()); }}
});
app.exports.main();
for (const line of lines) console.log(line);
