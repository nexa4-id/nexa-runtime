//! AAPCS64 little-endian leaf. X0 is the frame pointer; X1-X3 and D0-D1
//! are caller-saved scratch. Fixups count instructions, not bytes.
use super::super::{Math, Operand, Step, Test, MAX_LEN, SLOTS};
#[derive(Default)]
pub(super) struct Emitter {
    words: Vec<u32>,
    branches: Vec<(usize, usize, Option<u32>)>,
}
impl Emitter {
    fn mem(&mut self, base: u32, slot: usize) -> Option<()> {
        if slot >= SLOTS {
            return None;
        }
        self.words.push(base | ((slot as u32) << 10));
        Some(())
    }
    fn rhs(&mut self, b: Operand) -> Option<()> {
        match b {
            Operand::Local(s) => self.mem(0xf9400002, s)?,
            Operand::Imm(n) => {
                for i in 0..4 {
                    let imm = ((n as u64 >> (i * 16)) & 65535) as u32;
                    if i == 0 || imm != 0 {
                        self.words.push(
                            (if i == 0 { 0xd2800002 } else { 0xf2800002 }) | (i << 21) | (imm << 5),
                        );
                    }
                }
            }
        }
        Some(())
    }
    fn branch(&mut self, to: usize, condition: Option<u32>) {
        self.branches.push((self.words.len(), to, condition));
        self.words.push(0)
    }
    fn multiply(&mut self, fail: usize) {
        self.words.extend([0x9b427c23, 0x9b027c21, 0xeb81fc7f]); // signed high half == sign extension
        self.branch(fail, Some(1));
    }
    pub(super) fn build(steps: &[Step]) -> Option<Vec<u8>> {
        use Step::*;
        if steps.is_empty() || steps.len() > MAX_LEN {
            return None;
        }
        let mut e = Self::default();
        e.words.push(0xd503245f); // BTI c
        let mut labels = vec![];
        let fail = steps.len() + 1;
        for &step in steps {
            labels.push(e.words.len());
            match step {
                Add(d, s, rhs) | Sub(d, s, rhs) | Mul(d, s, rhs) => {
                    e.mem(0xf9400001, s)?;
                    e.rhs(rhs)?;
                    if matches!(step, Mul(..)) {
                        e.multiply(fail)
                    } else {
                        e.words.push(if matches!(step, Add(..)) {
                            0xab020021
                        } else {
                            0xeb020021
                        });
                        e.branch(fail, Some(6));
                    }
                    e.mem(0xf9000001, d)?;
                }
                MulAdd(d, s, a, b) => {
                    e.mem(0xf9400001, s)?;
                    e.rhs(Operand::Imm(a))?;
                    e.multiply(fail);
                    e.rhs(Operand::Imm(b))?;
                    e.words.push(0xab020021);
                    e.branch(fail, Some(6));
                    e.mem(0xf9000001, d)?;
                }
                Pair(d, a, b, op) => {
                    if [d, a, b].into_iter().any(|s| s >= SLOTS - 1) {
                        return None;
                    }
                    // LDUR/STUR Q use signed byte offsets. Last pair starts at byte 240.
                    e.words.extend([
                        0x3cc00000 | ((a as u32 * 8) << 12),
                        0x3cc00001 | ((b as u32 * 8) << 12),
                    ]);
                    e.words.push(match op {
                        Math::Add => 0x4e61d400,
                        Math::Sub => 0x4ee1d400,
                        Math::Mul => 0x6e61dc00,
                        Math::Div => 0x6e61fc00,
                    });
                    e.words.push(0x3c800000 | ((d as u32 * 8) << 12));
                }
                Float(d, a, b, op) => {
                    e.mem(0xfd400000, a)?;
                    e.mem(0xfd400001, b)?;
                    e.words.push(match op {
                        Math::Add => 0x1e612800,
                        Math::Sub => 0x1e613800,
                        Math::Mul => 0x1e610800,
                        Math::Div => 0x1e611800,
                    });
                    e.mem(0xfd000000, d)?;
                }
                Branch(s, b, test, to) if to <= steps.len() => {
                    e.mem(0xf9400001, s)?;
                    e.rhs(b)?;
                    e.words.push(0xeb02003f);
                    let cc = match test {
                        Test::Eq => 1,
                        Test::Ne => 0,
                        Test::Lt => 10,
                        Test::Le => 12,
                        Test::Gt => 13,
                        Test::Ge => 11,
                    };
                    e.branch(to, Some(cc))
                }
                Jump(to) if to <= steps.len() => e.branch(to, None),
                _ => return None,
            }
        }
        e.branch(0, None);
        labels.push(e.words.len());
        e.words.extend([0x52800020, 0xd65f03c0]);
        labels.push(e.words.len());
        e.words.extend([0x52800000, 0xd65f03c0]);
        for (at, to, cc) in e.branches {
            let delta = *labels.get(to)? as i32 - at as i32;
            if !(-262144..262144).contains(&delta) {
                return None;
            }
            e.words[at] = match cc {
                Some(cond) => 0x54000000 | ((delta as u32 & 0x7ffff) << 5) | cond,
                None => 0x14000000 | (delta as u32 & 0x3ffffff),
            }
        }
        Some(e.words.into_iter().flat_map(u32::to_le_bytes).collect())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offsets_and_rejections() {
        let code = Emitter::build(&[
            Step::Branch(0, Operand::Imm(5), Test::Lt, 2),
            Step::Add(0, 0, Operand::Imm(1)),
        ])
        .unwrap();
        let words: Vec<_> = code
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes(*b))
            .collect();
        assert_eq!(words[4], 0x54000000 | (7 << 5) | 10);
        assert_eq!(words[10], 0x14000000 | ((-9i32) as u32 & 0x3ffffff));
        assert!(Emitter::build(&[Step::Jump(9)]).is_none());
        assert!(Emitter::build(&[Step::Float(32, 0, 1, Math::Add)]).is_none());
    }
}
