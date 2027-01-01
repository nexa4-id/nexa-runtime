const get = id => document.getElementById(id);
const indonesian = document.documentElement.lang === "id";
const code = get("code");
if (typeof location !== "undefined" && location.protocol === "https:") {
    const setup = get("registry-setup");
    const registry = new URL(".", location.href).href.replace(/\/$/, "");
    setup.textContent = setup.textContent.replaceAll("https://nexa4-id.github.io/nexa-runtime", registry);
}
const samples = [code.value, 'fn main() {\n    let name = "Nexa";\n    print("Hello, " + name + "!");\n}', 'fn main() {\n    print((100 - 16) / 2);\n}'];
samples.push(`fn square(x) { return x * x; }
fn main() {
    let i = 1;
    while (i <= 3) {
        print(square(i));
        i = i + 1;
    }
}`, `fn factorial(n) {
    if (n <= 1) { return 1; }
    return n * factorial(n - 1);
}
fn main() { print(factorial(5)); }`);
if (indonesian) samples[1] = samples[1].replace("Hello", "Halo");
get("save").onclick = () => {
    const link = document.createElement("a");
    const url = URL.createObjectURL(new Blob([code.value], {type: "text/plain;charset=utf-8"}));
    link.href = url;
    link.download = "main.nx";
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
};
const exercises = indonesian ? [
    ["Ubah tugas menjadi 8 agar baris kedua menampilkan 48.", "Halo, Nexa!\n48"],
    ['Ubah nama "Nexa" menjadi "Dunia" agar muncul Halo, Dunia!', "Halo, Dunia!"],
    ["Ubah 16 menjadi 10 agar hasilnya 45.", "45"],
    ["Ubah batas perulangan menjadi 4 untuk menampilkan kuadrat 1 sampai 4.", "1\n4\n9\n16"],
    ["Hitung faktorial 6.", "720"]
] : [
    ["Change jobs to 8 so the second line prints 48.", "Hello, Nexa!\n48"],
    ['Change "Nexa" to "World" so the program prints Hello, World!', "Hello, World!"],
    ["Change 16 to 10 so the result is 45.", "45"],
    ["Change the loop bound to 4 to print the first four squares.", "1\n4\n9\n16"],
    ["Calculate the factorial of 6.", "720"]
];
let active = 0;
function updateExercise() {
    get("exercise").textContent = exercises[active][0];
    get("feedback").textContent = "";
}
updateExercise();
get("challenge").hidden = false;
code.oninput = () => { get("feedback").textContent = ""; };
get("sample").onchange = event => {
    active = event.target.selectedIndex;
    code.value = samples[active];
    updateExercise();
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
        "Execution limit exceeded": "Batas instruksi tercapai. Periksa kondisi perulangan.",
        "Call depth exceeded": "Batas kedalaman pemanggilan fungsi tercapai.",
        "Block too deep": "Blok terlalu dalam.",
        "Expected matching types": "Gunakan tipe yang sama."
    };
    return translations[message] || message
        .replace("Unknown variable ", "Variabel tidak dikenal ")
        .replace("Unknown function ", "Fungsi tidak dikenal ")
        .replace("Unexpected character at ", "Karakter tidak dikenal pada posisi ")
        .replace("Expected an integer, string or declared variable", "Gunakan bilangan bulat, teks, atau variabel yang sudah dibuat")
        .replace(/^Expected /, "Diperlukan ")
        .replace(" at token ", " pada token ");
}
get("run").onclick = () => {
    get("feedback").textContent = "";
    try {
        const result = runNexa(code.value);
        get("output").textContent = result || (indonesian ? "(tanpa keluaran)" : "(no output)");
        if (get("challenge").open) {
            get("feedback").textContent = result === exercises[active][1]
                ? (indonesian ? "Berhasil! Coba contoh lain." : "Correct! Try another example.")
                : (indonesian ? "Coba lagi. Target keluaran" : "Try again. Expected output") + "\n" + exercises[active][1];
        }
    } catch (error) { get("output").textContent = errorText(error.message); }
};
const platform = get("platform");
get("platform-picker").hidden = false;
platform.onchange = () => {
    for (const item of document.querySelectorAll("[data-platform]")) {
        const targets = item.dataset.platform.split(" ");
        item.hidden = !!platform.value && !targets.includes("vsix") && !targets.includes(platform.value);
    }
};
platform.onchange();
