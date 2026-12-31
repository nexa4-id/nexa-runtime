use crate::{compiler, Vm};
use std::{fs, io::Write, path::Path};

const STATE: &str = ".nexa-academy-v1";
const GUIDE: &str = include_str!("../../academy/README.md");
pub(super) const HELP: &str = "Nexa Academy (English / Indonesia)
  nexa learn start DIRECTORY
  nexa learn lesson NUMBER
  nexa learn check NUMBER
  nexa learn progress";

struct Lesson {
    title: &'static str,
    starter: &'static str,
    cases: &'static [(&'static str, f64)],
}

const COURSE: &[Lesson] = &[
    Lesson {
        title: "Basics / Dasar pemrograman",
        starter: include_str!("../../academy/01.nx"),
        cases: &[("2", 120.), ("0", 0.), ("7", 420.)],
    },
    Lesson {
        title: "Variables, functions and loops / Variabel, fungsi dan perulangan",
        starter: include_str!("../../academy/02.nx"),
        cases: &[("4", 10.), ("0", 0.), ("1", 1.), ("10", 55.)],
    },
    Lesson {
        title: "Objects and inheritance / Objek dan pewarisan",
        starter: include_str!("../../academy/03.nx"),
        cases: &[("[50,8]", 42.), ("[20,30]", 0.), ("[90,0]", 90.)],
    },
    Lesson {
        title: "Parallel computing / Komputasi paralel",
        starter: include_str!("../../academy/04.nx"),
        cases: &[("[3,4]", 25.), ("[-2,5]", 29.), ("[0,0]", 0.)],
    },
    Lesson {
        title: "Machine learning / Pembelajaran mesin",
        starter: include_str!("../../academy/05.nx"),
        cases: &[
            ("[0.0,2.0,4.0]", 1.6),
            ("[1.0,2.0,1.0]", 0.6),
            ("[2.0,1.0,2.0]", 2.),
        ],
    },
    Lesson {
        title: "Backend and REST / Backend dan REST",
        starter: include_str!("../../academy/06.nx"),
        cases: &[
            (r#"{"price":12,"quantity":3}"#, 41.),
            (r#"{"price":25,"quantity":4}"#, 100.),
            (r#"{"price":55,"quantity":2}"#, 110.),
        ],
    },
];

fn start(dir: &str) -> Result<String, String> {
    let root = Path::new(dir);
    if dir.starts_with('-') || root.file_name().is_none() {
        return Err("Choose a new directory / Pilih folder baru".into());
    }
    if let Some(parent) = root.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::create_dir(root).map_err(|e| format!("cannot create {dir}: {e}"))?;
    fs::create_dir(root.join(STATE)).map_err(|e| e.to_string())?;
    for (i, lesson) in COURSE.iter().enumerate() {
        super::project::write_new(&root.join(format!("{:02}.nx", i + 1)), lesson.starter)?;
    }
    super::project::write_new(&root.join("README.md"), GUIDE)?;
    super::project::write_new(&root.join(".gitignore"), &format!("{STATE}/\n"))?;
    Ok(format!("Open / Buka {dir}\nEdit / Ubah 01.nx\nnexa run 01.nx\nnexa learn check 1\nnexa learn progress"))
}

fn state() -> Result<&'static Path, String> {
    let path = Path::new(STATE);
    if path.is_symlink() || !path.is_dir() {
        return Err(
            "Open your Academy folder / Buka folder Academy\nnexa learn start academy".into(),
        );
    }
    Ok(path)
}

fn fingerprint(lesson: &Lesson, source: &str) -> String {
    super::project::hash(&format!("{:?}\n{source}", lesson.cases))
}

fn progress() -> Result<String, String> {
    let dir = state()?;
    let mut rows = Vec::new();
    let mut passed = 0;
    for (i, lesson) in COURSE.iter().enumerate() {
        let n = i + 1;
        let saved = fs::read_to_string(dir.join(format!("{n:02}.passed"))).ok();
        let status = match fs::read_to_string(format!("{n:02}.nx")) {
            Err(_) => "missing / tidak terbaca",
            Ok(source) => match saved {
                Some(hash) if hash == fingerprint(lesson, &source) => {
                    passed += 1;
                    "passed / lulus"
                }
                Some(_) => "recheck / periksa ulang",
                None => "pending / belum lulus",
            },
        };
        rows.push(format!("{n:02}  [{status}] {}", lesson.title));
    }
    Ok(format!(
        "{passed}/{} passed / lulus\n{}",
        COURSE.len(),
        rows.join("\n")
    ))
}

fn check(n: usize, lesson: &Lesson) -> Result<String, String> {
    let dir = state()?;
    let file = format!("{n:02}.nx");
    let source = fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?;
    let code = compiler::compile(&source)?;
    let mut vm = Vm::new(2).map_err(|e| e.to_string())?;
    // The no-input demo must match the first example too.
    let demo = ("null", lesson.cases[0].1);
    for &(input, expected) in lesson.cases.iter().chain([&demo]) {
        let lines = vm.run_input(&code, input)?;
        let correct =
            matches!(lines, [line] if line.parse::<f64>().is_ok_and(|x| (x-expected).abs() < 1e-8));
        if !correct {
            return Err(format!("{file} input {input}\nExpected / Target: {expected}\nGot / Hasil: {lines:?}\nRead the hint / Baca petunjuk: nexa learn lesson {n}"));
        }
    }
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    tmp.write_all(fingerprint(lesson, &source).as_bytes())
        .map_err(|e| e.to_string())?;
    tmp.persist(dir.join(format!("{n:02}.passed")))
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "{file} passed / lulus ({} cases)\n{}",
        lesson.cases.len() + 1,
        progress()?
    ))
}

pub(super) fn command(args: &[String]) -> Result<String, String> {
    match args {
        [op, dir] if op == "start" => start(dir),
        [op] if op == "progress" => progress(),
        [op, arg] if op == "lesson" || op == "check" => {
            let n = arg
                .parse::<usize>()
                .ok()
                .filter(|n| (1..=COURSE.len()).contains(n))
                .ok_or_else(|| format!("Lesson / Pelajaran 1-{}", COURSE.len()))?;
            let lesson = &COURSE[n - 1];
            if op == "lesson" {
                Ok(format!("{}\n\n{}", lesson.title, lesson.starter))
            } else {
                check(n, lesson)
            }
        }
        _ => Err(HELP.into()),
    }
}
