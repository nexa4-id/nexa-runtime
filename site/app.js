const get = id => document.getElementById(id);
const indonesian = document.documentElement.lang === "id";
const code = get("code");
if (typeof location !== "undefined" && location.protocol === "https:") {
    const setup = get("registry-setup");
    const registry = new URL(".", location.href).href.replace(/\/$/, "");
    setup.textContent = setup.textContent.replaceAll("https://nexa4-id.github.io/nexa-runtime", registry);
}
const samples = [code.value, 'fn main() {\n    let name = "Nexa";\n    print("Hello, " + name + "!");\n}', 'fn main() {\n    print((100 - 16) / 2);\n}'];
if (indonesian) samples[1] = samples[1].replace("Hello", "Halo");
get("save").onclick = () => {
    const link = document.createElement("a");
    const url = URL.createObjectURL(new Blob([code.value], {type: "text/plain;charset=utf-8"}));
    link.href = url;
    link.download = "main.nx";
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
};
get("sample").onchange = event => {
    code.value = samples[event.target.selectedIndex];
    get("output").textContent = indonesian ? "Tekan Jalankan untuk mencoba kode." : "Press Run to try the code.";
};
function errorText(message) {
    if (!indonesian) return message;
    const translations = {
        "Limit is 4096 characters": "Batasnya 4096 karakter.",
        "Division by zero": "Pembagi tidak boleh nol.",
        "Integer overflow": "Hasil di luar rentang bilangan bulat 64 bit.",
        "Text limit exceeded": "Teks terlalu panjang.",
        "Expression too deep": "Ekspresi terlalu dalam.",
        "Expected integer": "Gunakan bilangan bulat.",
        "Use integers or join two strings with +": "Gunakan bilangan bulat atau gabungkan dua teks dengan +.",
        "Invalid or duplicate variable": "Nama variabel tidak valid atau sudah digunakan.",
        "Only one main function is supported": "Gunakan satu fungsi main saja."
    };
    return translations[message] || message
        .replace("Unexpected character at ", "Karakter tidak dikenal pada posisi ")
        .replace("Expected an integer, string or declared variable", "Gunakan bilangan bulat, teks, atau variabel yang sudah dibuat")
        .replace(/^Expected /, "Diperlukan ")
        .replace(" at token ", " pada token ");
}
get("run").onclick = () => {
    try { get("output").textContent = runNexa(code.value) || (indonesian ? "(tanpa keluaran)" : "(no output)"); }
    catch (error) { get("output").textContent = errorText(error.message); }
};
