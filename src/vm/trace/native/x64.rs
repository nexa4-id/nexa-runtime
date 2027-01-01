//! Windows x64 calling convention (also requested explicitly on Linux).
use super::super::{Math, Operand, Step, Test, SLOTS};
pub(super) struct Emitter {
    bytes: Vec<u8>,
    // Each fixup points to the displacement field of an internal branch.
    jumps: Vec<(usize, usize)>,
    registers: [Option<u8>; SLOTS],
    dirty: [bool; SLOTS],
}
fn allocate(steps: &[Step]) -> Option<[Option<u8>; SLOTS]> {
    let mut uses = [0usize; SLOTS];
    for &step in steps {
        let (dst, src, rhs) = match step {
            Step::Branch(s, b, ..) => (None, s, b),
            Step::Add(d, s, b) | Step::Sub(d, s, b) | Step::Mul(d, s, b) => (Some(d), s, b),
            Step::MulAdd(d, s, ..) => (Some(d), s, Operand::Imm(0)),
            Step::Jump(_) => continue,
            Step::Pair(d, s, b, _) => {
                if d >= SLOTS - 1 || s >= SLOTS - 1 || b >= SLOTS - 1 {
                    return None;
                }
                continue;
            }
            Step::Float(d, s, b, _) => {
                if d >= SLOTS || s >= SLOTS || b >= SLOTS {
                    return None;
                }
                continue;
            }
            Step::Div(..) | Step::AddDiv(..) => return None,
        };
        *uses.get_mut(src)? += 1;
        if let Some(d) = dst {
            *uses.get_mut(d)? += 1;
        }
        if let Operand::Local(b) = rhs {
            *uses.get_mut(b)? += 1;
        }
    }
    let mut registers = [None; SLOTS];
    for reg in 0..4 {
        let (i, n) = uses.iter_mut().enumerate().max_by_key(|(_, n)| **n)?;
        if *n == 0 {
            break;
        }
        registers[i] = Some(reg);
        *n = 0;
    }
    Some(registers)
}
impl Emitter {
    fn transfer(&mut self, write: bool) {
        for (slot, r) in self.registers.iter().enumerate() {
            if write && !self.dirty[slot] {
                continue;
            }
            if let Some(reg) = r {
                // mov r8..r11, [rcx + displacement] or its inverse.
                self.bytes
                    .extend([0x4c, if write { 0x89 } else { 0x8b }, 0x81 | (reg << 3)]);
                self.bytes.extend(((slot * 8) as i32).to_le_bytes());
            }
        }
    }
    fn load(&mut self, slot: usize) {
        match self.registers[slot] {
            Some(r) => self.bytes.extend([0x4c, 0x89, 0xc0 | (r << 3)]),
            None => {
                self.bytes.extend([0x48, 0x8b, 0x81]);
                self.bytes.extend(((slot * 8) as i32).to_le_bytes());
            }
        }
    }
    fn store(&mut self, slot: usize) {
        self.dirty[slot] = true;
        match self.registers[slot] {
            Some(r) => self.bytes.extend([0x49, 0x89, 0xc0 | r]),
            None => {
                self.bytes.extend([0x48, 0x89, 0x81]);
                self.bytes.extend(((slot * 8) as i32).to_le_bytes());
            }
        }
    }
    fn rhs(&mut self, operand: Operand) {
        match operand {
            Operand::Imm(n) => {
                self.bytes.extend([0x48, 0xba]);
                self.bytes.extend(n.to_le_bytes());
            }
            Operand::Local(s) => match self.registers[s] {
                Some(r) => self.bytes.extend([0x4c, 0x89, 0xc2 | (r << 3)]),
                None => {
                    self.bytes.extend([0x48, 0x8b, 0x91]);
                    self.bytes.extend(((s * 8) as i32).to_le_bytes());
                }
            },
        }
    }
    fn jump(&mut self, condition: Option<u8>, target: usize) {
        match condition {
            Some(cc) => self.bytes.extend([0x0f, cc]),
            None => self.bytes.push(0xe9),
        }
        self.jumps.push((self.bytes.len(), target));
        self.bytes.extend([0; 4]);
    }
    pub(super) fn build(steps: &[Step]) -> Option<Vec<u8>> {
        Self::encode(steps, &[], None)
    }
    pub(super) fn encode(
        steps: &[Step],
        constants: &[(usize, i64)],
        result: Option<usize>,
    ) -> Option<Vec<u8>> {
        use Step::*;
        if steps.is_empty() || steps.len() > super::super::MAX_LEN {
            return None;
        }
        let mut e = Self {
            bytes: vec![0xf3, 0x0f, 0x1e, 0xfa],
            jumps: vec![],
            registers: allocate(steps)?,
            dirty: [false; SLOTS],
        };
        for &(slot, value) in constants {
            if slot >= SLOTS {
                return None;
            }
            e.bytes.extend([0x48, 0xb8]); // mov rax, imm64
            e.bytes.extend(value.to_le_bytes());
            e.bytes.extend([0x48, 0x89, 0x81]); // mov [rcx+offset], rax
            e.bytes.extend(((slot * 8) as i32).to_le_bytes());
        }
        e.transfer(false);
        let fail = steps.len() + 1;
        let mut labels = Vec::new();
        let mut targets = vec![false; steps.len() + 1];
        for &step in steps {
            if let Jump(to) | Branch(_, _, _, to) = step {
                *targets.get_mut(to)? = true;
            }
        }
        let mut skip = false;
        let mut xmm0 = None;
        let mut upper = None;
        for (i, &step) in steps.iter().enumerate() {
            labels.push(e.bytes.len());
            if skip {
                skip = false;
                continue;
            }
            // Reuse XMM0 only across straight-line, single-predecessor updates.
            if targets[i] || !matches!(step, Float(..)) {
                xmm0 = None;
                upper = None;
            }
            match step {
                Pair(d, s, b, op) => {
                    xmm0 = Some(d);
                    upper = Some(d + 1);
                    // The frame guarantees 8-byte alignment only. Use MOVUPD for both operands.
                    e.bytes.extend([0x66, 0x0f, 0x10, 0x81]);
                    e.bytes.extend(((s * 8) as i32).to_le_bytes());
                    e.bytes.extend([0x66, 0x0f, 0x10, 0x89]);
                    e.bytes.extend(((b * 8) as i32).to_le_bytes());
                    let opcode = match op {
                        Math::Add => 0x58,
                        Math::Sub => 0x5c,
                        Math::Mul => 0x59,
                        Math::Div => 0x5e,
                    };
                    e.bytes.extend([0x66, 0x0f, opcode, 0xc1]);
                    e.bytes.extend([0x66, 0x0f, 0x11, 0x81]);
                    e.bytes.extend(((d * 8) as i32).to_le_bytes());
                }
                Float(d, s, b, op) => {
                    if xmm0 != Some(s) {
                        e.bytes.extend([0xf2, 0x0f, 0x10, 0x81]);
                        e.bytes.extend(((s * 8) as i32).to_le_bytes());
                    }
                    let op = match op {
                        Math::Add => 0x58,
                        Math::Sub => 0x5c,
                        Math::Mul => 0x59,
                        Math::Div => 0x5e,
                    };
                    if xmm0 == Some(s) && upper == Some(b) {
                        // MOVHLPS extracts the second lane without reading back the pair.
                        e.bytes.extend([0x0f, 0x12, 0xc8, 0xf2, 0x0f, op, 0xc1]);
                    } else {
                        e.bytes.extend([0xf2, 0x0f, op, 0x81]);
                        e.bytes.extend(((b * 8) as i32).to_le_bytes());
                    }
                    upper = None;
                    e.bytes.extend([0xf2, 0x0f, 0x11, 0x81]);
                    e.bytes.extend(((d * 8) as i32).to_le_bytes());
                    xmm0 = Some(d);
                }
                Add(d, s, b) | Sub(d, s, b) | Mul(d, s, b) => {
                    e.load(s);
                    e.rhs(b);
                    match step {
                        Add(..) => e.bytes.extend([0x48, 0x01, 0xd0]),
                        Sub(..) => e.bytes.extend([0x48, 0x29, 0xd0]),
                        _ => e.bytes.extend([0x48, 0x0f, 0xaf, 0xc2]),
                    }
                    e.jump(Some(0x80), fail); // signed overflow
                    e.store(d);
                }
                MulAdd(d, s, a, b) => {
                    e.load(s);
                    e.rhs(Operand::Imm(a));
                    e.bytes.extend([0x48, 0x0f, 0xaf, 0xc2]);
                    e.jump(Some(0x80), fail);
                    e.rhs(Operand::Imm(b));
                    e.bytes.extend([0x48, 0x01, 0xd0]);
                    e.jump(Some(0x80), fail);
                    e.store(d);
                }
                Branch(s, b, test, to) => {
                    if to > steps.len() {
                        return None;
                    }
                    // Branch on the negation of the source comparison.
                    let cc = match test {
                        Test::Lt => 0x8d,
                        Test::Le => 0x8f,
                        Test::Gt => 0x8e,
                        Test::Ge => 0x8c,
                        Test::Eq => 0x85,
                        Test::Ne => 0x84,
                    };
                    // Replace a conditional self-update with a conditional move.
                    // The update must have no other predecessor, and both paths
                    // must rejoin before the end of the loop. Even speculative
                    // overflow exits without committing the scratch frame.
                    if to == i + 2 && to < steps.len() && !targets[i + 1] {
                        if let Some(reg) = e.registers[s] {
                            let update = match steps[i + 1] {
                                Add(d, a, x) if d == s && a == s => Some((0x01, x)),
                                Sub(d, a, x) if d == s && a == s => Some((0x29, x)),
                                _ => None,
                            };
                            if let Some((opcode, operand)) = update {
                                e.load(s);
                                e.rhs(operand);
                                e.bytes.extend([0x48, opcode, 0xd0]);
                                e.jump(Some(0x80), fail);
                                e.rhs(b);
                                e.bytes.extend([0x49, 0x39, 0xd0 | reg]); // cmp slot, rdx
                                let condition = (cc ^ 1) & 0xf;
                                e.bytes
                                    .extend([0x4c, 0x0f, 0x40 | condition, 0xc0 | (reg << 3)]);
                                e.dirty[s] = true;
                                skip = true;
                                continue;
                            }
                        }
                    }
                    e.load(s);
                    e.rhs(b);
                    e.bytes.extend([0x48, 0x39, 0xd0]);
                    e.jump(Some(cc), to);
                }
                Jump(to) if to <= steps.len() => e.jump(None, to),
                _ => return None,
            }
        }
        e.jump(None, 0);
        labels.push(e.bytes.len());
        e.transfer(true);
        if let Some(slot) = result {
            if slot >= SLOTS {
                return None;
            }
            e.load(slot);
            e.bytes.extend([0x48, 0x89, 0x01]); // frame[0] = result
        }
        e.bytes.extend([0xb8, 1, 0, 0, 0, 0xc3]); // return success
        labels.push(e.bytes.len());
        e.bytes.extend([0x31, 0xc0, 0xc3]); // discard scratch frame
        for (pos, target) in e.jumps {
            let delta = i32::try_from(*labels.get(target)? as i64 - (pos + 4) as i64).ok()?;
            e.bytes[pos..pos + 4].copy_from_slice(&delta.to_le_bytes());
        }
        Some(e.bytes)
    }
}
