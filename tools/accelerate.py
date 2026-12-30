"""Optional JSON adapter for Nexa. Use only local, trusted ONNX models."""
import ctypes as c
import json
import math
import os
import sys
from contextlib import ExitStack

P, U, Z, Q, I = c.c_void_p, c.c_uint, c.c_size_t, c.c_uint64, c.c_int
KERNEL = b"""
__kernel void product(__global const float *a, __global const float *b,
                      __global float *out, uint k, uint n) {
    size_t r=get_global_id(0), col=get_global_id(1);
    float sum=0.0f;
    for(uint i=0;i<k;i++) sum+=a[r*k+i]*b[i*n+col];
    out[r*n+col]=sum;
}
"""

def shape(matrix):
    if not isinstance(matrix,list) or not matrix or not isinstance(matrix[0],list) or not matrix[0]:
        raise ValueError("expected nonempty numeric matrix")
    width=len(matrix[0])
    if len(matrix)*width>1048576:
        raise ValueError("matrix too large")
    for row in matrix:
        if not isinstance(row,list) or len(row)!=width or any(type(v) not in (int,float) or not math.isfinite(c.c_float(v).value) for v in row):
            raise ValueError("invalid FP32 matrix")
    return len(matrix),width

def matmul(a,b):
    m,k=shape(a)
    rows,n=shape(b)
    if rows!=k or m*n>1048576 or m*k*n>67108864:
        raise ValueError("incompatible or excessive matrix dimensions")
    lib=c.WinDLL("OpenCL.dll",winmode=0x800) if os.name=="nt" else c.CDLL("libOpenCL.so.1")
    def call(name,signature,*args,handle=False):
        fn=getattr(lib,"cl"+name)
        fn.argtypes=signature
        fn.restype=P if handle else I
        result=fn(*args)
        if not handle and result:
            raise RuntimeError(f"{name} failed ({result})")
        return result
    count=U()
    call("GetPlatformIDs",[U,P,P],0,None,c.byref(count))
    platforms=(P*count.value)()
    call("GetPlatformIDs",[U,P,P],count,platforms,None)
    device=P()
    for platform in platforms:
        try:
            call("GetDeviceIDs",[P,Q,U,P,P],platform,4,1,c.byref(device),None)
            break
        except RuntimeError:
            continue
    else:
        raise RuntimeError("No OpenCL GPU found")
    name=c.create_string_buffer(1024)
    call("GetDeviceInfo",[P,U,Z,P,P],device,0x102B,len(name),name,None)
    print(name.value.decode(errors="replace"),file=sys.stderr)
    with ExitStack() as cleanup:
        def create(kind,types,*args,release=None):
            error=I()
            h=call("Create"+kind,types+[P],*args,c.byref(error),handle=True)
            if error.value or not h:
                raise RuntimeError(f"{kind} creation failed ({error.value})")
            cleanup.callback(call,"Release"+(release or kind),[P],h)
            return P(h)
        ctx=create("Context",[P,U,P,P,P],None,1,c.byref(device),None,None)
        queue=create("CommandQueue",[P,P,Q],ctx,device,0)
        src=c.c_char_p(KERNEL)
        prog=create("ProgramWithSource",[P,U,P,P],ctx,1,c.byref(src),None,release="Program")
        call("BuildProgram",[P,U,P,P,P,P],prog,1,c.byref(device),None,None,None)
        kernel=create("Kernel",[P,c.c_char_p],prog,b"product")
        def buffer(data,flags):
            return create("Buffer",[P,Q,Z,P],ctx,flags,c.sizeof(data),data if flags&32 else None,release="MemObject")
        left=(c.c_float*(m*k))(*(v for row in a for v in row))
        right=(c.c_float*(k*n))(*(v for row in b for v in row))
        result=(c.c_float*(m*n))()
        out=buffer(result,2)
        for index,arg in enumerate([buffer(left,36),buffer(right,36),out,U(k),U(n)]):
            call("SetKernelArg",[P,U,Z,P],kernel,index,c.sizeof(arg),c.byref(arg))
        call("EnqueueNDRangeKernel",[P,P,U,P,P,P,U,P,P],queue,kernel,2,None,(Z*2)(m,n),None,0,None,None)
        call("EnqueueReadBuffer",[P,P,U,Z,Z,P,U,P,P],queue,out,1,0,c.sizeof(result),result,0,None,None)
        return [result[i:i+n] for i in range(0,m*n,n)]

def predict(model,inputs):
    import numpy as np
    import onnxruntime as ort
    session=ort.InferenceSession(model,providers=["CPUExecutionProvider"])
    feeds={}
    for item in session.get_inputs():
        if item.type!="tensor(float)":
            raise ValueError("only FP32 ONNX inputs are supported")
        feeds[item.name]=np.asarray(inputs[item.name],dtype=np.float32)
    return [x.tolist() for x in session.run(None,feeds)]

if __name__=="__main__":
    if sys.argv[1:]==["test"]:
        a=[[i-2,3,4] for i in range(19)]
        b=[[j+i for j in range(7)] for i in range(3)]
        expected=[[sum(x*y for x,y in zip(row,col)) for col in zip(*b)] for row in a]
        if matmul(a,b)!=expected:
            raise RuntimeError("GPU and CPU output differ")
        print("GPU result matches CPU (19x3 by 3x7)")
    elif sys.argv[1:]==["matmul"]:
        obj=json.load(sys.stdin)
        print(json.dumps(matmul(obj["a"],obj["b"]),allow_nan=False))
    elif len(sys.argv)==3 and sys.argv[1]=="onnx":
        print(json.dumps(predict(sys.argv[2],json.load(sys.stdin)),allow_nan=False))
    else:
        sys.exit("use test, matmul or onnx MODEL")
