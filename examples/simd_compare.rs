//! Compare identical bytecode with automatic pairing disabled and enabled.
use nexa_runtime::{compiler, Vm};
use std::time::Instant;
fn main() {
    let code=compiler::compile("fn f(x,y,a,b){let l=x*a;let r=y*b;return l+r;}fn main(){let i=0;let sum=0.0;while(i<100000){sum=sum+f(1.5,2.25,4.0,2.0);i=i+1;}print(sum);}").unwrap();
    let mut variants = [
        Vm::with_jit(1).unwrap(),
        Vm::with_jit_options(1, None, true).unwrap(),
    ];
    println!("sample,scalar_ms,simd_ms");
    for n in 0..24 {
        let mut times = [0.; 2];
        for idx in [n % 2, 1 - n % 2] {
            let vm = &mut variants[idx];
            let start = Instant::now();
            let result = vm.run(&code).unwrap();
            times[idx] = start.elapsed().as_secs_f64() * 1000.;
            assert_eq!(result, ["1050000"]);
            let s = vm.jit_stats();
            assert_eq!(s.floats, 100000 * (n + 1));
            assert_eq!(s.simd_pairs, idx);
        }
        if n >= 3 {
            println!("{},{:.6},{:.6}", n - 2, times[0], times[1]);
        }
    }
}
