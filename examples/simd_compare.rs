//! Same operations and values. Interleaving parameters prevents pairing in the scalar case.
use nexa_runtime::{compiler, Vm};
use std::time::Instant;
fn main() {
    let mut variants = Vec::new();
    for (params, args) in [
        ("x,a,y,b", "1.5,4.0,2.25,2.0"),
        ("x,y,a,b", "1.5,2.25,4.0,2.0"),
    ] {
        let code=compiler::compile(&format!("fn f({params}){{let l=x*a;let r=y*b;return l+r;}}fn main(){{let i=0;let sum=0.0;while(i<100000){{sum=sum+f({args});i=i+1;}}print(sum);}}")).unwrap();
        variants.push((Vm::with_jit(1).unwrap(), code));
    }
    println!("sample,scalar_ms,simd_ms");
    for n in 0..24 {
        let mut times = [0.; 2];
        for idx in [n % 2, 1 - n % 2] {
            let (vm, code) = &mut variants[idx];
            let start = Instant::now();
            let result = vm.run(code).unwrap();
            times[idx] = start.elapsed().as_secs_f64() * 1000.;
            assert_eq!(result, ["1050000"]);
            let s = vm.jit_stats();
            assert_eq!(s.floats, 100000 * (n + 1));
            assert_eq!(s.simd_pairs, idx * s.floats);
        }
        if n >= 3 {
            println!("{},{:.6},{:.6}", n - 2, times[0], times[1]);
        }
    }
}
