use super::{J, V};
const LIMIT: usize = 1_048_576;
fn array(x: &J) -> Result<&[J], String> {
    x.as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| "expected array".into())
}
fn data(x: &V) -> Result<&[J], String> {
    if let V::Data(v) = x {
        return array(v);
    }
    Err("expected array".into())
}
fn number(x: &J) -> Result<f64, String> {
    V::decode(x.clone())?.number()
}
fn finite(x: f64) -> Result<f64, String> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err("non-finite tensor result".into())
    }
}
fn vector(x: &V) -> Result<Vec<f64>, String> {
    let items = data(x)?;
    if items.is_empty() || items.len() > LIMIT {
        return Err("invalid vector length".into());
    }
    items.iter().map(number).collect()
}
fn matrix(x: &V) -> Result<Vec<Vec<f64>>, String> {
    let rows = data(x)?;
    let cols = array(rows.first().ok_or("empty matrix")?)?.len();
    if cols == 0 || rows.len() > LIMIT / cols {
        return Err("invalid matrix shape".into());
    }
    rows.iter()
        .map(|r| {
            let row = array(r)?;
            if row.len() != cols {
                return Err("ragged matrix".into());
            }
            row.iter().map(number).collect()
        })
        .collect()
}
fn value(x: impl serde::Serialize) -> Result<V, String> {
    Ok(V::Data(
        serde_json::to_value(x).map_err(|e| e.to_string())?.into(),
    ))
}
fn check_work(m: usize, k: usize, n: usize) -> Result<(), String> {
    if m > LIMIT / n || m * n > 64 * LIMIT / k {
        return Err("tensor operation too large".into());
    }
    Ok(())
}
// Process independent columns together. Keep the reduction order of each dot product.
#[inline(always)]
fn accumulate(dst: &mut [f64], x: f64, weights: &[f64]) {
    let (d, tail) = dst.as_chunks_mut::<8>();
    let (w, rest) = weights.as_chunks::<8>();
    for (block, row) in d.iter_mut().zip(w) {
        for i in 0..8 {
            block[i] += x * row[i];
        }
    }
    for (v, w) in tail.iter_mut().zip(rest) {
        *v += x * w;
    }
}
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn accumulate_avx(dst: &mut [f64], x: f64, weights: &[f64]) {
    use std::arch::x86_64::*;
    let (blocks, tail) = dst.as_chunks_mut::<4>();
    let (rows, rest) = weights.as_chunks::<4>();
    let factor = _mm256_set1_pd(x);
    for (block, row) in blocks.iter_mut().zip(rows) {
        // Both arrays have exactly four lanes. Preserve separate product and sum rounding.
        unsafe {
            let prod = _mm256_mul_pd(factor, _mm256_loadu_pd(row.as_ptr()));
            _mm256_storeu_pd(
                block.as_mut_ptr(),
                _mm256_add_pd(_mm256_loadu_pd(block.as_ptr()), prod),
            );
        }
    }
    accumulate(tail, x, rest)
}
fn kernel() -> fn(&mut [f64], f64, &[f64]) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx") {
        // SAFETY: selection occurs only on hosts with AVX support.
        return |dst, x, w| unsafe { accumulate_avx(dst, x, w) };
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        // SAFETY: NEON was detected on this CPU.
        return |dst, x, w| unsafe { accumulate_neon(dst, x, w) };
    }
    accumulate
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn accumulate_neon(dst: &mut [f64], x: f64, weights: &[f64]) {
    use std::arch::aarch64::*;
    let (blocks, tail) = dst.as_chunks_mut::<2>();
    let (rows, rest) = weights.as_chunks::<2>();
    for (block, row) in blocks.iter_mut().zip(rows) {
        // Pairwise lanes never read beyond either slice.
        unsafe {
            let prod = vmulq_n_f64(vld1q_f64(row.as_ptr()), x);
            vst1q_f64(
                block.as_mut_ptr(),
                vaddq_f64(vld1q_f64(block.as_ptr()), prod),
            );
        }
    }
    accumulate(tail, x, rest)
}
// Compute mean cross-entropy and its gradient with respect to the logits.
// Reuse the decoded logits for the gradient; no one-hot matrix is needed.
fn cross_entropy(mut logits: Vec<Vec<f64>>, labels: &[J]) -> Result<V, String> {
    if labels.len() != logits.len() {
        return Err("expected one class index per row".into());
    }
    let scale = 1.0 / logits.len() as f64;
    let mut loss = 0.0;
    for (row, label) in logits.iter_mut().zip(labels) {
        let class = label
            .as_u64()
            .and_then(|x| usize::try_from(x).ok())
            .filter(|&x| x < row.len())
            .ok_or("invalid class index")?;
        let max = row.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let gap = finite(max - row[class])?;
        for x in row.iter_mut() {
            *x = (*x - max).exp();
        }
        let sum = row.iter().sum::<f64>();
        loss = finite(loss + (gap + sum.ln()) * scale)?;
        for (i, x) in row.iter_mut().enumerate() {
            let target = if i == class { 1.0 } else { 0.0 };
            *x = (*x / sum - target) * scale;
        }
    }
    Ok(V::Data(
        serde_json::json!({"loss":loss, "gradient":logits}).into(),
    ))
}

pub(super) fn call(name: &str, args: &[V]) -> Result<V, String> {
    match (name, args) {
        ("std.ai.cross_entropy", [x, labels]) => cross_entropy(matrix(x)?, data(labels)?),
        ("std.ai.grad", [inputs, graph]) => gradient(vector(inputs)?, data(graph)?),
        ("std.tensor.shape", [x]) => {
            let a = matrix(x)?;
            value([a.len(), a[0].len()])
        }
        ("std.tensor.transpose", [x]) => {
            let a = matrix(x)?;
            value(
                (0..a[0].len())
                    .map(|i| a.iter().map(|row| row[i]).collect::<Vec<_>>())
                    .collect::<Vec<_>>(),
            )
        }
        ("std.tensor.matmul", [x, y])
        | ("std.ai.dense", [x, y, _])
        | ("std.tensor.dense_relu", [x, y, _]) => {
            let (a, b) = (matrix(x)?, matrix(y)?);
            let n = b[0].len();
            if a[0].len() != b.len() {
                return Err("incompatible tensor shapes".into());
            }
            check_work(a.len(), b.len(), n)?;
            let bias = if args.len() == 3 {
                vector(&args[2])?
            } else {
                vec![0.; n]
            };
            if bias.len() != n {
                return Err("bias length mismatch".into());
            }
            let mut out = Vec::with_capacity(a.len());
            let update = kernel();
            for row in a {
                let mut dst = vec![0.; n];
                for (x, weights) in row.iter().zip(&b) {
                    update(&mut dst, *x, weights);
                }
                for (v, b) in dst.iter_mut().zip(&bias) {
                    *v = finite(*v + b)?;
                    if name == "std.tensor.dense_relu" {
                        *v = v.max(0.);
                    }
                }
                out.push(dst);
            }
            value(out)
        }
        ("std.ai.softmax", [x]) => {
            let mut v = vector(x)?;
            let max = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            for item in &mut v {
                *item = (*item - max).exp();
            }
            let sum: f64 = v.iter().sum();
            for item in &mut v {
                *item /= sum;
            }
            value(v)
        }
        ("std.ai.mse_gradient", [x, w, y]) => {
            let (x, w, y) = (matrix(x)?, vector(w)?, vector(y)?);
            if x.len() != y.len() || x[0].len() != w.len() {
                return Err("training shape mismatch".into());
            }
            let mut grad = vec![0.; w.len()];
            let update = kernel();
            let scale = 2. / x.len() as f64;
            for (row, target) in x.iter().zip(y) {
                let err = finite(row.iter().zip(&w).map(|(a, b)| a * b).sum::<f64>() - target)?;
                update(&mut grad, scale * err, row);
            }
            // Once a lane becomes nonfinite, further additions cannot restore it.
            for &g in &grad {
                finite(g)?;
            }
            value(grad)
        }
        ("std.data.column", [x, V::Text(key)]) => {
            let rows = data(x)?;
            let values = rows
                .iter()
                .map(|r| r.get(key.as_ref()).ok_or("missing dataset field"))
                .collect::<Result<Vec<_>, _>>()?;
            value(values)
        }
        _ => Err(format!("invalid arguments to {name}")),
    }
}

// Tape indices refer to inputs followed by earlier operations. Store the
// local derivatives during the forward pass, then accumulate shared paths.
fn gradient(mut values: Vec<f64>, ops: &[J]) -> Result<V, String> {
    let inputs = values.len();
    if ops.is_empty() || ops.len() > 65536 {
        return Err("expected 1 to 65536 gradient operations".into());
    }
    let mut tape = Vec::with_capacity(ops.len());
    for op in ops {
        let node = array(op)?;
        let index = |i: usize| {
            node.get(i)
                .and_then(J::as_u64)
                .and_then(|n| usize::try_from(n).ok())
                .filter(|n| *n < values.len())
                .ok_or("invalid gradient index")
        };
        let a = index(1)?;
        let x = values[a];
        let (v, da, second) = match (node[0].as_str(), node.len()) {
            (Some("add"), 3) => {
                let b = index(2)?;
                (x + values[b], 1., Some((b, 1.)))
            }
            (Some("sub"), 3) => {
                let b = index(2)?;
                (x - values[b], 1., Some((b, -1.)))
            }
            (Some("mul"), 3) => {
                let b = index(2)?;
                (x * values[b], values[b], Some((b, x)))
            }
            (Some("relu"), 2) => (x.max(0.), if x > 0. { 1. } else { 0. }, None),
            (Some("sigmoid"), 2) => {
                let y = 1. / (1. + (-x).exp());
                (y, y * (1. - y), None)
            }
            _ => return Err("unsupported gradient operation".into()),
        };
        values.push(finite(v)?);
        tape.push((a, da, second));
    }
    let mut grad = vec![0.; values.len()];
    grad[values.len() - 1] = 1.;
    for (i, (a, da, second)) in tape.into_iter().enumerate().rev() {
        let g = grad[inputs + i];
        grad[a] = finite(grad[a] + da * g)?;
        if let Some((b, db)) = second {
            grad[b] = finite(grad[b] + db * g)?;
        }
    }
    grad.truncate(inputs);
    value(grad)
}

#[test]
fn blocked_columns_match_scalar_reduction() {
    let update = kernel();
    for n in 1..=35 {
        let mut result = vec![0.; n];
        let mut expected = vec![0.; n];
        for x in [1e16, 1., -1e16, 2., -3.75] {
            let weights: Vec<f64> = (0..n).map(|i| (i as f64 - 4.) / 11.).collect();
            update(&mut result, x, &weights);
            for (v, w) in expected.iter_mut().zip(weights) {
                *v += x * w;
            }
        }
        assert_eq!(result, expected);
    }
}
