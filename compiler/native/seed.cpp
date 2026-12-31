#include "runtime.hpp"
static Register entry105("ch",2,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);
{
if (truth(binary(">=",Args{p1,call("len",Args{p0,},"")})))
{
return txt("");
}
return call("std.text.slice",Args{p0,p1,binary("+",Args{p1,number("1")}),},"");
}
return V();});
static Register entry192("member",2,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);
{
if (truth(binary("==",Args{p1,txt("")})))
{
return V(false);
}
return call("std.text.contains",Args{p0,p1,},"");
}
return V();});
static Register entry289("letter",1,[](const Args& av)->V{V p0=av.at(0);
{
return call("member",Args{txt("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_"),p0,},"");
}
return V();});
static Register entry380("digit",1,[](const Args& av)->V{V p0=av.at(0);
{
return call("member",Args{txt("0123456789"),p0,},"");
}
return V();});
static Register entry427("token",2,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);
{
while (truth(V(true)))
{
V v471=call("ch",Args{p0,p1,},"");
if (truth(call("member",Args{txt(" \t\r\n"),v471,},"")))
{
p1=binary("+",Args{p1,number("1")});
continue;
}
if (truth(binary("==",Args{v471,txt("/")})))
{
if (truth(binary("==",Args{call("ch",Args{p0,binary("+",Args{p1,number("1")}),},""),txt("/")})))
{
while (truth(binary("!=",Args{call("ch",Args{p0,p1,},""),txt("")})))
{
if (truth(binary("==",Args{call("ch",Args{p0,p1,},""),txt("\n")})))
{
break;
}
p1=binary("+",Args{p1,number("1")});
}
continue;
}
}
break;
}
V v804=call("ch",Args{p0,p1,},"");
V v827=v804;
p1=binary("+",Args{p1,number("1")});
if (truth(call("letter",Args{v804,},"")))
{
while (truth(V(true)))
{
V v914=call("ch",Args{p0,p1,},"");
if (truth(binary("==",Args{call("letter",Args{v914,},""),V(false)})))
{
if (truth(binary("==",Args{call("digit",Args{v914,},""),V(false)})))
{
break;
}
}
v827=binary("+",Args{v827,v914});
p1=binary("+",Args{p1,number("1")});
}
}
else
{
if (truth(call("digit",Args{v804,},"")))
{
while (truth(call("digit",Args{call("ch",Args{p0,p1,},""),},"")))
{
v827=binary("+",Args{v827,call("ch",Args{p0,p1,},"")});
p1=binary("+",Args{p1,number("1")});
}
if (truth(binary("==",Args{call("ch",Args{p0,p1,},""),txt(".")})))
{
if (truth(call("digit",Args{call("ch",Args{p0,binary("+",Args{p1,number("1")}),},""),},"")))
{
v827=binary("+",Args{v827,txt(".")});
p1=binary("+",Args{p1,number("1")});
while (truth(call("digit",Args{call("ch",Args{p0,p1,},""),},"")))
{
v827=binary("+",Args{v827,call("ch",Args{p0,p1,},"")});
p1=binary("+",Args{p1,number("1")});
}
}
}
}
else
{
if (truth(binary("==",Args{v804,txt("\"")})))
{
while (truth(V(true)))
{
V v1541=call("ch",Args{p0,p1,},"");
if (truth(binary("==",Args{v1541,txt("")})))
{
throw Failure(render(txt("unterminated string")));
}
if (truth(call("member",Args{txt("\r\n"),v1541,},"")))
{
throw Failure(render(txt("newline in literal")));
}
v827=binary("+",Args{v827,v1541});
p1=binary("+",Args{p1,number("1")});
if (truth(binary("==",Args{v1541,txt("\"")})))
{
break;
}
if (truth(binary("==",Args{v1541,txt("\\")})))
{
V v1857=call("ch",Args{p0,p1,},"");
if (truth(binary("==",Args{call("member",Args{txt("nrt\"\\"),v1857,},""),V(false)})))
{
throw Failure(render(txt("invalid escape")));
}
v827=binary("+",Args{v827,v1857});
p1=binary("+",Args{p1,number("1")});
}
}
}
else
{
if (truth(call("member",Args{txt("-="),v804,},"")))
{
if (truth(binary("==",Args{call("ch",Args{p0,p1,},""),txt(">")})))
{
return array_value(Args{binary("+",Args{v804,txt(">")}),binary("+",Args{p1,number("1")}),});
}
}
if (truth(call("member",Args{txt("=!<>"),v804,},"")))
{
if (truth(binary("==",Args{call("ch",Args{p0,p1,},""),txt("=")})))
{
v827=binary("+",Args{v827,txt("=")});
p1=binary("+",Args{p1,number("1")});
}
}
}
}
}
return array_value(Args{v827,p1,});
}
return V();});
static Register entry2404("peek",2,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);
{
return call("get",Args{call("token",Args{p0,p1,},""),number("0"),},"");
}
return V();});
static Register entry2447("expect",3,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
V v2471=call("token",Args{p0,p1,},"");
if (truth(binary("!=",Args{call("get",Args{v2471,number("0"),},""),p2})))
{
throw Failure(render(binary("+",Args{binary("+",Args{binary("+",Args{txt("expected "),p2}),txt(" near ")}),call("str",Args{p1,},"")})));
}
return call("get",Args{v2471,number("1"),},"");
}
return V();});
static Register entry2579("name",1,[](const Args& av)->V{V p0=av.at(0);
{
if (truth(binary("==",Args{call("len",Args{p0,},""),number("0")})))
{
throw Failure(render(txt("missing name")));
}
if (truth(binary("==",Args{call("letter",Args{call("std.text.slice",Args{p0,number("0"),number("1"),},""),},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("invalid name "),p0})));
}
if (truth(call("std.text.contains",Args{p0,txt("."),},"")))
{
throw Failure(render(binary("+",Args{txt("invalid name "),p0})));
}
if (truth(call("std.text.contains",Args{txt(" fn let return while if else break continue print throw true false worker wait submit struct "),binary("+",Args{binary("+",Args{txt(" "),p0}),txt(" ")}),},"")))
{
throw Failure(render(binary("+",Args{txt("reserved name "),p0})));
}
return p0;
}
return V();});
static Register entry2955("priority",1,[](const Args& av)->V{V p0=av.at(0);
{
if (truth(call("member",Args{txt("+-"),p0,},"")))
{
return number("2");
}
if (truth(call("member",Args{txt("*/"),p0,},"")))
{
return number("3");
}
if (truth(binary("!=",Args{p0,txt("")})))
{
if (truth(call("std.text.contains",Args{txt(" == != < <= > >= "),binary("+",Args{binary("+",Args{txt(" "),p0}),txt(" ")}),},"")))
{
return number("1");
}
}
return number("0");
}
return V();});
static Register entry3247("quoted",1,[](const Args& av)->V{V p0=av.at(0);
{
return binary("+",Args{binary("+",Args{txt("\""),p0}),txt("\"")});
}
return V();});
static Register entry3284("generic",2,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);
{
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("<")})))
{
return p1;
}
V v3345=number("1");
p1=call("expect",Args{p0,p1,txt("<"),},"");
while (truth(binary(">",Args{v3345,number("0")})))
{
V v3411=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v3411,number("0"),},""),txt("")})))
{
throw Failure(render(txt("unfinished generic")));
}
if (truth(binary("==",Args{call("get",Args{v3411,number("0"),},""),txt("<")})))
{
v3345=binary("+",Args{v3345,number("1")});
}
if (truth(binary("==",Args{call("get",Args{v3411,number("0"),},""),txt(">")})))
{
v3345=binary("-",Args{v3345,number("1")});
}
p1=call("get",Args{v3411,number("1"),},"");
}
return p1;
}
return V();});
static Register entry3620("annotation",3,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),p2})))
{
return array_value(Args{txt(""),p1,});
}
V v3695=call("token",Args{p0,call("expect",Args{p0,p1,p2,},""),},"");
return array_value(Args{call("name",Args{call("get",Args{v3695,number("0"),},""),},""),call("generic",Args{p0,call("get",Args{v3695,number("1"),},""),},""),});
}
return V();});
static Register entry3778("args",5,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
V v3810=number("0");
V v3823=txt("");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),p3})))
{
while (truth(V(true)))
{
V v3899=call("expression",Args{p0,p1,p2,number("1"),binary("+",Args{p4,number("1")}),},"");
v3823=binary("+",Args{binary("+",Args{v3823,call("get",Args{v3899,number("0"),},"")}),txt(",")});
v3810=binary("+",Args{v3810,number("1")});
p1=call("get",Args{v3899,number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
return array_value(Args{v3823,call("expect",Args{p0,p1,p3,},""),v3810,});
}
return V();});
static Register entry4141("qualified",3,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
while (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt(".")})))
{
V v4201=call("token",Args{p0,call("expect",Args{p0,p1,txt("."),},""),},"");
p2=binary("+",Args{binary("+",Args{p2,txt(".")}),call("name",Args{call("get",Args{v4201,number("0"),},""),},"")});
p1=call("get",Args{v4201,number("1"),},"");
}
return array_value(Args{p2,p1,});
}
return V();});
static Register entry4319("braced",4,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v4347=call("expression",Args{p0,call("expect",Args{p0,p1,txt("{"),},""),p2,number("1"),binary("+",Args{p3,number("1")}),},"");
return array_value(Args{call("get",Args{v4347,number("0"),},""),call("expect",Args{p0,call("get",Args{v4347,number("1"),},""),txt("}"),},""),});
}
return V();});
static Register entry4450("closure_expr",4,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v4484=call("std.map.keys",Args{p2,},"");
V v4517=txt("");
V v4538=call("map",Args{},"");
V v4559=number("0");
V v4572=number("0");
while (truth(binary("<",Args{v4559,call("len",Args{v4484,},"")})))
{
V v4620=call("get",Args{v4484,v4559,},"");
if (truth(binary("==",Args{call("std.text.slice",Args{v4620,number("0"),number("1"),},""),txt("@")})))
{
v4538=call("put",Args{v4538,v4620,call("get",Args{p2,v4620,},""),},"");
}
else
{
v4538=call("put",Args{v4538,v4620,binary("+",Args{binary("+",Args{txt("cap.at("),call("str",Args{v4572,},"")}),txt(")")}),},"");
v4572=binary("+",Args{v4572,number("1")});
v4517=binary("+",Args{binary("+",Args{v4517,call("get",Args{p2,v4620,},"")}),txt(",")});
}
v4559=binary("+",Args{v4559,number("1")});
}
p1=call("expect",Args{p0,p1,txt("("),},"");
V v4930=number("0");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v5000=call("token",Args{p0,p1,},"");
v4538=call("put",Args{v4538,call("name",Args{call("get",Args{v5000,number("0"),},""),},""),binary("+",Args{binary("+",Args{txt("av.at("),call("str",Args{v4930,},"")}),txt(")")}),},"");
v4930=binary("+",Args{v4930,number("1")});
p1=call("get",Args{call("annotation",Args{p0,call("get",Args{v5000,number("1"),},""),txt(":"),},""),number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
V v5251=call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},"");
V v5302=call("braced",Args{p0,call("get",Args{v5251,number("1"),},""),v4538,p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("closure(Args{"),v4517}),txt("},")}),call("str",Args{v4930,},"")}),txt(",[](const Args& cap,const Args& av){return ")}),call("guard",Args{call("get",Args{v5251,number("0"),},""),call("get",Args{v5302,number("0"),},""),},"")}),txt(";})")}),call("get",Args{v5302,number("1"),},""),});
}
return V();});
static Register entry5493("attempt",4,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v5522=call("braced",Args{p0,p1,p2,p3,},"");
if (truth(binary("!=",Args{call("peek",Args{p0,call("get",Args{v5522,number("1"),},""),},""),txt("catch")})))
{
return array_value(Args{binary("+",Args{binary("+",Args{txt("attempt([&](){return "),call("get",Args{v5522,number("0"),},"")}),txt(";})")}),call("get",Args{v5522,number("1"),},""),});
}
p1=call("expect",Args{p0,call("expect",Args{p0,call("get",Args{v5522,number("1"),},""),txt("catch"),},""),txt("("),},"");
V v5708=call("token",Args{p0,p1,},"");
V v5730=call("name",Args{call("get",Args{v5708,number("0"),},""),},"");
V v5758=binary("+",Args{txt("err"),call("str",Args{p1,},"")});
V v5786=call("braced",Args{p0,call("expect",Args{p0,call("get",Args{v5708,number("1"),},""),txt(")"),},""),call("put",Args{p2,v5730,v5758,},""),p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("([&]()->V{try{return "),call("get",Args{v5522,number("0"),},"")}),txt(";}catch(const std::exception& e){V ")}),v5758}),txt("=txt(e.what());return ")}),call("get",Args{v5786,number("0"),},"")}),txt(";}}())")}),call("get",Args{v5786,number("1"),},""),});
}
return V();});
static Register entry5991("match_expr",4,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v6023=call("expression",Args{p0,p1,p2,number("1"),binary("+",Args{p3,number("1")}),},"");
V v6066=binary("+",Args{txt("subject"),call("str",Args{p1,},"")});
V v6096=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("([&]()->V{V "),v6066}),txt("=")}),call("get",Args{v6023,number("0"),},"")}),txt(";")});
p1=call("expect",Args{p0,call("get",Args{v6023,number("1"),},""),txt("{"),},"");
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
V v6220=call("token",Args{p0,p1,},"");
V v6250=call("qualified",Args{p0,call("get",Args{v6220,number("1"),},""),call("name",Args{call("get",Args{v6220,number("0"),},""),},""),},"");
V v6312=p2;
p1=call("get",Args{v6250,number("1"),},"");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("(")})))
{
V v6391=call("token",Args{p0,call("expect",Args{p0,p1,txt("("),},""),},"");
v6312=call("put",Args{v6312,call("name",Args{call("get",Args{v6391,number("0"),},""),},""),binary("+",Args{binary("+",Args{txt("field("),v6066}),txt(",\"value\")")}),},"");
p1=call("expect",Args{p0,call("get",Args{v6391,number("1"),},""),txt(")"),},"");
}
V v6551=call("expression",Args{p0,call("expect",Args{p0,p1,txt("=>"),},""),v6312,number("1"),binary("+",Args{p3,number("1")}),},"");
v6096=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{v6096,txt("if (isa(")}),v6066}),txt(",")}),call("quoted",Args{call("get",Args{v6250,number("0"),},""),},"")}),txt(")) return ")}),call("get",Args{v6551,number("0"),},"")}),txt(";")});
p1=call("get",Args{v6551,number("1"),},"");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
return array_value(Args{binary("+",Args{v6096,txt("throw Failure(\"unmatched variant\");}())")}),call("expect",Args{p0,p1,txt("}"),},""),});
}
return V();});
static Register entry6838("atom",4,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v6864=call("token",Args{p0,p1,},"");
V v6888=call("get",Args{v6864,number("0"),},"");
p1=call("get",Args{v6864,number("1"),},"");
if (truth(binary("==",Args{v6888,txt("")})))
{
throw Failure(render(txt("expected expression")));
}
V v6976=call("std.text.slice",Args{v6888,number("0"),number("1"),},"");
if (truth(binary("==",Args{v6976,txt("\"")})))
{
return array_value(Args{binary("+",Args{binary("+",Args{txt("txt("),v6888}),txt(")")}),p1,});
}
if (truth(call("digit",Args{v6976,},"")))
{
return array_value(Args{binary("+",Args{binary("+",Args{txt("number("),call("quoted",Args{v6888,},"")}),txt(")")}),p1,});
}
if (truth(binary("==",Args{v6888,txt("true")})))
{
return array_value(Args{txt("V(true)"),p1,});
}
if (truth(binary("==",Args{v6888,txt("false")})))
{
return array_value(Args{txt("V(false)"),p1,});
}
if (truth(binary("==",Args{v6888,txt("-")})))
{
V v7239=call("expression",Args{p0,p1,p2,number("4"),binary("+",Args{p3,number("1")}),},"");
return array_value(Args{binary("+",Args{binary("+",Args{txt("binary(\"-\",Args{V(),"),call("get",Args{v7239,number("0"),},"")}),txt("})")}),call("get",Args{v7239,number("1"),},""),});
}
if (truth(binary("==",Args{v6888,txt("(")})))
{
V v7370=call("expression",Args{p0,p1,p2,number("1"),binary("+",Args{p3,number("1")}),},"");
return array_value(Args{call("get",Args{v7370,number("0"),},""),call("expect",Args{p0,call("get",Args{v7370,number("1"),},""),txt(")"),},""),});
}
if (truth(binary("==",Args{v6888,txt("[")})))
{
V v7485=call("args",Args{p0,p1,p2,txt("]"),p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{txt("array_value(Args{"),call("get",Args{v7485,number("0"),},"")}),txt("})")}),call("get",Args{v7485,number("1"),},""),});
}
if (truth(binary("==",Args{v6888,txt("fn")})))
{
return call("closure_expr",Args{p0,p1,p2,p3,},"");
}
if (truth(binary("==",Args{v6888,txt("try")})))
{
return call("attempt",Args{p0,p1,p2,p3,},"");
}
if (truth(binary("==",Args{v6888,txt("match")})))
{
return call("match_expr",Args{p0,p1,p2,p3,},"");
}
if (truth(call("std.map.has",Args{p2,v6888,},"")))
{
return array_value(Args{call("get",Args{p2,v6888,},""),p1,});
}
if (truth(binary("==",Args{v6888,txt("worker")})))
{
V v7833=call("token",Args{p0,call("expect",Args{p0,p1,txt("."),},""),},"");
p1=call("get",Args{v7833,number("1"),},"");
if (truth(binary("==",Args{call("get",Args{v7833,number("0"),},""),txt("wait")})))
{
v6888=txt("await");
}
else
{
if (truth(binary("!=",Args{call("get",Args{v7833,number("0"),},""),txt("submit")})))
{
throw Failure(render(txt("unknown worker operation")));
}
v6888=txt("async");
}
}
if (truth(binary("==",Args{v6888,txt("async")})))
{
V v8092=call("braced",Args{p0,p1,p2,p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{txt("submit([=](){return "),call("get",Args{v8092,number("0"),},"")}),txt(";})")}),call("get",Args{v8092,number("1"),},""),});
}
if (truth(binary("==",Args{v6888,txt("await")})))
{
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("{")})))
{
V v8261=call("braced",Args{p0,p1,p2,p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{txt("wait_task("),call("get",Args{v8261,number("0"),},"")}),txt(")")}),call("get",Args{v8261,number("1"),},""),});
}
}
V v8363=call("qualified",Args{p0,p1,call("name",Args{v6888,},""),},"");
V v8400=call("get",Args{v8363,number("0"),},"");
p1=call("get",Args{v8363,number("1"),},"");
V v8444=txt("");
V v8463=number("0");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("(")})))
{
V v8510=call("args",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,txt(")"),p3,},"");
v8444=call("get",Args{v8510,number("0"),},"");
v8463=call("get",Args{v8510,number("2"),},"");
p1=call("get",Args{v8510,number("1"),},"");
}
else
{
if (truth(binary("==",Args{call("std.text.contains",Args{v8400,txt("."),},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("unknown local "),v8400})));
}
}
v8400=call("resolve",Args{p2,v8400,v8463,},"");
return array_value(Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("call("),call("quoted",Args{v8400,},"")}),txt(",Args{")}),v8444}),txt("},")}),call("quoted",Args{call("get",Args{p2,txt("@module"),},""),},"")}),txt(")")}),p1,});
}
return V();});
static Register entry8839("expression",5,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
if (truth(binary(">",Args{p4,number("64")})))
{
throw Failure(render(txt("expression too deep")));
}
V v8922=call("atom",Args{p0,p1,p2,p4,},"");
V v8953=call("get",Args{v8922,number("0"),},"");
p1=call("get",Args{v8922,number("1"),},"");
while (truth(V(true)))
{
V v9023=call("token",Args{p0,p1,},"");
V v9051=call("get",Args{v9023,number("0"),},"");
if (truth(binary("==",Args{v9051,txt("[")})))
{
V v9105=call("expression",Args{p0,call("get",Args{v9023,number("1"),},""),p2,number("1"),binary("+",Args{p4,number("1")}),},"");
v8953=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("index_value(Args{"),v8953}),txt(",")}),call("get",Args{v9105,number("0"),},"")}),txt("})")});
p1=call("expect",Args{p0,call("get",Args{v9105,number("1"),},""),txt("]"),},"");
continue;
}
if (truth(binary("==",Args{v9051,txt(".")})))
{
V v9319=call("token",Args{p0,call("get",Args{v9023,number("1"),},""),},"");
V v9361=call("name",Args{call("get",Args{v9319,number("0"),},""),},"");
p1=call("get",Args{v9319,number("1"),},"");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("(")})))
{
V v9465=call("args",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,txt(")"),p4,},"");
v8953=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("method("),call("quoted",Args{v9361,},"")}),txt(",Args{")}),v8953}),txt(",")}),call("get",Args{v9465,number("0"),},"")}),txt("})")});
p1=call("get",Args{v9465,number("1"),},"");
}
else
{
v8953=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("field("),v8953}),txt(",")}),call("quoted",Args{v9361,},"")}),txt(")")});
}
continue;
}
if (truth(binary("==",Args{v9051,txt("(")})))
{
V v9740=call("args",Args{p0,call("get",Args{v9023,number("1"),},""),p2,txt(")"),p4,},"");
v8953=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("invoke("),v8953}),txt(",Args{")}),call("get",Args{v9740,number("0"),},"")}),txt("})")});
p1=call("get",Args{v9740,number("1"),},"");
continue;
}
V v9896=call("priority",Args{v9051,},"");
if (truth(binary("<",Args{v9896,p3})))
{
break;
}
V v9954=call("expression",Args{p0,call("get",Args{v9023,number("1"),},""),p2,binary("+",Args{v9896,number("1")}),binary("+",Args{p4,number("1")}),},"");
v8953=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("binary("),call("quoted",Args{v9051,},"")}),txt(",Args{")}),v8953}),txt(",")}),call("get",Args{v9954,number("0"),},"")}),txt("})")});
p1=call("get",Args{v9954,number("1"),},"");
}
return array_value(Args{v8953,p1,});
}
return V();});
static Register entry10126("guard",2,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);
{
if (truth(binary("==",Args{p0,txt("")})))
{
return p1;
}
return binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("checked("),call("quoted",Args{p0,},"")}),txt(",")}),p1}),txt(")")});
}
return V();});
static Register entry10234("branch",5,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
if (truth(binary(">",Args{p3,number("48")})))
{
throw Failure(render(txt("branch depth")));
}
V v10318=call("expression",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("if (truth("),call("get",Args{v10318,number("0"),},"")}),txt("))")}));
p1=call("statements",Args{p0,call("expect",Args{p0,call("get",Args{v10318,number("1"),},""),txt(")"),},""),p2,binary("+",Args{p3,number("1")}),p4,call("map",Args{},""),},"");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("else")})))
{
p1=call("expect",Args{p0,p1,txt("else"),},"");
output(txt("else"));
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("if")})))
{
return call("branch",Args{p0,call("expect",Args{p0,p1,txt("if"),},""),p2,binary("+",Args{p3,number("1")}),p4,},"");
}
return call("statements",Args{p0,p1,p2,binary("+",Args{p3,number("1")}),p4,call("map",Args{},""),},"");
}
return p1;
}
return V();});
static Register entry10730("statements",6,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);V p5=av.at(5);
{
if (truth(binary(">",Args{p3,number("48")})))
{
throw Failure(render(txt("block depth")));
}
p1=call("expect",Args{p0,p1,txt("{"),},"");
output(txt("{"));
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
V v10895=call("token",Args{p0,p1,},"");
V v10923=call("get",Args{v10895,number("0"),},"");
p1=call("get",Args{v10895,number("1"),},"");
if (truth(binary("==",Args{v10923,txt("if")})))
{
p1=call("branch",Args{p0,p1,p2,p3,p4,},"");
continue;
}
if (truth(binary("==",Args{v10923,txt("while")})))
{
V v11101=call("expression",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("while (truth("),call("get",Args{v11101,number("0"),},"")}),txt("))")}));
p1=call("statements",Args{p0,call("expect",Args{p0,call("get",Args{v11101,number("1"),},""),txt(")"),},""),p2,binary("+",Args{p3,number("1")}),V(true),call("map",Args{},""),},"");
continue;
}
if (truth(binary("==",Args{v10923,txt("break")})))
{
if (truth(binary("==",Args{p4,V(false)})))
{
throw Failure(render(txt("break outside loop")));
}
output(txt("break;"));
}
else
if (truth(binary("==",Args{v10923,txt("continue")})))
{
if (truth(binary("==",Args{p4,V(false)})))
{
throw Failure(render(txt("continue outside loop")));
}
output(txt("continue;"));
}
else
if (truth(binary("==",Args{v10923,txt("print")})))
{
V v11611=call("expression",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("output("),call("get",Args{v11611,number("0"),},"")}),txt(");")}));
p1=call("expect",Args{p0,call("get",Args{v11611,number("1"),},""),txt(")"),},"");
}
else
if (truth(binary("==",Args{v10923,txt("return")})))
{
V v11796=call("expression",Args{p0,p1,p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("return "),call("guard",Args{call("get",Args{p2,txt("@result"),},""),call("get",Args{v11796,number("0"),},""),},"")}),txt(";")}));
p1=call("get",Args{v11796,number("1"),},"");
}
else
if (truth(binary("==",Args{v10923,txt("throw")})))
{
V v11977=call("expression",Args{p0,p1,p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("throw Failure(render("),call("get",Args{v11977,number("0"),},"")}),txt("));")}));
p1=call("get",Args{v11977,number("1"),},"");
}
else
if (truth(binary("==",Args{v10923,txt("let")})))
{
V v12146=call("token",Args{p0,p1,},"");
V v12180=call("name",Args{call("get",Args{v12146,number("0"),},""),},"");
if (truth(call("std.map.has",Args{p5,v12180,},"")))
{
throw Failure(render(binary("+",Args{txt("duplicate local "),v12180})));
}
V v12294=call("annotation",Args{p0,call("get",Args{v12146,number("1"),},""),txt(":"),},"");
V v12345=call("expression",Args{p0,call("expect",Args{p0,call("get",Args{v12294,number("1"),},""),txt("="),},""),p2,number("1"),number("0"),},"");
V v12414=binary("+",Args{txt("v"),call("str",Args{p1,},"")});
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("V "),v12414}),txt("=")}),call("guard",Args{call("get",Args{v12294,number("0"),},""),call("get",Args{v12345,number("0"),},""),},"")}),txt(";")}));
p2=call("put",Args{p2,v12180,v12414,},"");
p5=call("put",Args{p5,v12180,V(true),},"");
p1=call("get",Args{v12345,number("1"),},"");
}
else
{
if (truth(binary("==",Args{call("std.map.has",Args{p2,v10923,},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("unknown assignment "),v10923})));
}
V v12715=call("expression",Args{p0,call("expect",Args{p0,p1,txt("="),},""),p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{binary("+",Args{call("get",Args{p2,v10923,},""),txt("=")}),call("get",Args{v12715,number("0"),},"")}),txt(";")}));
p1=call("get",Args{v12715,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt(";"),},"");
}
output(txt("}"));
return call("expect",Args{p0,p1,txt("}"),},"");
}
return V();});
static Register entry13008("builtins",0,[](const Args& av)->V{
{
V v13029=call("map",Args{},"");
v13029=call("put",Args{v13029,txt("std.text.trim"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.text.lower"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.text.upper"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.text.contains"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.text.starts_with"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.text.ends_with"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.text.replace"),number("3"),},"");
v13029=call("put",Args{v13029,txt("std.text.split"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.text.join"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.text.slice"),number("3"),},"");
v13029=call("put",Args{v13029,txt("std.text.len"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.math.abs"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.math.sqrt"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.math.floor"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.math.ceil"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.math.round"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.math.min"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.math.max"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.math.pow"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.math.dot"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.tensor.matmul"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.tensor.transpose"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.tensor.shape"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.ai.softmax"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.ai.cross_entropy"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.ai.grad"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.ai.dense"),number("3"),},"");
v13029=call("put",Args{v13029,txt("std.ai.mse_gradient"),number("3"),},"");
v13029=call("put",Args{v13029,txt("std.data.column"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.math.multiply"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.math.sigmoid"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.array.len"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.array.append"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.array.get"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.array.slice"),number("3"),},"");
v13029=call("put",Args{v13029,txt("std.array.reverse"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.array.sum"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.map.empty"),number("0"),},"");
v13029=call("put",Args{v13029,txt("std.map.put"),number("3"),},"");
v13029=call("put",Args{v13029,txt("std.map.get"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.map.has"),number("2"),},"");
v13029=call("put",Args{v13029,txt("std.map.keys"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.map.values"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.map.len"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.json.parse"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.json.stringify"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.json.is_null"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.convert.int"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.convert.float"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.convert.string"),number("1"),},"");
v13029=call("put",Args{v13029,txt("map"),number("0"),},"");
v13029=call("put",Args{v13029,txt("put"),number("3"),},"");
v13029=call("put",Args{v13029,txt("get"),number("2"),},"");
v13029=call("put",Args{v13029,txt("len"),number("1"),},"");
v13029=call("put",Args{v13029,txt("append"),number("2"),},"");
v13029=call("put",Args{v13029,txt("json_parse"),number("1"),},"");
v13029=call("put",Args{v13029,txt("json_stringify"),number("1"),},"");
v13029=call("put",Args{v13029,txt("dot"),number("2"),},"");
v13029=call("put",Args{v13029,txt("sigmoid"),number("1"),},"");
v13029=call("put",Args{v13029,txt("input"),number("0"),},"");
v13029=call("put",Args{v13029,txt("str"),number("1"),},"");
v13029=call("put",Args{v13029,txt("std.map.link"),number("3"),},"");
v13029=call("put",Args{v13029,txt("std.gc.collect"),number("0"),},"");
v13029=call("put",Args{v13029,txt("std.gc.reclaimed"),number("0"),},"");
v13029=call("put",Args{v13029,txt("std.source.read"),number("1"),},"");
v13029=call("put",Args{v13029,txt("await"),number("1"),},"");
return v13029;
}
return V();});
static Register entry15693("skip_body",2,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);
{
p1=call("expect",Args{p0,p1,txt("{"),},"");
V v15741=number("1");
while (truth(binary(">",Args{v15741,number("0")})))
{
V v15784=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v15784,number("0"),},""),txt("")})))
{
throw Failure(render(txt("unfinished body")));
}
if (truth(binary("==",Args{call("get",Args{v15784,number("0"),},""),txt("{")})))
{
v15741=binary("+",Args{v15741,number("1")});
}
if (truth(binary("==",Args{call("get",Args{v15784,number("0"),},""),txt("}")})))
{
v15741=binary("-",Args{v15741,number("1")});
}
p1=call("get",Args{v15784,number("1"),},"");
}
return p1;
}
return V();});
static Register entry16000("scan",4,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("")})))
{
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
break;
}
V v16104=call("token",Args{p0,p1,},"");
V v16133=call("get",Args{v16104,number("0"),},"");
V v16163=call("token",Args{p0,call("get",Args{v16104,number("1"),},""),},"");
V v16200=binary("+",Args{p2,call("name",Args{call("get",Args{v16163,number("0"),},""),},"")});
p1=call("generic",Args{p0,call("get",Args{v16163,number("1"),},""),},"");
if (truth(binary("==",Args{v16133,txt("module")})))
{
if (truth(binary("!=",Args{p2,txt("")})))
{
throw Failure(render(txt("nested module")));
}
V v16361=call("scan",Args{p0,call("expect",Args{p0,p1,txt("{"),},""),binary("+",Args{v16200,txt(".")}),p3,},"");
p3=call("get",Args{v16361,number("0"),},"");
p1=call("expect",Args{p0,call("get",Args{v16361,number("1"),},""),txt("}"),},"");
continue;
}
if (truth(call("std.map.has",Args{p3,v16200,},"")))
{
throw Failure(render(binary("+",Args{txt("duplicate function or type "),v16200})));
}
if (truth(binary("==",Args{v16133,txt("fn")})))
{
p1=call("expect",Args{p0,p1,txt("("),},"");
V v16669=number("0");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v16767=call("token",Args{p0,p1,},"");
v16669=binary("+",Args{v16669,number("1")});
p1=call("get",Args{call("annotation",Args{p0,call("get",Args{v16767,number("1"),},""),txt(":"),},""),number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
p1=call("get",Args{call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},""),number("1"),},"");
p3=call("put",Args{p3,v16200,v16669,},"");
if (truth(binary("==",Args{v16200,txt("main")})))
{
if (truth(binary("!=",Args{v16669,number("0")})))
{
throw Failure(render(txt("main requires zero parameters")));
}
}
}
else
{
p3=call("put",Args{p3,v16200,binary("-",Args{V(),number("1")}),},"");
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("{")})))
{
V v17321=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v17321,number("0"),},""),txt("")})))
{
throw Failure(render(txt("expected type body")));
}
p1=call("get",Args{v17321,number("1"),},"");
}
}
p1=call("skip_body",Args{p0,p1,},"");
}
return array_value(Args{p3,p1,});
}
return V();});
static Register entry17521("resolve",3,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
V v17550=call("get",Args{p0,txt("@signatures"),},"");
V v17588=binary("+",Args{call("get",Args{p0,txt("@module"),},""),p1});
if (truth(call("std.map.has",Args{v17550,v17588,},"")))
{
p1=v17588;
}
if (truth(binary("==",Args{call("std.map.has",Args{v17550,p1,},""),V(false)})))
{
V v17720=call("get",Args{call("std.text.split",Args{p1,txt("."),},""),number("0"),},"");
if (truth(call("std.map.has",Args{v17550,v17720,},"")))
{
if (truth(binary("==",Args{call("get",Args{v17550,v17720,},""),binary("-",Args{V(),number("1")})})))
{
return p1;
}
}
throw Failure(render(binary("+",Args{txt("unknown function "),p1})));
}
V v17918=call("get",Args{v17550,p1,},"");
if (truth(binary(">=",Args{v17918,number("0")})))
{
if (truth(binary("!=",Args{v17918,p2})))
{
throw Failure(render(binary("+",Args{txt("wrong argument count for "),p1})));
}
}
return p1;
}
return V();});
static Register entry18052("function",5,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
V v18095=call("token",Args{p0,p1,},"");
V v18118=call("name",Args{call("get",Args{v18095,number("0"),},""),},"");
V v18145=binary("+",Args{p2,v18118});
V v18167=txt("");
V v18186=call("put",Args{call("put",Args{call("map",Args{},""),txt("@module"),p2,},""),txt("@signatures"),p4,},"");
V v18252=call("map",Args{},"");
V v18273=number("0");
if (truth(binary("!=",Args{p3,txt("")})))
{
v18145=binary("+",Args{binary("+",Args{p3,txt(".")}),v18118});
v18273=number("1");
v18167=txt("V receiver=av.at(0);");
v18186=call("put",Args{v18186,txt("self"),txt("receiver"),},"");
v18252=call("put",Args{v18252,txt("self"),V(true),},"");
}
V v18468=binary("+",Args{txt("entry"),call("str",Args{p1,},"")});
p1=call("expect",Args{p0,call("generic",Args{p0,call("get",Args{v18095,number("1"),},""),},""),txt("("),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v18597=call("token",Args{p0,p1,},"");
V v18627=call("name",Args{call("get",Args{v18597,number("0"),},""),},"");
if (truth(call("std.map.has",Args{v18252,v18627,},"")))
{
throw Failure(render(txt("duplicate parameter")));
}
V v18744=call("annotation",Args{p0,call("get",Args{v18597,number("1"),},""),txt(":"),},"");
V v18791=binary("+",Args{txt("p"),call("str",Args{v18273,},"")});
v18167=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{v18167,txt("V ")}),v18791}),txt("=")}),call("guard",Args{call("get",Args{v18744,number("0"),},""),binary("+",Args{binary("+",Args{txt("av.at("),call("str",Args{v18273,},"")}),txt(")")}),},"")}),txt(";")});
v18186=call("put",Args{v18186,v18627,v18791,},"");
v18252=call("put",Args{v18252,v18627,V(true),},"");
v18273=binary("+",Args{v18273,number("1")});
p1=call("get",Args{v18744,number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
V v19111=call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},"");
v18186=call("put",Args{v18186,txt("@result"),call("get",Args{v19111,number("0"),},""),},"");
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("static Register "),v18468}),txt("(")}),call("quoted",Args{v18145,},"")}),txt(",")}),call("str",Args{v18273,},"")}),txt(",[](const Args& av)->V{")}),v18167}));
p1=call("statements",Args{p0,call("get",Args{v19111,number("1"),},""),v18186,number("0"),V(false),v18252,},"");
output(txt("return V();});"));
return p1;
}
return V();});
static Register entry19394("record",5,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
V v19434=call("token",Args{p0,p1,},"");
V v19457=binary("+",Args{p3,call("name",Args{call("get",Args{v19434,number("0"),},""),},"")});
V v19495=call("str",Args{p1,},"");
p1=call("generic",Args{p0,call("get",Args{v19434,number("1"),},""),},"");
V v19543=txt("");
V v19562=txt("");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("extends")})))
{
V v19620=call("token",Args{p0,call("expect",Args{p0,p1,txt("extends"),},""),},"");
v19543=binary("+",Args{p3,call("name",Args{call("get",Args{v19620,number("0"),},""),},"")});
p1=call("get",Args{v19620,number("1"),},"");
}
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("implements")})))
{
V v19765=call("token",Args{p0,call("expect",Args{p0,p1,txt("implements"),},""),},"");
v19562=binary("+",Args{p3,call("name",Args{call("get",Args{v19765,number("0"),},""),},"")});
p1=call("get",Args{v19765,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt("{"),},"");
V v19900=txt("");
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
V v19952=call("token",Args{p0,p1,},"");
p1=call("get",Args{v19952,number("1"),},"");
if (truth(binary("==",Args{call("get",Args{v19952,number("0"),},""),txt("fn")})))
{
if (truth(binary("==",Args{p2,txt("interface")})))
{
V v20073=call("token",Args{p0,p1,},"");
v19900=binary("+",Args{binary("+",Args{v19900,call("quoted",Args{call("name",Args{call("get",Args{v20073,number("0"),},""),},""),},"")}),txt(",")});
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(";")})))
{
V v20220=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v20220,number("0"),},""),txt("")})))
{
throw Failure(render(txt("interface method")));
}
p1=call("get",Args{v20220,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt(";"),},"");
}
else
{
p1=call("function",Args{p0,p1,p3,v19457,p4,},"");
}
}
else
{
V v20507=call("name",Args{call("get",Args{v19952,number("0"),},""),},"");
if (truth(binary("==",Args{p2,txt("enum")})))
{
V v20581=txt("");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("(")})))
{
V v20654=call("token",Args{p0,call("expect",Args{p0,p1,txt("("),},""),},"");
p1=call("expect",Args{p0,call("get",Args{v20654,number("1"),},""),txt(")"),},"");
v20581=txt("\"value\"");
}
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("static Type variant"),call("str",Args{p1,},"")}),txt("(")}),call("quoted",Args{binary("+",Args{binary("+",Args{v19457,txt(".")}),v20507}),},"")}),txt(",\"\",\"\",{")}),v20581}),txt("});")}));
}
else
{
v19900=binary("+",Args{binary("+",Args{v19900,call("quoted",Args{v20507,},"")}),txt(",")});
p1=call("get",Args{call("annotation",Args{p0,p1,txt(":"),},""),number("1"),},"");
}
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
p1=call("expect",Args{p0,p1,txt(","),},"");
}
else
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt(";")})))
{
p1=call("expect",Args{p0,p1,txt(";"),},"");
}
else
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
throw Failure(render(txt("expected field separator")));
}
}
}
if (truth(binary("!=",Args{p2,txt("enum")})))
{
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("static Type type"),v19495}),txt("(")}),call("quoted",Args{v19457,},"")}),txt(",")}),call("quoted",Args{v19543,},"")}),txt(",")}),call("quoted",Args{v19562,},"")}),txt(",{")}),v19900}),txt("},")}),call("str",Args{binary("==",Args{p2,txt("interface")}),},"")}),txt(");")}));
}
return call("expect",Args{p0,p1,txt("}"),},"");
}
return V();});
static Register entry21449("declarations",4,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("")})))
{
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
break;
}
V v21561=call("token",Args{p0,p1,},"");
V v21589=call("get",Args{v21561,number("0"),},"");
p1=call("get",Args{v21561,number("1"),},"");
if (truth(binary("==",Args{v21589,txt("fn")})))
{
p1=call("function",Args{p0,p1,p2,txt(""),p3,},"");
}
else
if (truth(binary("==",Args{v21589,txt("module")})))
{
if (truth(binary("!=",Args{p2,txt("")})))
{
throw Failure(render(txt("nested module")));
}
V v21786=call("token",Args{p0,p1,},"");
p1=call("declarations",Args{p0,call("expect",Args{p0,call("get",Args{v21786,number("1"),},""),txt("{"),},""),binary("+",Args{call("name",Args{call("get",Args{v21786,number("0"),},""),},""),txt(".")}),p3,},"");
p1=call("expect",Args{p0,p1,txt("}"),},"");
}
else
{
if (truth(binary("==",Args{call("std.text.contains",Args{txt(" class struct interface enum "),binary("+",Args{binary("+",Args{txt(" "),v21589}),txt(" ")}),},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("unknown declaration "),v21589})));
}
p1=call("record",Args{p0,p1,v21589,p2,p3,},"");
}
}
return p1;
}
return V();});
static Register entry22131("expand",3,[](const Args& av)->V{V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
if (truth(binary(">",Args{p2,number("12")})))
{
throw Failure(render(txt("import depth")));
}
V v22208=number("0");
V v22221=txt("");
while (truth(binary("==",Args{call("peek",Args{p0,v22208,},""),txt("import")})))
{
V v22275=call("token",Args{p0,call("expect",Args{p0,v22208,txt("import"),},""),},"");
V v22323=call("get",Args{v22275,number("0"),},"");
if (truth(binary("!=",Args{call("std.text.slice",Args{v22323,number("0"),number("1"),},""),txt("\"")})))
{
throw Failure(render(txt("expected local import")));
}
V v22430=binary("+",Args{p1,call("std.text.slice",Args{v22323,number("1"),binary("-",Args{call("len",Args{v22323,},""),number("1")}),},"")});
V v22488=call("len",Args{v22430,},"");
while (truth(binary(">",Args{v22488,number("0")})))
{
if (truth(binary("==",Args{call("std.text.slice",Args{v22430,binary("-",Args{v22488,number("1")}),v22488,},""),txt("/")})))
{
break;
}
v22488=binary("-",Args{v22488,number("1")});
}
v22221=binary("+",Args{binary("+",Args{v22221,call("expand",Args{call("std.source.read",Args{v22430,},""),call("std.text.slice",Args{v22430,number("0"),v22488,},""),binary("+",Args{p2,number("1")}),},"")}),txt("\n")});
v22208=call("expect",Args{p0,call("get",Args{v22275,number("1"),},""),txt(";"),},"");
}
if (truth(binary("==",Args{v22208,number("0")})))
{
return p0;
}
return binary("+",Args{v22221,call("std.text.slice",Args{p0,v22208,call("len",Args{p0,},""),},"")});
}
return V();});
static Register entry22830("main",0,[](const Args& av)->V{
{
V v22847=call("expand",Args{call("input",Args{},""),txt(""),number("0"),},"");
output(txt("#include \"runtime.hpp\""));
V v22918=call("get",Args{call("scan",Args{v22847,number("0"),txt(""),call("builtins",Args{},""),},""),number("0"),},"");
V v22964=call("declarations",Args{v22847,number("0"),txt(""),v22918,},"");
if (truth(binary("!=",Args{call("peek",Args{v22847,v22964,},""),txt("")})))
{
throw Failure(render(txt("trailing input")));
}
}
return V();});
