//! Direct Core integer backend. The generated code uses no Nexa VM or Rust runtime.
mod image;
use nexa_runtime::compiler::Instruction as I;
use std::{collections::HashMap, io::Write};
#[derive(Clone, Copy, PartialEq)]
enum Os {
    Windows,
    Linux,
    Mac,
}
#[derive(Default)]
struct Code {
    bytes: Vec<u8>,
    labels: HashMap<String, usize>,
    fix: Vec<(usize, String)>,
    // Expression slots 0..4 reside in r8..r11 until a call spills them.
    live: u8,
    // Keep frequently accessed locals in callee-saved registers across calls.
    pinned: Vec<usize>,
    base: usize,
    depth: usize,
}
impl Code {
    fn put(&mut self, b: &[u8]) {
        self.bytes.extend(b);
    }
    fn int(&mut self, n: i32) {
        self.put(&n.to_le_bytes());
    }
    fn label(&mut self, s: &str) {
        self.labels.insert(s.into(), self.bytes.len());
    }
    fn branch(&mut self, op: &[u8], s: &str) {
        self.put(op);
        self.fix.push((self.bytes.len(), s.into()));
        self.int(0);
    }
    fn finish(mut self) -> Result<Vec<u8>, String> {
        for (pos, name) in self.fix {
            let target = *self
                .labels
                .get(&name)
                .ok_or_else(|| format!("missing target {name}"))?;
            let delta = target as i64 - pos as i64 - 4;
            self.bytes[pos..pos + 4].copy_from_slice(
                &i32::try_from(delta)
                    .map_err(|_| "program too large")?
                    .to_le_bytes(),
            );
        }
        Ok(self.bytes)
    }
    fn assign(&mut self, ops: &[I]) {
        let mut weights = vec![0usize; self.base];
        let mut loops = vec![0i32; ops.len() + 1];
        for (pc, op) in ops.iter().enumerate() {
            if let I::Jump(to) = op {
                if *to < pc {
                    loops[*to] += 1;
                    loops[pc + 1] -= 1;
                }
            }
        }
        let mut depth = 0;
        for (op, delta) in ops.iter().zip(loops) {
            depth += delta;
            if let I::Load(n) | I::Store(n) = op {
                weights[*n] += 1usize << (depth.min(4) * 2);
            }
        }
        self.pinned = (0..self.base).filter(|&s| weights[s] > 1).collect();
        self.pinned.sort_by_key(|&s| std::cmp::Reverse(weights[s]));
        self.pinned.truncate(3);
    }
    fn preserve(&mut self, save: bool) {
        for n in 0..self.pinned.len() {
            self.put(&[0x4c, if save { 0x89 } else { 0x8b }, 0xad + n as u8 * 8]);
            self.int(-8 * (self.base + 65 + n) as i32);
        }
    }
    fn local(&mut self, slot: usize, store: bool) {
        if let Some(reg) = self.pinned.iter().position(|s| *s == slot) {
            if store {
                self.put(&[0x49, 0x89, 0xc5 + reg as u8]);
            } else {
                self.put(&[0x4c, 0x89, 0xe8 + reg as u8 * 8]);
            }
            return;
        }
        self.put(&[0x48, if store { 0x89 } else { 0x8b }, 0x85]);
        self.int(-8 * (slot as i32 + 1));
    }
    fn push(&mut self) -> Result<(), String> {
        let n = self.depth;
        if n >= 64 {
            return Err("expression frame full".into());
        }
        if n < 4 {
            self.put(&[0x49, 0x89, 0xc0 + n as u8]);
            self.live |= 1 << n;
        } else {
            self.local(self.base + n, true);
        }
        self.depth += 1;
        Ok(())
    }
    fn pop(&mut self) -> Result<(), String> {
        self.depth = self.depth.checked_sub(1).ok_or("missing operand")?;
        let n = self.depth;
        if n < 4 && self.live & (1 << n) != 0 {
            self.put(&[0x4c, 0x89, 0xc0 + 8 * n as u8]);
            self.live &= !(1 << n);
        } else {
            self.local(self.base + n, false);
        }
        Ok(())
    }
    fn spill(&mut self) {
        for n in 0..4 {
            if self.live & (1 << n) != 0 {
                self.put(&[0x4c, 0x89, 0x85 + 8 * n as u8]);
                self.int(-8 * (self.base as i32 + n + 1));
            }
        }
        self.live = 0;
    }
    fn function(&mut self, name: &str, args: usize, ops: &[I]) -> Result<(), String> {
        self.base = ops
            .iter()
            .filter_map(|o| {
                if let I::Store(n) | I::Load(n) = o {
                    Some(n + 1)
                } else {
                    None
                }
            })
            .max()
            .unwrap_or(0)
            .max(args);
        if self.base > 128 {
            return Err("too many local slots".into());
        }
        self.assign(ops);
        self.label(&format!("fn:{name}"));
        self.put(&[0x41, 0xff, 0xcc]); // dec r12d, shared recursion budget
        self.branch(&[0x0f, 0x84], "error");
        self.put(&[0x55, 0x48, 0x89, 0xe5, 0x48, 0x81, 0xec]);
        self.int(((self.base + 64 + self.pinned.len()) * 8).next_multiple_of(16) as i32);
        self.preserve(true);
        for n in 0..args {
            self.put(&[0x48, 0x8b, 0x85]);
            self.int(16 + 8 * n as i32);
            self.local(n, true);
        }
        for (pc, op) in ops.iter().enumerate() {
            self.label(&format!("{name}:{pc}"));
            match op {
                I::Const(v) => {
                    self.put(&[0x48, 0xb8]);
                    self.put(&v.to_le_bytes());
                    self.push()?;
                }
                I::Load(n) => {
                    self.local(*n, false);
                    self.push()?;
                }
                I::Store(n) => {
                    self.pop()?;
                    self.local(*n, true);
                }
                I::Neg => {
                    self.pop()?;
                    self.put(&[0x48, 0xf7, 0xd8]);
                    self.branch(&[15, 128], "error");
                    self.push()?;
                }
                I::JumpIfFalse(to) => {
                    self.pop()?;
                    self.put(&[0x48, 0x85, 0xc0]);
                    self.branch(&[15, 132], &format!("{name}:{to}"));
                }
                I::Jump(to) => self.branch(&[0xe9], &format!("{name}:{to}")),
                I::Return => {
                    self.pop()?;
                    self.preserve(false);
                    self.put(&[0x41, 0xff, 0xc4, 0xc9, 0xc3]);
                }
                I::Print => {
                    self.pop()?;
                    self.branch(&[0xe8], "print");
                }
                I::Call(f, n) => {
                    self.spill();
                    let bytes = (*n * 8).next_multiple_of(16);
                    if n % 2 == 1 {
                        self.put(&[0x48, 0x83, 0xec, 8]);
                    }
                    for _ in 0..*n {
                        self.pop()?;
                        self.put(&[0x50]);
                    }
                    self.branch(&[0xe8], &format!("fn:{f}"));
                    self.put(&[0x48, 0x81, 0xc4]);
                    self.int(bytes as i32);
                    self.push()?;
                }
                I::Add
                | I::Sub
                | I::Mul
                | I::Div
                | I::Eq
                | I::Ne
                | I::Lt
                | I::Le
                | I::Gt
                | I::Ge => {
                    self.pop()?;
                    self.put(&[0x48, 0x89, 0xc1]);
                    self.pop()?;
                    match op {
                        I::Add => self.put(&[0x48, 1, 0xc8]),
                        I::Sub => self.put(&[0x48, 0x29, 0xc8]),
                        I::Mul => self.put(&[0x48, 15, 0xaf, 0xc1]),
                        I::Div => {
                            self.put(&[0x48, 0x85, 0xc9]);
                            self.branch(&[15, 132], "error");
                            self.put(&[0x48, 0x83, 0xf9, 0xff, 0x75, 0x0e, 0x48, 0xf7, 0xd8]);
                            self.branch(&[15, 128], "error");
                            self.branch(&[0xe9], &format!("{name}:{}", pc + 1 + ops.len()));
                            self.put(&[0x48, 0x99, 0x48, 0xf7, 0xf9]);
                            self.label(&format!("{name}:{}", pc + 1 + ops.len()));
                        }
                        _ => {
                            if !matches!(ops.get(pc + 1), Some(I::JumpIfFalse(_))) {
                                return Err("standalone comparisons require a condition".into());
                            }
                            let cc = match op {
                                I::Eq => 0x94,
                                I::Ne => 0x95,
                                I::Lt => 0x9c,
                                I::Le => 0x9e,
                                I::Gt => 0x9f,
                                _ => 0x9d,
                            };
                            self.put(&[0x48, 0x39, 0xc8, 15, cc, 0xc0, 0x48, 15, 0xb6, 0xc0]);
                        }
                    }
                    if matches!(op, I::Add | I::Sub | I::Mul) {
                        self.branch(&[15, 128], "error");
                    }
                    self.push()?;
                }
                _ => return Err(format!("unsupported standalone operation {op:?}")),
            }
        }
        if self.depth != 0 {
            return Err("unbalanced Core function".into());
        }
        Ok(())
    }
}

impl Code {
    fn import(&mut self, index: i32) {
        self.put(&[0xff, 0x15]);
        self.int(0x1060 + index * 8 - (0x2000 + self.bytes.len() as i32 + 4));
    }
    fn runtime(&mut self, os: Os) {
        self.put(&[0x48, 0x83, 0xe4, 0xf0, 0x41, 0xbc]);
        self.int(256);
        self.branch(&[0xe8], "fn:main");
        self.put(&[0x31, 0xff]);
        self.branch(&[0xe9], "exit");
        self.label("error");
        self.put(&[0xbf]);
        self.int(1);
        self.label("exit");
        if os == Os::Windows {
            self.put(&[0x89, 0xf9, 0x48, 0x83, 0xe4, 0xf0, 0x48, 0x83, 0xec, 32]);
            self.import(2);
        } else {
            self.put(&[0xb8]);
            self.int(if os == Os::Linux { 60 } else { 0x2000001 });
            self.put(&[15, 5]);
        }
        self.put(&[15, 11]);
        self.label("print");
        // Build the decimal representation backwards. Unsigned division also
        // handles the magnitude of the most negative signed integer.
        self.put(&[
            0x48, 0x83, 0xec, 88, 0x48, 0x8d, 0x74, 0x24, 87, 0xc6, 6, 10, 0x49, 0x89, 0xc0, 0x48,
            0x85, 0xc0, 0x79, 3, 0x48, 0xf7, 0xd8, 0xb9,
        ]);
        self.int(10);
        self.label("digit");
        self.put(&[
            0x31, 0xd2, 0x48, 0xf7, 0xf1, 0x80, 0xc2, 48, 0x48, 0xff, 0xce, 0x88, 0x16, 0x48, 0x85,
            0xc0,
        ]);
        self.branch(&[15, 133], "digit");
        self.put(&[
            0x4d, 0x85, 0xc0, 0x79, 6, 0x48, 0xff, 0xce, 0xc6, 6, 45, 0x48, 0x8d, 0x7c, 0x24, 88,
            0x48, 0x29, 0xf7,
        ]);
        if os == Os::Windows {
            self.put(&[0xb9]);
            self.int(-11);
            self.import(0);
            self.put(&[
                0x48, 0x89, 0xc1, 0x48, 0x89, 0xf2, 0x49, 0x89, 0xf8, 0x4c, 0x8d, 0x4c, 0x24, 48,
                0x48, 0xc7, 0x44, 0x24, 32, 0, 0, 0, 0,
            ]);
            self.import(1);
            self.put(&[0x85, 0xc0]);
            self.branch(&[15, 132], "error");
        } else {
            self.put(&[0x48, 0x89, 0xfa, 0xbf]);
            self.int(1);
            self.put(&[0xb8]);
            self.int(if os == Os::Linux { 1 } else { 0x2000004 });
            self.put(&[15, 5, 0x48, 0x39, 0xd0]);
            self.branch(&[15, 133], "error");
        }
        self.put(&[0x48, 0x83, 0xc4, 88, 0xc3]);
    }
}
pub fn build(code: &[I], target: Option<&str>, output: &str) -> Result<(), String> {
    let os = match target.unwrap_or(std::env::consts::OS) {
        "linux" | "linux-x64" => Os::Linux,
        "macos" | "macos-x64" => Os::Mac,
        "windows" | "windows-x64" => Os::Windows,
        _ => return Err("expected windows-x64, linux-x64 or macos-x64".into()),
    };
    let mut emitter = Code::default();
    emitter.runtime(os);
    for op in code {
        if let I::DefineFunction(name, args, body) = op {
            emitter.function(name, args.len(), body)?;
        }
    }
    let text = emitter.finish()?;
    let bytes = match os {
        Os::Linux => image::elf(&text),
        Os::Windows => image::pe(&text),
        Os::Mac => image::macho(&text),
    };
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o755);
    }
    options
        .open(output)
        .and_then(|mut file| file.write_all(&bytes))
        .map_err(|e| e.to_string())
}
