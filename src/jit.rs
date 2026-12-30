//! Same VM as 'run', with an opt-in native compiler and a per-VM cache.
use nexa_runtime::{compiler::Instruction, Vm};
use std::time::Instant;
pub fn execute(
    code: &[Instruction],
    input: &str,
    workers: usize,
    bench: bool,
    stats: bool,
    cache: Option<std::path::PathBuf>,
) -> Result<Vec<String>, String> {
    let mut vm = match cache {
        Some(dir) => Vm::with_jit_cache(workers, dir),
        None => Vm::with_jit(workers),
    }
    .map_err(|e| e.to_string())?;
    let start = Instant::now();
    let expected = vm.run_input(code, input)?.to_vec();
    let first = start.elapsed();
    if bench {
        if vm.jit_stats().completed == 0 {
            return Err(
                "benchmark requires a completed native loop or function on a supported host".into(),
            );
        }
        let mut samples = Vec::with_capacity(9);
        for round in 1..12 {
            let before = vm.jit_stats().completed;
            let timer = Instant::now();
            let result = vm.run_input(code, input)?;
            let elapsed = timer.elapsed();
            if result != expected {
                return Err("output changed during benchmark".into());
            }
            if vm.jit_stats().completed == before {
                return Err("no native execution in benchmark sample".into());
            }
            if round >= 3 {
                samples.push(elapsed.as_secs_f64() * 1000.0);
            }
        }
        samples.sort_by(f64::total_cmp);
        eprintln!(
            "NexaJIT first run {:.4} ms, warm median {:.4} ms (9 samples)",
            first.as_secs_f64() * 1000.0,
            samples[4]
        );
    }
    let s = vm.jit_stats();
    if stats || bench {
        eprintln!(
            "NexaJIT compiled={} hits={} completed={} bailouts={} fallback={}",
            s.compiled, s.hits, s.completed, s.bailouts, s.fallback
        );
        eprintln!(
            "functions={} floats={} simd_pairs={} disk_hits={} disk_writes={} disk_rejects={}",
            s.functions, s.floats, s.simd_pairs, s.disk_hits, s.disk_writes, s.disk_rejects
        );
    }
    if s.completed == 0 {
        eprintln!("NexaJIT: no native code completed; result produced by the VM");
    }
    Ok(expected)
}
