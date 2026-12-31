"use strict";
const el = id => document.getElementById(id);
const params = new URLSearchParams(location.search);
let idn = params.get("lang") === "id";
const tr = text => text.split("|")[idn ? 1 : 0] ?? text;
function label(id, value) { el(id).textContent = tr(value); }
function make(tag, text, parent) {
    const node = document.createElement(tag);
    node.textContent = text;
    parent.append(node);
    return node;
}
const key = "nexa.academy.v1";
let state = {passed:[], drafts:{}, last:1};
function storageError() {
    el("storage").hidden = false;
    label("storage","Storage unavailable. Progress is temporary.|Penyimpanan tidak tersedia. Progres hanya sementara.");
}
try {
    const saved = JSON.parse(localStorage.getItem(key));
    if (saved && Array.isArray(saved.passed)) {
        state.passed = [...new Set(saved.passed.filter(n => Number.isInteger(n) && course[n-1]))];
        if (Number.isInteger(saved.last) && course[saved.last-1]) state.last = saved.last;
        for (const [n, body] of Object.entries(saved.drafts || {})) {
            if (/^\d+$/.test(n) && course[n-1]?.cases && typeof body === "string" && body.length <= 3000)
                state.drafts[n] = body;
        }
        if (Number.isFinite(saved.date) && saved.date > 0 && saved.date <= Date.now()) state.date = saved.date;
    }
} catch { storageError(); }
function save() {
    try { localStorage.setItem(key, JSON.stringify(state)); } catch { storageError(); }
}
const done = n => state.passed.includes(n);
const pad = n => String(n).padStart(2, "0");
const firstOpen = () => course.findIndex((_,i) => !done(i+1)) + 1;
let current, item;
function feedback(message, success = false) {
    el("feedback").classList.toggle("pass", success);
    el("feedback").textContent = message;
}
function outline() {
    el("lessons").replaceChildren();
    el("bar").value = state.passed.length;
    el("count").textContent = state.passed.length + "/50";
    units.forEach((name, u) => {
        const group = make("details", "", el("lessons"));
        group.open = Math.floor((current-1)/10) === u;
        make("summary", (u+1) + ". " + tr(name), group);
        for (let n = u*10+1; n <= u*10+10; n++) {
            const a = make("a", "", group);
            a.href = "#" + n;
            make("span",pad(n),a);
            a.append(tr(course[n-1].title));
            if (n === current) a.setAttribute("aria-current","step");
            if (done(n)) make("b","✓",a).setAttribute("aria-label",tr("Passed|Lulus"));
        }
    });
}
function pass() {
    if (!done(current)) state.passed.push(current);
    if (state.passed.length === course.length && !state.date) state.date = Date.now();
    save();
    outline();
    label("kind","✓ Passed|✓ Lulus");
    feedback(tr("Correct!|Benar!") + " " + (item.cases ? tr("All three inputs passed.|Ketiga input lulus.") : tr(item.hint)),true);
    if (state.passed.length === course.length) {
        el("next").href = "#progress";
        label("next","Certificate →|Sertifikat →");
    }
}
function source(row) {
    const args = item.names.map((name,i) => "    let " + name + " = " + JSON.stringify(row[i]) + ";");
    return "fn main() {\n" + args.join("\n");
}
function program(row) {
    return source(row) + "\n    " + el("code").value.replaceAll("\n","\n    ") + "\n}";
}
function run(grade) {
    feedback("");
    el("output").textContent = "—";
    for (const [i,row] of item.cases.entries()) {
        if (i && !grade) break;
        const values = item.names.map((name,j) => name+" = "+JSON.stringify(row[j])).join(", ");
        try {
            const output = runNexa(program(row));
            if (!i) el("output").textContent = output || tr("(no output)|(tanpa keluaran)");
            if (grade && output !== String(row.at(-1))) {
                feedback(values + "\n" + tr("Expected: |Target: ") + row.at(-1) + "\n" + tr("Received: |Hasil: ") + output);
                return;
            }
        } catch (e) {
            feedback(values + "\n" + e.message);
            return;
        }
    }
    if (grade) pass();
}
el("run").onclick = () => run(false);
el("check").onclick = () => run(true);
el("code").oninput = () => {
    state.drafts[current] = el("code").value;
    save();
    feedback("");
    el("output").textContent = "—";
};
el("code").onkeydown = event => {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
        event.preventDefault();
        run(true);
    }
};
el("reset").onclick = () => {
    if (!confirm(tr("Replace this draft with the starter?|Ganti draf ini dengan kode awal?"))) return;
    el("code").value = "print(0);";
    el("code").oninput();
};
el("download").onclick = () => {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([program(item.cases[0])+"\n"],{type:"text/plain;charset=utf-8"}));
    a.download = "lesson-" + pad(current) + ".nx";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
};
el("quiz").onsubmit = event => {
    event.preventDefault();
    const chosen = new FormData(el("quiz")).get("answer");
    if (chosen === String(item.answer)) pass();
    else feedback(tr("Try again. |Coba lagi. ") + tr(item.hint));
};
el("quiz").onchange = () => feedback("");
function lesson() {
    item = course[current-1];
    state.last = current;
    save();
    outline();
    el("contents").open = innerWidth > 800;
    const active = document.querySelector('#lessons a[aria-current]');
    if (active && el("contents").open) active.scrollIntoView({block:"nearest"});
    el("unit").textContent = pad(current) + " / 50  ·  " + tr(units[Math.floor((current-1)/10)]);
    label("kind", done(current) ? "✓ Passed|✓ Lulus" : item.cases ? "Code|Kode" : "Quiz|Kuis");
    label("title",item.title);
    label("prompt",item.prompt);
    label("guide", "Download the bilingual CLI course guide (.md) ↓|Unduh panduan latihan CLI dua bahasa (.md) ↓");
    el("coding").hidden = !item.cases;
    el("quiz").hidden = !!item.cases;
    feedback("");
    el("help").open = false;
    el("help").hidden = !item.cases;
    label("hint",item.hint);
    label("scope", item.cases ? "Edit the highlighted block. Run uses the example. Check tests three inputs. The browser supports let, print, strings and integer arithmetic.|Ubah blok yang disorot. Jalankan memakai contoh. Pemeriksaan memakai tiga input. Browser mendukung let, print, teks, dan aritmetika bilangan bulat." : "Try classes, workers and HTTP servers with the full CLI course.|Praktikkan kelas, worker, dan server HTTP lewat latihan CLI.");
    if (item.cases) {
        el("prefix").textContent = source(item.cases[0]);
        el("code").value = state.drafts[current] ?? "print(0);";
        el("expected").textContent = item.cases[0].at(-1);
        el("output").textContent = "—";
    } else {
        el("choices").replaceChildren();
        item.options.forEach((text,i) => {
            const option = make("label","",el("choices"));
            const input = make("input","",option);
            Object.assign(input,{type:"radio",name:"answer",value:String(i),required:true});
            option.append(tr(text));
        });
    }
    el("prev").hidden = current === 1;
    el("prev").href = "#" + (current-1);
    const finish = current === course.length || firstOpen() === 0;
    el("next").href = finish ? "#progress" : "#" + (current+1);
    label("next",finish ? "Dashboard →|Dasbor →" : "Next →|Berikutnya →");
}
function dashboard() {
    const count = state.passed.length;
    el("ring").style.setProperty("--done",count*2+"%");
    el("ring").textContent = count*2+"%";
    el("overview").textContent = count + tr(" of 50 passed| dari 50 lulus");
    el("resume").href = "#" + (firstOpen() || 1);
    label("resume", firstOpen() ? "First unfinished lesson →|Latihan pertama yang belum lulus →" : "Review →|Tinjau →");
    el("totals").replaceChildren();
    const codes = state.passed.filter(n => course[n-1].cases).length;
    for (const [title, score] of [["Coding tasks|Latihan kode",codes+"/30"],["Quizzes|Kuis",(count-codes)+"/20"]])
        make("strong",score,make("div",tr(title),el("totals")));
    el("modules").replaceChildren();
    units.forEach((name,u) => {
        const start = u*10+1;
        const ids = Array.from({length:10},(_,i)=>start+i);
        const score = ids.filter(done).length;
        const card = make("a","",el("modules"));
        card.className = "module";
        card.href = "#" + (ids.find(n=>!done(n)) || start);
        const row = make("div","",card);
        row.className = "row";
        make("b",(u+1)+". "+tr(name),row);
        make("span",score+"/10",row);
        const bar = make("progress","",card);
        bar.max = 10;
        bar.value = score;
        bar.setAttribute("aria-label",tr(name));
    });
    el("issue").hidden = count !== course.length;
    label("award-desc",count === course.length ?
        "Enter your name and choose Print or Save as PDF. This is a personal record of self-study.|Masukkan nama dan pilih Cetak atau Simpan sebagai PDF. Sertifikat ini adalah catatan belajar mandiri." :
        "Pass all 50 activities to unlock your printable certificate.|Lulus semua 50 kegiatan untuk membuka sertifikat cetak.");
}
el("issue").onsubmit = event => {
    event.preventDefault();
    const name = el("name").value.trim();
    if (firstOpen()) return;
    if (!name) { el("name").value = ""; el("name").reportValidity(); return; }
    el("recipient").textContent = name;
    label("cert-title","Certificate of completion|Sertifikat penyelesaian");
    label("achievement","Completed 30 coding exercises and 20 quizzes across five modules.|Telah menyelesaikan 30 latihan kode dan 20 kuis dalam lima modul.");
    label("disclaimer","Self-study · Locally generated · No identity verification|Belajar mandiri · Dibuat secara lokal · Tanpa verifikasi identitas");
    el("date").textContent = new Date(state.date || Date.now()).toLocaleDateString(idn?"id-ID":"en-GB",{dateStyle:"long"});
    el("certificate").hidden = false;
    window.print();
    el("certificate").hidden = true;
};
function render() {
    const stats = location.hash === "#progress";
    const n = Number(location.hash.slice(1));
    current = Number.isInteger(n) && course[n-1] ? n : state.last;
    el("stats").hidden = !stats;
    el("workspace").hidden = stats;
    el("study").href = "#" + current;
    for (const tab of ["study","dashboard"]) el(tab).removeAttribute("aria-current");
    el(stats?"dashboard":"study").setAttribute("aria-current","page");
    if (stats) dashboard(); else lesson();
    window.scrollTo(0,0);
    if (stats) el("resume").focus({preventScroll:true});
    else el("title").focus({preventScroll:true});
}
function language() {
    document.documentElement.lang = idn ? "id" : "en";
    document.title = tr("Nexa Academy · 50 interactive lessons|Nexa Academy · 50 latihan interaktif");
    el("home").href = idn ? "id.html" : "index.html";
    for (const [key,value] of Object.entries({
        study:"Lessons|Pelajaran",dashboard:"Dashboard|Dasbor",lang:"Bahasa Indonesia|English",
        outline:"Course|Kurikulum",download:"Save .nx|Simpan .nx",check:"Check answer|Periksa jawaban",
        run:"Run example|Jalankan contoh",reset:"Reset|Atur ulang","expected-label":"Expected|Target","actual-label":"Output|Hasil",
        question:"Choose one answer|Pilih satu jawaban",submit:"Submit answer|Kirim jawaban","hint-label":"Show a hint|Lihat petunjuk",
        prev:"← Previous|← Sebelumnya",eyebrow:"Your progress|Progres Anda","award-title":"Certificate of completion|Sertifikat penyelesaian",
        "name-label":"Name|Nama",print:"Print certificate|Cetak sertifikat",

        privacy:"One point per activity. A pass stays earned after edits. Drafts and scores stay in this browser, separately from the CLI. Clearing site data removes them.|Satu poin per kegiatan. Nilai lulus tetap tersimpan setelah kode diubah. Draf dan nilai disimpan di browser ini, terpisah dari CLI. Menghapus data situs akan menghapus keduanya."
    })) label(key,value);
    el("code").setAttribute("aria-label",tr("Edit the body of main|Ubah isi fungsi main"));
    el("bar").setAttribute("aria-label",tr("Course progress|Progres kursus"));
    if (!el("storage").hidden) storageError();
    render();
}
el("lang").onclick = () => {
    idn = !idn;
    if (location.protocol === "https:" || location.protocol === "http:") {
        params.set("lang",idn ? "id" : "en");
        history.replaceState(null,"","?"+params+location.hash);
    }
    language();
};
window.addEventListener("hashchange",render);
language();
