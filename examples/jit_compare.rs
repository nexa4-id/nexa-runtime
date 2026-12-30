//! Compare engines on identical compiled bytecode, checking each timed run.
use nexa_runtime::{compiler, Vm};
use std::time::Instant;
fn source(parallel: bool) -> String {
    let mut s="fn mix(x){let i=0;while(i<50000){x=x*3+1;if(x>=1000003){x=x-1000003;}if(x>=1000003){x=x-1000003;}i=i+1;}return x;}fn main(){".to_owned();
    if parallel {
        for n in 1..=16 {
            s += &format!("let t{n}=worker.submit{{mix({n})}};");
        }
        for n in 1..=16 {
            s += &format!("print(worker.wait(t{n}));");
        }
    } else {
        for n in 1..=16 {
            s += &format!("print(mix({n}));");
        }
    }
    s += "}";
    s
}
fn main() {
    let expected: Vec<_> = (1..=16)
        .map(|n| (0..50000).fold(n, |x, _| (x * 3 + 1) % 1000003).to_string())
        .collect();
    println!("mode,workers,trial,vm_ms,jit_ms");
    for workers in [0, 1, 2, 4, 8, 16] {
        let code = compiler::compile(&source(workers != 0)).unwrap();
        let mut engines = [
            Vm::new(workers.max(1)).unwrap(),
            Vm::with_jit(workers.max(1)).unwrap(),
        ];
        let mut samples = [vec![], vec![]];
        for round in 0..12 {
            let mut times = [0.0; 2];
            for i in [round % 2, 1 - round % 2] {
                let before = engines[i].jit_stats();
                let start = Instant::now();
                let result = engines[i].run(&code).unwrap();
                times[i] = start.elapsed().as_secs_f64() * 1000.;
                assert_eq!(result, expected);
                if i == 1 {
                    assert_eq!(
                        engines[i].jit_stats().completed - before.completed,
                        16,
                        "requires a supported host with JIT permission"
                    );
                }
            }
            if round >= 3 {
                println!(
                    "{},{},{},{:.6},{:.6}",
                    if workers == 0 { "serial" } else { "pool" },
                    workers.max(1),
                    round - 2,
                    times[0],
                    times[1]
                );
                samples[0].push(times[0]);
                samples[1].push(times[1]);
            }
        }
        for row in &mut samples {
            row.sort_by(f64::total_cmp);
        }
        let (vm, jit) = (samples[0][4], samples[1][4]);
        eprintln!(
            "{}: VM {vm:.4} ms, NexaJIT {jit:.4} ms, {:.2}x, {:?}",
            if workers == 0 {
                "serial".to_owned()
            } else {
                format!("pool {workers}")
            },
            vm / jit,
            engines[1].jit_stats()
        );
    }
}
