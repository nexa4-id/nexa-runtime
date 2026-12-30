use nexa_runtime::{compiler, Vm};
use std::time::Instant;
fn main() {
    println!("type,sample,vm_ms,jit_ms");
    for (name, seed) in [("int", "1"), ("float", "1.0")] {
        let code=compiler::compile(&format!("fn f(x){{let y=x+1;let z=y*3;return z-y-y;}}fn main(){{let i=0;let x={seed};while(i<100000){{x=f(x);i=i+1;}}print(x);}}")).unwrap();
        let mut vm = Vm::new(1).unwrap();
        let mut jit = Vm::with_jit(1).unwrap();
        let run = |v: &mut Vm| {
            let start = Instant::now();
            let result = v.run(&code).unwrap();
            let ms = start.elapsed().as_secs_f64() * 1000.;
            assert_eq!(result, ["100001"]);
            ms
        };
        for i in 0..12 {
            let (a, b) = if i % 2 == 0 {
                (run(&mut vm), run(&mut jit))
            } else {
                let b = run(&mut jit);
                (run(&mut vm), b)
            };
            assert_eq!(jit.jit_stats().functions, 100000 * (i + 1));
            if i >= 3 {
                println!("{name},{},{a:.6},{b:.6}", i - 2);
            }
        }
    }
}
