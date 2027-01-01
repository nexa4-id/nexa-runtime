"""Optional JSON adapter for Nexa. Use only local, trusted ONNX models."""
import copy
import ctypes as c
import json
import math
import os
import sys
import subprocess
import tempfile
import argparse
from contextlib import ExitStack

P, U, Z, Q, I = c.c_void_p, c.c_uint, c.c_size_t, c.c_uint64, c.c_int
KERNEL = b"""
__kernel void product(__global const float *a, __global const float *b,
                      __global float *out, uint k, uint n,
                      __global const float *bias, uint relu) {
    size_t r=get_global_id(0), col=4*get_global_id(1);
    if(col+4<=n) {
        float4 sum=(float4)(0.0f);
        for(uint i=0;i<k;i++) sum+=a[r*k+i]*vload4(0,b+i*n+col);
        if(relu) {
            sum+=vload4(0,bias+col);
            if(all(isfinite(sum))) sum=fmax(sum,(float4)(0.0f));
        }
        vstore4(sum,0,out+r*n+col);
    } else {
        for(;col<n;col++) {
            float sum=0.0f;
            for(uint i=0;i<k;i++) sum+=a[r*k+i]*b[i*n+col];
            if(relu) {
                sum+=bias[col];
                if(isfinite(sum)) sum=fmax(sum,0.0f);
            }
            out[r*n+col]=sum;
        }
    }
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

def dimensions(a,b):
    m,k=shape(a)
    rows,n=shape(b)
    if rows!=k or m*n>1048576 or m*k*n>67108864:
        raise ValueError("incompatible or excessive matrix dimensions")
    return m,k,n

def matmul(a,b,bias=None):
    m,k,n=dimensions(a,b)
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
        if bias is not None and shape([bias])!=(1,n):
            raise ValueError("bias length mismatch")
        left_buffer=buffer(left,36)
        bias_buffer=left_buffer if bias is None else buffer((c.c_float*n)(*bias),36)
        out=buffer(result,2)
        for index,arg in enumerate([left_buffer,buffer(right,36),out,U(k),U(n),bias_buffer,U(bias is not None)]):
            call("SetKernelArg",[P,U,Z,P],kernel,index,c.sizeof(arg),c.byref(arg))
        call("EnqueueNDRangeKernel",[P,P,U,P,P,P,U,P,P],queue,kernel,2,None,(Z*2)(m,(n+3)//4),None,0,None,None)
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


def cuda_product(a,b,bias=None):
    m,_,n=dimensions(a,b)
    if bias is not None and shape([bias])!=(1,n):
        raise ValueError("bias length mismatch")
    import cupy as cp
    result=cp.asarray(a,dtype=cp.float32) @ cp.asarray(b,dtype=cp.float32)
    if bias is not None:
        result+=cp.asarray(bias,dtype=cp.float32)
        cp.maximum(result,0,out=result)
    out=cp.asnumpy(result).tolist()
    if shape(out)!=(m,n):
        raise ValueError("invalid CUDA result")
    return out

def gpu_request(a,b,timeout,bias=None,worker="_opencl"):
    # Keep the OpenCL driver out of the coordinator. Seekable streams ensure
    # that an unresponsive driver cannot block the parent on a pipe read.
    with tempfile.TemporaryFile() as source, tempfile.TemporaryFile() as dest:
        source.write(json.dumps([a,b,bias],allow_nan=False).encode())
        source.seek(0)
        child=subprocess.Popen([sys.executable,__file__,worker],stdin=source,stdout=dest)
        try:
            status=child.wait(timeout=timeout)
        except subprocess.TimeoutExpired as exc:
            child.kill()
            try:
                child.wait(timeout=2)
            except subprocess.TimeoutExpired:
                print("GPU worker did not confirm shutdown",file=sys.stderr)
            raise RuntimeError("GPU timeout") from exc
        if status:
            raise RuntimeError(f"GPU worker exited with status {status}")
        dest.seek(0)
        return json.load(dest)

def product(a,b,mode,timeout):
    m,_,n=dimensions(a,b)
    if mode!="cpu":
        try:
            output=gpu_request(a,b,timeout,worker="_cuda") if mode=="cuda" else gpu_request(a,b,timeout)
            if shape(output)!=(m,n):
                raise ValueError("unexpected GPU output shape")
            return output
        except (OSError,RuntimeError,ValueError) as exc:
            if mode!="auto":
                raise
            print(f"CPU fallback ({exc})",file=sys.stderr)
    columns=list(zip(*b))
    return [[sum(float(x)*float(y) for x,y in zip(row,col)) for col in columns] for row in a]

def infer(model, mode, timeout, tape=None):
    """Forward pass over bounded dense layers using the selected matrix backend."""
    layers = model["layers"]
    if not isinstance(layers, list) or not 1 <= len(layers) <= 16:
        raise ValueError("expected 1 to 16 layers")
    batch = model["inputs"]
    rows, width = shape(batch)
    work = 0
    for layer in layers:
        k, n = shape(layer["weights"])
        if k != width or rows*n > 1048576 or shape([layer["bias"]]) != (1,n):
            raise ValueError("incompatible dense layer")
        if layer.get("activation", "linear") not in ("linear", "relu", "softmax"):
            raise ValueError("invalid activation")
        work += rows*k*n
        if work > 67108864:
            raise ValueError("network too large")
        width = n
    for layer in layers:
        if tape is not None:
            tape.append(batch)
        fused = mode != "cpu" and layer.get("activation") == "relu"
        if fused:
            try:
                _, _, n = dimensions(batch, layer["weights"])
                result = gpu_request(batch, layer["weights"], timeout, layer["bias"], **({"worker":"_cuda"} if mode=="cuda" else {}))
                if shape(result) != (rows,n):
                    raise ValueError("unexpected GPU output shape")
                batch = result
            except (OSError,RuntimeError,ValueError) as exc:
                if mode != "auto":
                    raise
                print(f"CPU fallback ({exc})",file=sys.stderr)
                mode = "cpu"
                fused = False
                batch = product(batch, layer["weights"], "cpu", timeout)
        else:
            batch = product(batch, layer["weights"], mode, timeout)
        for i, row in enumerate(batch):
            values = row if fused else [x+b for x,b in zip(row, layer["bias"])]
            if not all(math.isfinite(x) for x in values):
                raise ValueError("non-finite layer output")
            if layer.get("activation") == "relu":
                values = [max(0.0,x) for x in values]
            elif layer.get("activation") == "softmax":
                peak = max(values)
                exp = [math.exp(x-peak) for x in values]
                total = math.fsum(exp)
                values = [x/total for x in exp]
            batch[i] = values
        shape(batch)
    return batch

def train(spec, mode, timeout):
    """Full-batch gradient descent with softmax cross-entropy."""
    model = copy.deepcopy({"inputs":spec["inputs"],"layers":spec["layers"]})
    layers = model["layers"]
    labels = spec["labels"]
    steps = spec.get("steps", 10)
    rate = spec.get("learning_rate", 0.1)
    if type(steps) is not int or not 1 <= steps <= 1000:
        raise ValueError("steps must be in 1..1000")
    if type(rate) not in (int,float) or not 0 < rate <= 10:
        raise ValueError("invalid learning rate")
    if not isinstance(layers,list) or not 1 <= len(layers) <= 16 or not all(isinstance(x,dict) for x in layers):
        raise ValueError("invalid dense layers")
    if layers[-1].get("activation") != "softmax" or any(
            x.get("activation","linear") not in ("linear","relu") for x in layers[:-1]):
        raise ValueError("training requires linear or relu hidden layers and softmax output")
    rows,width = shape(model["inputs"])
    work = 0
    for layer in layers:
        k,n = shape(layer["weights"])
        if k != width or not isinstance(layer["bias"],list) or shape([layer["bias"]]) != (1,n):
            raise ValueError("invalid training shape")
        work += rows*k*n
        width = n
    if work*(3*steps+1) > 268435456:
        raise ValueError("training work limit exceeded")
    if not isinstance(labels,list) or len(labels)!=rows or any(type(y) is not int or not 0<=y<width for y in labels):
        raise ValueError("one valid label per row required")

    def transpose(a):
        return [list(col) for col in zip(*a)]

    losses=[]
    for step in range(steps+1):
        tape=[]
        prob=infer(model,mode,timeout,tape)
        loss=-math.fsum(math.log(max(p[y],1e-300)) for p,y in zip(prob,labels))/rows
        losses.append(loss)
        if step==steps:
            break
        delta=[[(v-(j==y))/rows for j,v in enumerate(row)] for row,y in zip(prob,labels)]
        for index in reversed(range(len(layers))):
            layer=layers[index]
            weights=layer["weights"]
            gradient=product(transpose(tape[index]),delta,mode,timeout)
            if index:
                previous=product(delta,transpose(weights),mode,timeout)
                if layers[index-1].get("activation")=="relu":
                    previous=[[v if a>0 else 0.0 for v,a in zip(ds,x)]
                              for ds,x in zip(previous,tape[index])]
            layer["weights"]=[[w-rate*g for w,g in zip(line,grad)]
                              for line,grad in zip(weights,gradient)]
            layer["bias"]=[b-rate*math.fsum(col) for b,col in zip(layer["bias"],zip(*delta))]
            if index:
                delta=previous
    model["loss"]=losses
    return model

def main():
    if sys.argv[1:] in (["_opencl"],["_cuda"]):
        engine=cuda_product if sys.argv[1]=="_cuda" else matmul
        a,b,bias=json.load(sys.stdin)
        print(json.dumps(engine(a,b,bias),allow_nan=False))
        return
    parser=argparse.ArgumentParser()
    parser.add_argument("mode",choices=["test","matmul","cuda","auto","cpu","onnx","infer","train"])
    parser.add_argument("--backend",choices=["cpu","auto","gpu","cuda"],default="auto")
    parser.add_argument("model",nargs="?")
    parser.add_argument("--timeout",type=float,default=15)
    args=parser.parse_args()
    if not 0<args.timeout<=300:
        parser.error("timeout must be in (0, 300]")
    if args.mode=="train":
        result=train(json.load(sys.stdin),args.backend,args.timeout)
    elif args.mode=="infer":
        result=infer(json.load(sys.stdin),args.backend,args.timeout)
    elif args.mode=="onnx":
        if not args.model:
            parser.error("onnx requires a model path")
        result=predict(args.model,json.load(sys.stdin))
    elif args.mode=="test":
        a=[[i-2,3,4] for i in range(19)]
        b=[[j+i for j in range(7)] for i in range(3)]
        if product(a,b,"matmul",args.timeout)!=product(a,b,"cpu",args.timeout):
            raise RuntimeError("GPU and CPU output differ")
        print("GPU result matches CPU (19x3 by 3x7)")
        return
    else:
        obj=json.load(sys.stdin)
        result=product(obj["a"],obj["b"],args.mode,args.timeout)
    print(json.dumps(result,allow_nan=False))

if __name__=="__main__":
    try:
        main()
    except (OSError,ValueError,KeyError,RuntimeError,OverflowError,TypeError) as exc:
        sys.exit(str(exc))
