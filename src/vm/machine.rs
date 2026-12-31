//! One x64 COFF section with a position-independent leaf and no relocations.
use super::{trace, Instruction};

/// Compile the integer function named kernel. Windows x64 ABI, the caller owns
/// an initialized 32-word scratch frame. Only consume frame[0] on success.
pub fn coff(code: &[Instruction]) -> Result<Vec<u8>, String> {
    let image = trace::object_image(code).ok_or(
        "expected a straight-line integer function named kernel with supported arithmetic",
    )?;
    let size = u32::try_from(image.len()).map_err(|_| "oversized kernel")?;
    let mut out = vec![0u8; 60];
    out[..4].copy_from_slice(&[0x64, 0x86, 1, 0]); // AMD64, one section
    out[8..12].copy_from_slice(&(60 + size).to_le_bytes());
    out[12] = 1; // one symbol
    out[20..25].copy_from_slice(b".text");
    out[36..40].copy_from_slice(&size.to_le_bytes());
    out[40] = 60;
    out[56..60].copy_from_slice(&0x60500020u32.to_le_bytes()); // RX, 16-byte alignment
    out.extend(image);
    out.extend(b"nexa_fn\0");
    out.extend([0, 0, 0, 0, 1, 0, 0x20, 0, 2, 0]); // section 1, external function
    out.extend(4u32.to_le_bytes()); // empty string table
    Ok(out)
}
