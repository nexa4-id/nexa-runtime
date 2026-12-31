const fs = require("node:fs");
const vm = require("node:vm");
const assert = require("node:assert/strict");
for (const [page, lang, greeting] of [["index", "en", "Hello"], ["id", "id", "Halo"]]) {
    const html = fs.readFileSync("site/" + page + ".html", "utf8");
    let saved;
    const anchor = { click() { saved = this.download; } };
    const elements = Object.fromEntries([...html.matchAll(/ id="([^"]+)"/g)].map(m => [m[1], {}]));
    elements.code.value = html.split('rows="8">')[1].split("</textarea>")[0];
    elements["registry-setup"].textContent = html.split('id="registry-setup">')[1].split("</pre>")[0];
    const cards = ["windows", "linux", "macos", "linux macos", "vsix"].map(platform => ({dataset:{platform}}));
    const context = vm.createContext({URL, Blob, setTimeout: fn => fn(), location: new URL("https://nexa.example/"), document: {querySelectorAll: () => cards, documentElement: {lang}, createElement: () => anchor, getElementById: id => elements[id]}});
    for (const name of ["play", "app"])
        vm.runInContext(fs.readFileSync("site/" + name + ".js", "utf8"), context, {timeout: 1000});
    assert.equal(elements["registry-setup"].textContent.split("https://nexa.example").length, 3);
    for (const [selectedIndex, text] of [greeting+", Nexa!\n42", greeting+", Nexa!", "42"].entries()) {
        elements.sample.onchange({target:{selectedIndex}});
        elements.run.onclick();
        assert.equal(elements.output.textContent, text);
    }
    for (const os of ["linux", "windows", "macos", ""]) {
        elements.platform.value = os;
        elements.platform.onchange();
        for (const card of cards)
            assert.equal(card.hidden, !!os && card.dataset.platform !== "vsix" && !card.dataset.platform.includes(os));
    }
    elements.challenge.open = true;
    for (const [selectedIndex, [before, after]] of [["= 7", "= 8"], ['"Nexa"', lang === "en" ? '"World"' : '"Dunia"'], ["16","10"]].entries()) {
        elements.sample.onchange({target:{selectedIndex}});
        elements.run.onclick();
        assert.match(elements.feedback.textContent, /Try again|Coba lagi/);
        elements.code.value = elements.code.value.replace(before, after);
        elements.code.oninput();
        assert.equal(elements.feedback.textContent, "");
        elements.run.onclick();
        assert.match(elements.feedback.textContent, /Correct|Berhasil/);
    }
    elements.code.value = "fn main(){print(1/0);}";
    elements.run.onclick();
    assert.match(elements.output.textContent, lang === "en" ? /zero/ : /nol/);
    assert.equal(elements.feedback.textContent, "");
    elements.save.onclick();
    assert.equal(saved,"main.nx");
}
console.log("Bilingual playground example switching, execution and errors passed");
