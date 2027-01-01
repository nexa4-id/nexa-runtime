//! Fixed-layout x86-64 images. Code is position independent and follows the headers.
fn put(b: &mut [u8], at: usize, bytes: &[u8]) {
    b[at..at + bytes.len()].copy_from_slice(bytes);
}
fn w(b: &mut [u8], at: usize, value: u16) {
    put(b, at, &value.to_le_bytes());
}
fn d(b: &mut [u8], at: usize, value: u32) {
    put(b, at, &value.to_le_bytes());
}
fn q(b: &mut [u8], at: usize, value: u64) {
    put(b, at, &value.to_le_bytes());
}

pub(super) fn elf(text: &[u8]) -> Vec<u8> {
    let size = 4096 + text.len();
    let mut b = vec![0; size];
    put(&mut b, 0, b"\x7fELF\x02\x01\x01");
    w(&mut b, 16, 2);
    w(&mut b, 18, 62);
    d(&mut b, 20, 1);
    q(&mut b, 24, 0x401000);
    q(&mut b, 32, 64);
    w(&mut b, 52, 64);
    w(&mut b, 54, 56);
    w(&mut b, 56, 2);
    d(&mut b, 64, 1);
    d(&mut b, 68, 5);
    q(&mut b, 80, 0x400000);
    q(&mut b, 88, 0x400000);
    q(&mut b, 96, size as u64);
    q(&mut b, 104, size as u64);
    q(&mut b, 112, 4096);
    d(&mut b, 120, 0x6474e551);
    d(&mut b, 124, 6); // non-executable stack
    put(&mut b, 4096, text);
    b
}

pub(super) fn pe(text: &[u8]) -> Vec<u8> {
    let size = text.len().next_multiple_of(512);
    let mut b = vec![0; 1024 + size];
    put(&mut b, 0, b"MZ");
    d(&mut b, 60, 128);
    put(&mut b, 128, b"PE\0\0");
    w(&mut b, 132, 0x8664);
    w(&mut b, 134, 2);
    w(&mut b, 148, 240);
    w(&mut b, 150, 0x23);
    let opt = &mut b[152..392];
    w(opt, 0, 0x20b);
    d(opt, 4, size as u32);
    d(opt, 8, 512);
    d(opt, 16, 0x2000);
    d(opt, 20, 0x2000);
    q(opt, 24, 0x140000000);
    d(opt, 32, 4096);
    d(opt, 36, 512);
    w(opt, 40, 6);
    w(opt, 48, 6);
    d(opt, 56, 0x2000 + size.next_multiple_of(4096) as u32);
    d(opt, 60, 512);
    w(opt, 68, 3);
    w(opt, 70, 0x100);
    q(opt, 72, 1048576);
    q(opt, 80, 4096);
    q(opt, 88, 1048576);
    q(opt, 96, 4096);
    d(opt, 108, 16);
    d(opt, 120, 0x1000);
    d(opt, 124, 40);
    d(opt, 208, 0x1060);
    d(opt, 212, 32);
    for (at, name, rva, raw, len, flags) in [
        (392, ".idata", 4096, 512, 512, 0xc0000040),
        (432, ".text", 8192, 1024, size, 0x60000020),
    ] {
        put(&mut b, at, name.as_bytes());
        d(&mut b, at + 8, len as u32);
        d(&mut b, at + 12, rva);
        d(&mut b, at + 16, len as u32);
        d(&mut b, at + 20, raw);
        d(&mut b, at + 36, flags);
    }
    let id = &mut b[512..1024];
    d(id, 0, 0x1040);
    d(id, 12, 0x1030);
    d(id, 16, 0x1060);
    put(id, 48, b"KERNEL32.dll\0");
    for (i, name) in ["GetStdHandle", "WriteFile", "ExitProcess"]
        .iter()
        .enumerate()
    {
        let off = 0x90 + 32 * i;
        q(id, 64 + i * 8, 4096 + off as u64);
        q(id, 96 + i * 8, 4096 + off as u64);
        put(id, off + 2, name.as_bytes());
    }
    put(&mut b, 1024, text);
    b
}

pub(super) fn macho(text: &[u8]) -> Vec<u8> {
    let size = (4096 + text.len()).next_multiple_of(4096);
    let mut b = vec![0; size];
    let base = 0x100000000;
    d(&mut b, 0, 0xfeedfacf);
    d(&mut b, 4, 0x01000007);
    d(&mut b, 8, 3);
    d(&mut b, 12, 2);
    d(&mut b, 16, 3);
    d(&mut b, 20, 72 + 152 + 184);
    d(&mut b, 24, 1);
    // LC_SEGMENT_64 __PAGEZERO, __TEXT and a single instruction section.
    d(&mut b, 32, 25);
    d(&mut b, 36, 72);
    put(&mut b, 40, b"__PAGEZERO");
    q(&mut b, 64, base);
    let t = &mut b[104..256];
    d(t, 0, 25);
    d(t, 4, 152);
    put(t, 8, b"__TEXT");
    q(t, 24, base);
    q(t, 32, size as u64);
    q(t, 48, size as u64);
    d(t, 56, 5);
    d(t, 60, 5);
    d(t, 64, 1);
    put(t, 72, b"__text");
    put(t, 88, b"__TEXT");
    q(t, 104, base + 4096);
    q(t, 112, text.len() as u64);
    d(t, 120, 4096);
    d(t, 124, 4);
    d(t, 136, 0x80000400);
    // LC_UNIXTHREAD with x86_THREAD_STATE64 and an explicit RIP.
    d(&mut b, 256, 5);
    d(&mut b, 260, 184);
    d(&mut b, 264, 4);
    d(&mut b, 268, 42);
    q(&mut b, 272 + 16 * 8, base + 4096);
    put(&mut b, 4096, text);
    b
}
