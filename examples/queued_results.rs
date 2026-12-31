//! Hold completed results until the end of the batch for peak-memory comparisons.
use nexa_runtime::WorkerPool;
fn main() {
    let pool = WorkerPool::new(4).unwrap();
    let tasks: Vec<_> = (0..50000u64)
        .map(|n| pool.submit(move || Ok(n)).unwrap())
        .collect();
    let total: u64 = tasks.into_iter().map(|t| t.wait().unwrap()).sum();
    assert_eq!(total, 1249975000);
    println!("{total}");
}
