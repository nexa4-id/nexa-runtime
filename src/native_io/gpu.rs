//! FP32 matrix products via the vendor C driver APIs. No toolkit needed at build time.
use super::*;
use std::ptr::null;
type R<T> = Result<T, String>;
fn matrix(input: &Value) -> R<(Vec<f32>, usize, usize)> {
    let rows = input.as_array().ok_or("expected matrix")?;
    let n = rows.first().and_then(Value::as_array).map_or(0, Vec::len);
    if n == 0 || rows.len() * n > 1048576 {
        return Err("matrix size limit".into());
    }
    let mut values = Vec::with_capacity(rows.len() * n);
    for row in rows {
        for item in row
            .as_array()
            .filter(|r| r.len() == n)
            .ok_or("ragged matrix")?
        {
            values.push(
                item.as_f64()
                    .map(|v| v as f32)
                    .filter(|v| v.is_finite())
                    .ok_or("expected finite f32")?,
            );
        }
    }
    Ok((values, rows.len(), n))
}
pub(super) fn run(engine: &str, input: &Value) -> R<Value> {
    let (a, m, k) = matrix(&input["a"])?;
    let (b, k2, n) = matrix(&input["b"])?;
    if k != k2 || m * n > 1048576 || m * n * k > 268435456 {
        return Err("incompatible or oversized matrices".into());
    }
    let mut out = vec![0f32; m * n];
    // Device sizes and all kernel indices are bounded by the checks above.
    unsafe {
        match engine {
            "cuda" => cuda(&a, &b, &mut out, k as u32, n as u32)?,
            "opencl" => opencl(&a, &b, &mut out, k as u32, n as u32)?,
            _ => return Err("expected cuda or opencl".into()),
        }
    }
    if out.iter().any(|x| !x.is_finite()) {
        return Err("non-finite GPU result".into());
    }
    Ok(serde_json::json!(out.chunks_exact(n).collect::<Vec<_>>()))
}
fn check(status: i32) -> R<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!("GPU driver returned {status}"))
    }
}
// A fresh CUDA context owns the module and all device allocations.
struct Context(Ptr, unsafe extern "C" fn(Ptr) -> i32);
impl Drop for Context {
    fn drop(&mut self) {
        if self.0.is_null() {
            return;
        }
        unsafe {
            (self.1)(self.0);
        }
    }
}
unsafe fn cuda(a: &[f32], b: &[f32], out: &mut [f32], mut k: u32, mut n: u32) -> R<()> {
    let l = Library::open("NEXA_CUDA", "libcuda.so.1", "libcuda.dylib", "nvcuda.dll")?;
    check(api!(l, cuInit, unsafe extern "C" fn(u32) -> i32)(0))?;
    let mut device = 0;
    check(api!(
        l,
        cuDeviceGet,
        unsafe extern "C" fn(*mut i32, i32) -> i32
    )(&mut device, 0))?;
    let destroy = api!(l, cuCtxDestroy_v2, unsafe extern "C" fn(Ptr) -> i32);
    let mut ctx = null_mut();
    check(api!(
        l,
        cuCtxCreate_v2,
        unsafe extern "C" fn(*mut Ptr, u32, i32) -> i32
    )(&mut ctx, 0, device))?;
    let _guard = Context(ctx, destroy);
    let mut module = null_mut();
    let ptx = CString::new(include_str!("product.ptx")).unwrap();
    check(api!(
        l,
        cuModuleLoadData,
        unsafe extern "C" fn(*mut Ptr, *const c_void) -> i32
    )(&mut module, ptx.as_ptr().cast()))?;
    let mut function = null_mut();
    check(api!(
        l,
        cuModuleGetFunction,
        unsafe extern "C" fn(*mut Ptr, Ptr, Str) -> i32
    )(&mut function, module, c"product".as_ptr()))?;
    let alloc = api!(
        l,
        cuMemAlloc_v2,
        unsafe extern "C" fn(*mut u64, usize) -> i32
    );
    let upload = api!(
        l,
        cuMemcpyHtoD_v2,
        unsafe extern "C" fn(u64, *const c_void, usize) -> i32
    );
    let mut buffers = [0u64; 3];
    for (i, len) in [a.len(), b.len(), out.len()].into_iter().enumerate() {
        check(alloc(&mut buffers[i], len * 4))?;
    }
    for (i, src) in [a, b].iter().enumerate() {
        check(upload(buffers[i], src.as_ptr().cast(), src.len() * 4))?;
    }
    let mut count = out.len() as u32;
    let mut args = buffers
        .iter_mut()
        .map(|p| (p as *mut u64).cast::<c_void>())
        .collect::<Vec<_>>();
    for v in [&mut k, &mut n, &mut count] {
        args.push((v as *mut u32).cast());
    }
    let launch = api!(
        l,
        cuLaunchKernel,
        unsafe extern "C" fn(
            Ptr,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            Ptr,
            *mut Ptr,
            *mut Ptr,
        ) -> i32
    );
    check(launch(
        function,
        count.div_ceil(128),
        1,
        1,
        128,
        1,
        1,
        0,
        null_mut(),
        args.as_mut_ptr(),
        null_mut(),
    ))?;
    check(api!(
        l,
        cuMemcpyDtoH_v2,
        unsafe extern "C" fn(Ptr, u64, usize) -> i32
    )(out.as_mut_ptr().cast(), buffers[2], out.len() * 4))
}
unsafe fn opencl(a: &[f32], b: &[f32], out: &mut [f32], k: u32, n: u32) -> R<()> {
    let l = Library::open(
        "NEXA_OPENCL",
        "libOpenCL.so.1",
        "/System/Library/Frameworks/OpenCL.framework/OpenCL",
        "OpenCL.dll",
    )?;
    let mut platforms = [null_mut(); 16];
    let mut total = 0;
    check(api!(
        l,
        clGetPlatformIDs,
        unsafe extern "C" fn(u32, *mut Ptr, *mut u32) -> i32
    )(16, platforms.as_mut_ptr(), &mut total))?;
    let get = api!(
        l,
        clGetDeviceIDs,
        unsafe extern "C" fn(Ptr, u64, u32, *mut Ptr, *mut u32) -> i32
    );
    let mut dev = null_mut();
    if !platforms
        .into_iter()
        .take(total as usize)
        .any(|p| get(p, 4, 1, &mut dev, null_mut()) == 0)
    {
        return Err("no OpenCL GPU".into());
    }
    let mut status = 0;
    let ctx = Context(
        api!(
            l,
            clCreateContext,
            unsafe extern "C" fn(*const isize, u32, *const Ptr, Ptr, Ptr, *mut i32) -> Ptr
        )(null(), 1, &dev, null_mut(), null_mut(), &mut status),
        api!(l, clReleaseContext, unsafe extern "C" fn(Ptr) -> i32),
    );
    check(status)?;
    let queue = Context(
        api!(
            l,
            clCreateCommandQueue,
            unsafe extern "C" fn(Ptr, Ptr, u64, *mut i32) -> Ptr
        )(ctx.0, dev, 0, &mut status),
        api!(l, clReleaseCommandQueue, unsafe extern "C" fn(Ptr) -> i32),
    );
    check(status)?;
    let source=c"__kernel void product(__global const float *a,__global const float *b,__global float *out,uint k,uint n){
 uint id=get_global_id(0),row=id/n,col=id%n;
 float acc=0;
 for(uint j=0;j<k;j++)acc=fma(a[row*k+j],b[j*n+col],acc);
 out[id]=acc;}";
    let program = Context(
        api!(
            l,
            clCreateProgramWithSource,
            unsafe extern "C" fn(Ptr, u32, *const Str, *const usize, *mut i32) -> Ptr
        )(ctx.0, 1, &source.as_ptr(), null(), &mut status),
        api!(l, clReleaseProgram, unsafe extern "C" fn(Ptr) -> i32),
    );
    check(status)?;
    check(api!(
        l,
        clBuildProgram,
        unsafe extern "C" fn(Ptr, u32, *const Ptr, Str, Ptr, Ptr) -> i32
    )(program.0, 1, &dev, null(), null_mut(), null_mut()))?;
    let kernel = Context(
        api!(
            l,
            clCreateKernel,
            unsafe extern "C" fn(Ptr, Str, *mut i32) -> Ptr
        )(program.0, c"product".as_ptr(), &mut status),
        api!(l, clReleaseKernel, unsafe extern "C" fn(Ptr) -> i32),
    );
    check(status)?;
    let alloc = api!(
        l,
        clCreateBuffer,
        unsafe extern "C" fn(Ptr, u64, usize, Ptr, *mut i32) -> Ptr
    );
    let release = api!(l, clReleaseMemObject, unsafe extern "C" fn(Ptr) -> i32);
    let set = api!(
        l,
        clSetKernelArg,
        unsafe extern "C" fn(Ptr, u32, usize, *const c_void) -> i32
    );
    let mut mem = Vec::new();
    for (i, src) in [a, b, &*out].into_iter().enumerate() {
        let (flags, ptr) = if i == 2 {
            (2, null_mut())
        } else {
            (36, src.as_ptr().cast_mut().cast())
        };
        let buffer = alloc(ctx.0, flags, std::mem::size_of_val(src), ptr, &mut status);
        check(status)?;
        mem.push(Context(buffer, release));
        check(set(
            kernel.0,
            i as u32,
            std::mem::size_of::<Ptr>(),
            (&buffer as *const Ptr).cast(),
        ))?;
    }
    for (i, v) in [(3, k), (4, n)] {
        check(set(kernel.0, i, 4, (&v as *const u32).cast()))?;
    }
    let enqueue = api!(
        l,
        clEnqueueNDRangeKernel,
        unsafe extern "C" fn(
            Ptr,
            Ptr,
            u32,
            *const usize,
            *const usize,
            *const usize,
            u32,
            *const Ptr,
            *mut Ptr,
        ) -> i32
    );
    check(enqueue(
        queue.0,
        kernel.0,
        1,
        null(),
        &out.len(),
        null(),
        0,
        null(),
        null_mut(),
    ))?;
    let read = api!(
        l,
        clEnqueueReadBuffer,
        unsafe extern "C" fn(Ptr, Ptr, u32, usize, usize, Ptr, u32, *const Ptr, *mut Ptr) -> i32
    );
    check(read(
        queue.0,
        mem[2].0,
        1,
        0,
        std::mem::size_of_val(out),
        out.as_mut_ptr().cast(),
        0,
        null(),
        null_mut(),
    ))
}
#[test]
fn reject_malformed() {
    for data in ["[]", "[[]]", "[[1],[]]", "[[1e100]]"] {
        assert!(matrix(&serde_json::from_str(data).unwrap()).is_err());
    }
}
