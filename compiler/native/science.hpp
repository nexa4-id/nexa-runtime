#pragma once
// Checked, portable numeric kernels. Matrix inputs are validated before allocation.
namespace science {
using Vec=std::vector<double>;
using Matrix=std::vector<Vec>;
constexpr size_t limit=1048576;

const Args& entries(const V& x){
    if(x.obj().kind!=Array)throw Failure("expected array");
    return x.obj().items;
}
Vec vector_of(const V& x){
    auto& items=entries(x);
    if(items.empty()||items.size()>limit)throw Failure("invalid vector length");
    Vec result;
    for(const auto& item:items)result.push_back(item.real());
    return result;
}
Matrix matrix_of(const V& x){
    auto& rows=entries(x);
    if(rows.empty()||rows.size()>limit)throw Failure("invalid matrix");
    Matrix out;
    for(const auto& v:rows){
        auto row=vector_of(v);
        if(row.size()>limit/rows.size()||(!out.empty()&&row.size()!=out[0].size()))
            throw Failure("invalid matrix shape");
        out.push_back(std::move(row));
    }
    return out;
}
V as_value(const Vec& row){
    Args out;
    for(double n:row)out.emplace_back(n);
    return array_value(std::move(out));
}
V as_value(const Matrix& rows){
    Args out;
    for(const auto& row:rows)out.push_back(as_value(row));
    return array_value(std::move(out));
}
size_t index(const V& v,size_t size){
    I n=v.as<I>();
    if(n<0||size_t(n)>=size)throw Failure("invalid index");
    return size_t(n);
}
double normalize(Vec& row){
    double peak=*std::max_element(row.begin(),row.end()),sum=0;
    for(double& x:row){x=std::exp(x-peak);sum+=x;}
    for(double& x:row)x/=sum;
    return std::log(sum);
}
V gradient(Vec values,const Args& graph){
    struct Node{size_t left,right;double dx,dy;};
    std::vector<Node> tape;
    size_t n=values.size();
    if(graph.empty()||graph.size()>65536)throw Failure("invalid gradient tape length");
    for(auto& op:graph){
        auto& seq=entries(op);
        if(seq.size()!=2&&seq.size()!=3)throw Failure("gradient arity");
        auto& name=seq[0].text();
        size_t l=index(seq[1],values.size()),r=seq.size()==3?index(seq[2],values.size()):l;
        double x=values[l],y=values[r],z=0,dx=0,dy=0;
        if(name=="add"&&seq.size()==3){z=x+y;dx=1;dy=1;}
        else if(name=="sub"&&seq.size()==3){z=x-y;dx=1;dy=-1;}
        else if(name=="mul"&&seq.size()==3){z=x*y;dx=y;dy=x;}
        else if(name=="relu"&&seq.size()==2){z=std::max(x,0.0);dx=x>0?1:0;}
        else if(name=="sigmoid"&&seq.size()==2){z=1/(1+std::exp(-x));dx=z*(1-z);}
        else throw Failure("invalid gradient operation");
        if(!std::isfinite(z))throw Failure("non-finite gradient");
        values.push_back(z);tape.push_back({l,r,dx,dy});
    }
    Vec grad(values.size(),0);grad.back()=1;
    for(size_t i=tape.size();i-->0;){
        auto node=tape[i];double g=grad[n+i];
        grad[node.left]+=g*node.dx;grad[node.right]+=g*node.dy;
        if(!std::isfinite(grad[node.left])||!std::isfinite(grad[node.right]))throw Failure("non-finite gradient");
    }
    grad.resize(n);return as_value(grad);
}
V apply(const string& name,const Args& a){
    auto& x=a.at(0);
    if(name=="std.data.column"&&a.size()==2){
        Args out;
        for(auto& row:entries(x))out.push_back(field(row,a[1].text()));
        return array_value(std::move(out));
    }
    if(name=="std.ai.grad"&&a.size()==2)return gradient(vector_of(x),entries(a[1]));
    if(name=="std.ai.softmax"&&a.size()==1){auto row=vector_of(x);normalize(row);return as_value(row);}
    auto m=matrix_of(x);
    size_t rows=m.size(),cols=m[0].size();
    if(name=="std.tensor.shape"&&a.size()==1)return array_value({V(I(rows)),V(I(cols))});
    if(name=="std.tensor.transpose"&&a.size()==1){
        Matrix result(cols,Vec(rows));
        for(size_t i=0;i<rows;++i)for(size_t j=0;j<cols;++j)result[j][i]=m[i][j];
        return as_value(result);
    }
    const bool relu=name=="std.tensor.dense_relu";
    if((name=="std.tensor.matmul"&&a.size()==2)||((name=="std.ai.dense"||relu)&&a.size()==3)){
        auto w=matrix_of(a[1]);size_t count=w[0].size();
        if(cols!=w.size()||rows>limit/count||rows*count>64*limit/cols)throw Failure("matrix size mismatch");
        Vec bias=a.size()==3?vector_of(a[2]):Vec(count);
        if(bias.size()!=count)throw Failure("bias length mismatch");
        Matrix result(rows,Vec(count));
        for(size_t i=0;i<rows;++i){
            for(size_t k=0;k<cols;++k)
                for(size_t j=0;j<count;++j)result[i][j]+=m[i][k]*w[k][j];
            for(size_t j=0;j<count;++j){
                double value=result[i][j]+bias[j];
                // Reject overflow before ReLU could hide a negative infinity.
                if(!std::isfinite(value))throw Failure("non-finite tensor result");
                result[i][j]=relu?std::max(0.0,value):value;
            }
        }
        return as_value(result);
    }
    if(name=="std.ai.cross_entropy"&&a.size()==2){
        auto& labels=entries(a[1]);
        if(labels.size()!=rows)throw Failure("invalid labels");
        double loss=0;
        for(size_t i=0;i<rows;++i){
            auto& v=m[i];size_t category=index(labels[i],cols);
            double gap=*std::max_element(v.begin(),v.end())-v[category];
            loss+=(gap+normalize(v))/rows;
            v[category]-=1;for(double& g:v)g/=rows;
        }
        auto result=heap.alloc(Map);
        result->fields["gradient"]=as_value(m);result->fields["loss"]=V(loss);
        return V(result);
    }
    if(name=="std.ai.mse_gradient"&&a.size()==3){
        auto weights=vector_of(a[1]),labels=vector_of(a[2]);
        if(weights.size()!=cols||labels.size()!=rows)throw Failure("training shape mismatch");
        Vec grad(cols);
        for(size_t i=0;i<rows;++i){
            double pred=0;
            for(size_t j=0;j<cols;++j)pred+=weights[j]*m[i][j];
            for(size_t j=0;j<cols;++j)grad[j]+=2*(pred-labels[i])*m[i][j]/rows;
        }
        return as_value(grad);
    }
    throw Failure("invalid scientific call "+name);
}
}
