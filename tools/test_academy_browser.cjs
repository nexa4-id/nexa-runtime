// Chromium smoke test for the Ubuntu CI runner. The test page uses local assets only.
const {execFileSync} = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");
const {pathToFileURL} = require("node:url");
const assert = require("node:assert/strict");

function exercise() {
    function check(ok, reason) { if (!ok) throw new Error(reason); }
    function visit(value) { location.hash = value; render(); }
    check(document.documentElement.lang === "id","language");
    check(innerWidth > 0 && document.body.scrollWidth <= innerWidth,"lesson width");
    check(el("lessons").querySelectorAll("a").length === 50,"outline");
    el("code").value = "print(score);";
    el("code").dispatchEvent(new Event("input"));
    el("check").click();
    check(done(1) && el("output").textContent === "42","editor");
    visit("4");
    el("choices").querySelectorAll("input")[1].click();
    el("submit").click();
    check(done(4),"quiz");
    visit("progress");
    check(el("issue").hidden && el("ring").textContent === "4%","score");
    check(document.body.scrollWidth <= innerWidth,"dashboard width");
    state.passed = course.map((_, i) => i+1);
    dashboard();
    el("name").value = "Test Student";
    window.print = () => {
        check(!el("certificate").hidden && el("recipient").textContent === "Test Student","certificate");
        document.body.dataset.academy = "verified";
    };
    el("print").click();
}
fs.mkdirSync("target",{recursive:true});
const dir = fs.mkdtempSync(path.resolve("target/academy-browser-"));
try {
    for (const f of ["academy.css","academy.js","course.js","play.js"]) fs.copyFileSync("site/"+f,path.join(dir,f));
    const page = path.join(dir,"academy.html");
    const html = fs.readFileSync("site/academy.html","utf8");
    fs.writeFileSync(page,html.replace("</body>",`<script>addEventListener("load", ${exercise.toString()})</script></body>`));
    for (const width of [390,1280]) {
        const output = execFileSync(process.env.CHROME_BIN || "google-chrome",[
            "--headless","--disable-gpu","--no-first-run","--user-data-dir="+path.join(dir,"profile-"+width),
            "--window-size="+width+",900","--dump-dom",pathToFileURL(page).href+"?lang=id"
        ],{encoding:"utf8",timeout:30000});
        assert.match(output,/<body data-academy="verified"/);
    }
    console.log("Browser checks passed on narrow and wide screens");
} finally {
    fs.rmSync(dir,{recursive:true,force:true,maxRetries:3});
}
