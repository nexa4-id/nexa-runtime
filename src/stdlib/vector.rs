//! Batch independent products. Accumulate lanes in original order so the
//! reduction has the same rounding behavior as the scalar implementation.
use super::{J, V};
type Multiply = fn([f64; 4], [f64; 4]) -> [f64; 4];

fn scalar(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    std::array::from_fn(|i| a[i] * b[i])
}
fn select() -> Multiply {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx") {
        // SAFETY: the detected feature is available for this process.
        return |a, b| unsafe { avx(a, b) };
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        // SAFETY: NEON was checked before selecting this function.
        return |a, b| unsafe { neon(a, b) };
    }
    scalar
}
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn avx(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    use std::arch::x86_64::*;
    let mut out = [0.; 4];
    // SAFETY: each unaligned vector access covers exactly four f64s.
    unsafe {
        _mm256_storeu_pd(
            out.as_mut_ptr(),
            _mm256_mul_pd(_mm256_loadu_pd(a.as_ptr()), _mm256_loadu_pd(b.as_ptr())),
        )
    }
    out
}
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn neon(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    use std::arch::aarch64::*;
    let mut out = [0.; 4];
    for i in [0, 2] {
        // SAFETY: each vector accesses two consecutive array entries.
        unsafe {
            vst1q_f64(
                out.as_mut_ptr().add(i),
                vmulq_f64(vld1q_f64(a.as_ptr().add(i)), vld1q_f64(b.as_ptr().add(i))),
            )
        }
    }
    out
}
fn num(v: &J) -> Result<f64, String> {
    if let Some(i) = v.as_i64() {
        return V::Int(i).number();
    }
    if v.is_f64() {
        return v.as_f64().ok_or_else(|| "invalid float".into());
    }
    V::decode(v.clone())?.number()
}
fn products(
    a: &[J],
    b: &[J],
    mut emit: impl FnMut(f64) -> Result<(), String>,
) -> Result<(), String> {
    if a.len() != b.len() {
        return Err("vector length mismatch".into());
    }
    let mul = select();
    let mut i = 0;
    while i + 4 <= a.len() {
        let (mut x, mut y) = ([0.; 4], [0.; 4]);
        for k in 0..4 {
            x[k] = num(&a[i + k])?;
            y[k] = num(&b[i + k])?;
        }
        for n in mul(x, y) {
            emit(n)?;
        }
        i += 4;
    }
    for k in i..a.len() {
        emit(num(&a[k])? * num(&b[k])?)?;
    }
    Ok(())
}
pub(super) fn multiply(a: &[J], b: &[J]) -> Result<V, String> {
    let mut result = Vec::with_capacity(a.len());
    products(a, b, |n| {
        result.push(V::finite(n)?.json()?);
        Ok(())
    })?;
    Ok(V::Data(J::Array(result).into()))
}
pub(super) fn dot(a: &[J], b: &[J]) -> Result<f64, String> {
    let mut total = 0.;
    products(a, b, |n| {
        total += n;
        Ok(())
    })?;
    Ok(total)
}
#[test]
fn covers_tails_and_rounding() {
    let data = [1e16, 1., -1e16, 1., -0.01, 2., -3., 1e-9, 0.3];
    let a: Vec<_> = data.iter().copied().map(J::from).collect();
    let b = vec![J::from(1.0); a.len()];
    for n in 0..=a.len() {
        assert_eq!(
            dot(&a[..n], &b[..n]).unwrap().to_bits(),
            data[..n].iter().fold(0.0_f64, |s, x| s + x).to_bits()
        );
    }
}

#[test]
fn large_unaligned_vector() {
    let a: Vec<_> = (0..65539).map(J::from).collect();
    let b = vec![J::from(0.25); a.len()];
    let product = multiply(&a, &b).unwrap().json().unwrap();
    let values = product.as_array().unwrap();
    assert_eq!(values.len(), a.len());
    for (i, v) in values.iter().enumerate() {
        assert_eq!(v.as_f64(), Some(i as f64 * 0.25));
    }
    assert!(multiply(&a, &b[1..]).is_err());
    assert!(multiply(&[J::from(f64::MAX)], &[J::from(2)]).is_err());
}
