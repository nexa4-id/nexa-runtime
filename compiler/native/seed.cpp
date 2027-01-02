#include "runtime.hpp"
static Register entry105("ch",2,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);
{
if (truth(binary(">=",Args{p1,call("len",Args{p0,},"")})))
{
return txt("");
}
return call("std.text.slice",Args{p0,p1,binary("+",Args{p1,number("1")}),},"");
}
return V();});
static Register entry192("member",2,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);
{
if (truth(binary("==",Args{p1,txt("")})))
{
return V(false);
}
return call("std.text.contains",Args{p0,p1,},"");
}
return V();});
static Register entry289("letter",1,[](const Args& av)->V{Bindings g("");V p0=av.at(0);
{
return call("member",Args{txt("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_"),p0,},"");
}
return V();});
static Register entry380("digit",1,[](const Args& av)->V{Bindings g("");V p0=av.at(0);
{
return call("member",Args{txt("0123456789"),p0,},"");
}
return V();});
static Register entry427("token",2,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);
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
static Register entry2404("peek",2,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);
{
return call("get",Args{call("token",Args{p0,p1,},""),number("0"),},"");
}
return V();});
static Register entry2447("expect",3,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
V v2471=call("token",Args{p0,p1,},"");
if (truth(binary("!=",Args{call("get",Args{v2471,number("0"),},""),p2})))
{
throw Failure(render(binary("+",Args{binary("+",Args{binary("+",Args{txt("expected "),p2}),txt(" near ")}),call("str",Args{p1,},"")})));
}
return call("get",Args{v2471,number("1"),},"");
}
return V();});
static Register entry2579("name",1,[](const Args& av)->V{Bindings g("");V p0=av.at(0);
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
static Register entry2955("priority",1,[](const Args& av)->V{Bindings g("");V p0=av.at(0);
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
static Register entry3247("quoted",1,[](const Args& av)->V{Bindings g("");V p0=av.at(0);
{
return binary("+",Args{binary("+",Args{txt("\""),p0}),txt("\"")});
}
return V();});
static Register entry3358("type_name",3,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
if (truth(binary(">",Args{p2,number("16")})))
{
throw Failure(render(txt("type nesting limit")));
}
V v3435=call("token",Args{p0,p1,},"");
V v3460=call("name",Args{call("get",Args{v3435,number("0"),},""),},"");
p1=call("get",Args{v3435,number("1"),},"");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("<")})))
{
p1=call("expect",Args{p0,p1,txt("<"),},"");
v3460=binary("+",Args{v3460,txt("<")});
while (truth(V(true)))
{
V v3605=call("type_name",Args{p0,p1,binary("+",Args{p2,number("1")}),},"");
v3460=binary("+",Args{v3460,call("get",Args{v3605,number("0"),},"")});
p1=call("get",Args{v3605,number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
v3460=binary("+",Args{v3460,txt(",")});
p1=call("expect",Args{p0,p1,txt(","),},"");
}
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt(">=")})))
{
p1=binary("-",Args{call("expect",Args{p0,p1,txt(">="),},""),number("1")});
}
else
{
p1=call("expect",Args{p0,p1,txt(">"),},"");
}
v3460=binary("+",Args{v3460,txt(">")});
}
return array_value(Args{v3460,p1,});
}
return V();});
static Register entry3925("parameters",2,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);
{
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("<")})))
{
return array_value(Args{txt(""),p1,});
}
p1=call("expect",Args{p0,p1,txt("<"),},"");
V v4012=call("map",Args{},"");
V v4032=txt("");
while (truth(V(true)))
{
V v4070=call("token",Args{p0,p1,},"");
V v4097=call("name",Args{call("get",Args{v4070,number("0"),},""),},"");
if (truth(call("std.map.has",Args{v4012,v4097,},"")))
{
throw Failure(render(binary("+",Args{txt("duplicate generic parameter "),v4097})));
}
v4012=call("put",Args{v4012,v4097,V(true),},"");
v4032=binary("+",Args{v4032,v4097});
p1=call("get",Args{v4070,number("1"),},"");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt(":")})))
{
V v4316=call("token",Args{p0,call("expect",Args{p0,p1,txt(":"),},""),},"");
V v4364=call("name",Args{call("get",Args{v4316,number("0"),},""),},"");
if (truth(binary("!=",Args{v4364,txt("number")})))
{
if (truth(binary("!=",Args{v4364,txt("scalar")})))
{
throw Failure(render(binary("+",Args{txt("invalid generic bound "),v4364})));
}
}
v4032=binary("+",Args{binary("+",Args{v4032,txt(":")}),v4364});
p1=call("get",Args{v4316,number("1"),},"");
}
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
v4032=binary("+",Args{v4032,txt(",")});
p1=call("expect",Args{p0,p1,txt(","),},"");
}
return array_value(Args{v4032,call("expect",Args{p0,p1,txt(">"),},""),});
}
return V();});
static Register entry4704("generic",2,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);
{
return call("get",Args{call("parameters",Args{p0,p1,},""),number("1"),},"");
}
return V();});
static Register entry4752("annotation",3,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),p2})))
{
return array_value(Args{txt(""),p1,});
}
return call("type_name",Args{p0,call("expect",Args{p0,p1,p2,},""),number("0"),},"");
}
return V();});
static Register entry4868("args",5,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
V v4900=number("0");
V v4913=txt("");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),p3})))
{
while (truth(V(true)))
{
V v4989=call("expression",Args{p0,p1,p2,number("1"),binary("+",Args{p4,number("1")}),},"");
v4913=binary("+",Args{binary("+",Args{v4913,call("get",Args{v4989,number("0"),},"")}),txt(",")});
v4900=binary("+",Args{v4900,number("1")});
p1=call("get",Args{v4989,number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
return array_value(Args{v4913,call("expect",Args{p0,p1,p3,},""),v4900,});
}
return V();});
static Register entry5231("qualified",3,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
while (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt(".")})))
{
V v5291=call("token",Args{p0,call("expect",Args{p0,p1,txt("."),},""),},"");
p2=binary("+",Args{binary("+",Args{p2,txt(".")}),call("name",Args{call("get",Args{v5291,number("0"),},""),},"")});
p1=call("get",Args{v5291,number("1"),},"");
}
return array_value(Args{p2,p1,});
}
return V();});
static Register entry5409("braced",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v5437=call("expression",Args{p0,call("expect",Args{p0,p1,txt("{"),},""),p2,number("1"),binary("+",Args{p3,number("1")}),},"");
return array_value(Args{call("get",Args{v5437,number("0"),},""),call("expect",Args{p0,call("get",Args{v5437,number("1"),},""),txt("}"),},""),});
}
return V();});
static Register entry5540("closure_expr",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v5574=call("std.map.keys",Args{p2,},"");
V v5607=txt("");
V v5628=call("map",Args{},"");
V v5649=number("0");
V v5662=number("0");
while (truth(binary("<",Args{v5649,call("len",Args{v5574,},"")})))
{
V v5710=call("get",Args{v5574,v5649,},"");
if (truth(binary("==",Args{call("std.text.slice",Args{v5710,number("0"),number("1"),},""),txt("@")})))
{
v5628=call("put",Args{v5628,v5710,call("get",Args{p2,v5710,},""),},"");
}
else
{
v5628=call("put",Args{v5628,v5710,binary("+",Args{binary("+",Args{txt("cap.at("),call("str",Args{v5662,},"")}),txt(")")}),},"");
v5662=binary("+",Args{v5662,number("1")});
v5607=binary("+",Args{binary("+",Args{v5607,call("get",Args{p2,v5710,},"")}),txt(",")});
}
v5649=binary("+",Args{v5649,number("1")});
}
p1=call("expect",Args{p0,p1,txt("("),},"");
V v6020=number("0");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v6090=call("token",Args{p0,p1,},"");
v5628=call("put",Args{v5628,call("name",Args{call("get",Args{v6090,number("0"),},""),},""),binary("+",Args{binary("+",Args{txt("av.at("),call("str",Args{v6020,},"")}),txt(")")}),},"");
v6020=binary("+",Args{v6020,number("1")});
p1=call("get",Args{call("annotation",Args{p0,call("get",Args{v6090,number("1"),},""),txt(":"),},""),number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
V v6341=call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},"");
V v6392=call("braced",Args{p0,call("get",Args{v6341,number("1"),},""),v5628,p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("closure(Args{"),v5607}),txt("},")}),call("str",Args{v6020,},"")}),txt(",[](const Args& cap,const Args& av){Bindings g(\"\");return ")}),call("guard",Args{call("get",Args{v6341,number("0"),},""),call("get",Args{v6392,number("0"),},""),},"")}),txt(";})")}),call("get",Args{v6392,number("1"),},""),});
}
return V();});
static Register entry6600("attempt",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v6629=call("braced",Args{p0,p1,p2,p3,},"");
if (truth(binary("!=",Args{call("peek",Args{p0,call("get",Args{v6629,number("1"),},""),},""),txt("catch")})))
{
return array_value(Args{binary("+",Args{binary("+",Args{txt("attempt([&](){return "),call("get",Args{v6629,number("0"),},"")}),txt(";})")}),call("get",Args{v6629,number("1"),},""),});
}
p1=call("expect",Args{p0,call("expect",Args{p0,call("get",Args{v6629,number("1"),},""),txt("catch"),},""),txt("("),},"");
V v6815=call("token",Args{p0,p1,},"");
V v6837=call("name",Args{call("get",Args{v6815,number("0"),},""),},"");
V v6865=binary("+",Args{txt("err"),call("str",Args{p1,},"")});
V v6893=call("braced",Args{p0,call("expect",Args{p0,call("get",Args{v6815,number("1"),},""),txt(")"),},""),call("put",Args{p2,v6837,v6865,},""),p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("([&]()->V{try{return "),call("get",Args{v6629,number("0"),},"")}),txt(";}catch(const std::exception& e){V ")}),v6865}),txt("=txt(e.what());return ")}),call("get",Args{v6893,number("0"),},"")}),txt(";}}())")}),call("get",Args{v6893,number("1"),},""),});
}
return V();});
static Register entry7098("match_expr",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v7130=call("expression",Args{p0,p1,p2,number("1"),binary("+",Args{p3,number("1")}),},"");
V v7173=binary("+",Args{txt("subject"),call("str",Args{p1,},"")});
V v7203=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("([&]()->V{V "),v7173}),txt("=")}),call("get",Args{v7130,number("0"),},"")}),txt(";")});
p1=call("expect",Args{p0,call("get",Args{v7130,number("1"),},""),txt("{"),},"");
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
V v7327=call("token",Args{p0,p1,},"");
V v7357=call("qualified",Args{p0,call("get",Args{v7327,number("1"),},""),call("name",Args{call("get",Args{v7327,number("0"),},""),},""),},"");
V v7419=p2;
p1=call("get",Args{v7357,number("1"),},"");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("(")})))
{
V v7498=call("token",Args{p0,call("expect",Args{p0,p1,txt("("),},""),},"");
v7419=call("put",Args{v7419,call("name",Args{call("get",Args{v7498,number("0"),},""),},""),binary("+",Args{binary("+",Args{txt("field("),v7173}),txt(",\"value\")")}),},"");
p1=call("expect",Args{p0,call("get",Args{v7498,number("1"),},""),txt(")"),},"");
}
V v7658=call("expression",Args{p0,call("expect",Args{p0,p1,txt("=>"),},""),v7419,number("1"),binary("+",Args{p3,number("1")}),},"");
v7203=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{v7203,txt("if (isa(")}),v7173}),txt(",")}),call("quoted",Args{call("get",Args{v7357,number("0"),},""),},"")}),txt(")) return ")}),call("get",Args{v7658,number("0"),},"")}),txt(";")});
p1=call("get",Args{v7658,number("1"),},"");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
return array_value(Args{binary("+",Args{v7203,txt("throw Failure(\"unmatched variant\");}())")}),call("expect",Args{p0,p1,txt("}"),},""),});
}
return V();});
static Register entry7945("atom",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v7971=call("token",Args{p0,p1,},"");
V v7995=call("get",Args{v7971,number("0"),},"");
p1=call("get",Args{v7971,number("1"),},"");
if (truth(binary("==",Args{v7995,txt("")})))
{
throw Failure(render(txt("expected expression")));
}
V v8083=call("std.text.slice",Args{v7995,number("0"),number("1"),},"");
if (truth(binary("==",Args{v8083,txt("\"")})))
{
return array_value(Args{binary("+",Args{binary("+",Args{txt("txt("),v7995}),txt(")")}),p1,});
}
if (truth(call("digit",Args{v8083,},"")))
{
return array_value(Args{binary("+",Args{binary("+",Args{txt("number("),call("quoted",Args{v7995,},"")}),txt(")")}),p1,});
}
if (truth(binary("==",Args{v7995,txt("true")})))
{
return array_value(Args{txt("V(true)"),p1,});
}
if (truth(binary("==",Args{v7995,txt("false")})))
{
return array_value(Args{txt("V(false)"),p1,});
}
if (truth(binary("==",Args{v7995,txt("-")})))
{
V v8346=call("expression",Args{p0,p1,p2,number("4"),binary("+",Args{p3,number("1")}),},"");
return array_value(Args{binary("+",Args{binary("+",Args{txt("binary(\"-\",Args{V(),"),call("get",Args{v8346,number("0"),},"")}),txt("})")}),call("get",Args{v8346,number("1"),},""),});
}
if (truth(binary("==",Args{v7995,txt("(")})))
{
V v8477=call("expression",Args{p0,p1,p2,number("1"),binary("+",Args{p3,number("1")}),},"");
return array_value(Args{call("get",Args{v8477,number("0"),},""),call("expect",Args{p0,call("get",Args{v8477,number("1"),},""),txt(")"),},""),});
}
if (truth(binary("==",Args{v7995,txt("[")})))
{
V v8592=call("args",Args{p0,p1,p2,txt("]"),p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{txt("array_value(Args{"),call("get",Args{v8592,number("0"),},"")}),txt("})")}),call("get",Args{v8592,number("1"),},""),});
}
if (truth(binary("==",Args{v7995,txt("fn")})))
{
return call("closure_expr",Args{p0,p1,p2,p3,},"");
}
if (truth(binary("==",Args{v7995,txt("try")})))
{
return call("attempt",Args{p0,p1,p2,p3,},"");
}
if (truth(binary("==",Args{v7995,txt("match")})))
{
return call("match_expr",Args{p0,p1,p2,p3,},"");
}
if (truth(call("std.map.has",Args{p2,v7995,},"")))
{
return array_value(Args{call("get",Args{p2,v7995,},""),p1,});
}
if (truth(binary("==",Args{v7995,txt("worker")})))
{
V v8940=call("token",Args{p0,call("expect",Args{p0,p1,txt("."),},""),},"");
p1=call("get",Args{v8940,number("1"),},"");
if (truth(binary("==",Args{call("get",Args{v8940,number("0"),},""),txt("wait")})))
{
v7995=txt("await");
}
else
{
if (truth(binary("!=",Args{call("get",Args{v8940,number("0"),},""),txt("submit")})))
{
throw Failure(render(txt("unknown worker operation")));
}
v7995=txt("async");
}
}
if (truth(binary("==",Args{v7995,txt("async")})))
{
V v9199=call("braced",Args{p0,p1,p2,p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{txt("submit([=](){return "),call("get",Args{v9199,number("0"),},"")}),txt(";})")}),call("get",Args{v9199,number("1"),},""),});
}
if (truth(binary("==",Args{v7995,txt("await")})))
{
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("{")})))
{
V v9368=call("braced",Args{p0,p1,p2,p3,},"");
return array_value(Args{binary("+",Args{binary("+",Args{txt("wait_task("),call("get",Args{v9368,number("0"),},"")}),txt(")")}),call("get",Args{v9368,number("1"),},""),});
}
}
V v9470=call("qualified",Args{p0,p1,call("name",Args{v7995,},""),},"");
V v9507=call("get",Args{v9470,number("0"),},"");
p1=call("get",Args{v9470,number("1"),},"");
V v9551=txt("");
V v9570=number("0");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("(")})))
{
V v9617=call("args",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,txt(")"),p3,},"");
v9551=call("get",Args{v9617,number("0"),},"");
v9570=call("get",Args{v9617,number("2"),},"");
p1=call("get",Args{v9617,number("1"),},"");
}
else
{
if (truth(binary("==",Args{call("std.text.contains",Args{v9507,txt("."),},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("unknown local "),v9507})));
}
}
v9507=call("resolve",Args{p2,v9507,v9570,},"");
return array_value(Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("call("),call("quoted",Args{v9507,},"")}),txt(",Args{")}),v9551}),txt("},")}),call("quoted",Args{call("get",Args{p2,txt("@module"),},""),},"")}),txt(")")}),p1,});
}
return V();});
static Register entry9946("expression",5,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
if (truth(binary(">",Args{p4,number("64")})))
{
throw Failure(render(txt("expression too deep")));
}
V v10029=call("atom",Args{p0,p1,p2,p4,},"");
V v10060=call("get",Args{v10029,number("0"),},"");
p1=call("get",Args{v10029,number("1"),},"");
while (truth(V(true)))
{
V v10130=call("token",Args{p0,p1,},"");
V v10158=call("get",Args{v10130,number("0"),},"");
if (truth(binary("==",Args{v10158,txt("[")})))
{
V v10212=call("expression",Args{p0,call("get",Args{v10130,number("1"),},""),p2,number("1"),binary("+",Args{p4,number("1")}),},"");
v10060=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("index_value(Args{"),v10060}),txt(",")}),call("get",Args{v10212,number("0"),},"")}),txt("})")});
p1=call("expect",Args{p0,call("get",Args{v10212,number("1"),},""),txt("]"),},"");
continue;
}
if (truth(binary("==",Args{v10158,txt(".")})))
{
V v10426=call("token",Args{p0,call("get",Args{v10130,number("1"),},""),},"");
V v10468=call("name",Args{call("get",Args{v10426,number("0"),},""),},"");
p1=call("get",Args{v10426,number("1"),},"");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("(")})))
{
V v10572=call("args",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,txt(")"),p4,},"");
v10060=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("method("),call("quoted",Args{v10468,},"")}),txt(",Args{")}),v10060}),txt(",")}),call("get",Args{v10572,number("0"),},"")}),txt("})")});
p1=call("get",Args{v10572,number("1"),},"");
}
else
{
v10060=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("field("),v10060}),txt(",")}),call("quoted",Args{v10468,},"")}),txt(")")});
}
continue;
}
if (truth(binary("==",Args{v10158,txt("(")})))
{
V v10847=call("args",Args{p0,call("get",Args{v10130,number("1"),},""),p2,txt(")"),p4,},"");
v10060=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("invoke("),v10060}),txt(",Args{")}),call("get",Args{v10847,number("0"),},"")}),txt("})")});
p1=call("get",Args{v10847,number("1"),},"");
continue;
}
V v11003=call("priority",Args{v10158,},"");
if (truth(binary("<",Args{v11003,p3})))
{
break;
}
V v11061=call("expression",Args{p0,call("get",Args{v10130,number("1"),},""),p2,binary("+",Args{v11003,number("1")}),binary("+",Args{p4,number("1")}),},"");
v10060=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("binary("),call("quoted",Args{v10158,},"")}),txt(",Args{")}),v10060}),txt(",")}),call("get",Args{v11061,number("0"),},"")}),txt("})")});
p1=call("get",Args{v11061,number("1"),},"");
}
return array_value(Args{v10060,p1,});
}
return V();});
static Register entry11233("guard",2,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);
{
if (truth(binary("==",Args{p0,txt("")})))
{
return p1;
}
return binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("g.verify("),call("quoted",Args{p0,},"")}),txt(",")}),p1}),txt(")")});
}
return V();});
static Register entry11342("branch",5,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
if (truth(binary(">",Args{p3,number("48")})))
{
throw Failure(render(txt("branch depth")));
}
V v11426=call("expression",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("if (truth("),call("get",Args{v11426,number("0"),},"")}),txt("))")}));
p1=call("statements",Args{p0,call("expect",Args{p0,call("get",Args{v11426,number("1"),},""),txt(")"),},""),p2,binary("+",Args{p3,number("1")}),p4,call("map",Args{},""),},"");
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
static Register entry11838("statements",6,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);V p5=av.at(5);
{
if (truth(binary(">",Args{p3,number("48")})))
{
throw Failure(render(txt("block depth")));
}
p1=call("expect",Args{p0,p1,txt("{"),},"");
output(txt("{"));
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
V v12003=call("token",Args{p0,p1,},"");
V v12031=call("get",Args{v12003,number("0"),},"");
p1=call("get",Args{v12003,number("1"),},"");
if (truth(binary("==",Args{v12031,txt("if")})))
{
p1=call("branch",Args{p0,p1,p2,p3,p4,},"");
continue;
}
if (truth(binary("==",Args{v12031,txt("while")})))
{
V v12209=call("expression",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("while (truth("),call("get",Args{v12209,number("0"),},"")}),txt("))")}));
p1=call("statements",Args{p0,call("expect",Args{p0,call("get",Args{v12209,number("1"),},""),txt(")"),},""),p2,binary("+",Args{p3,number("1")}),V(true),call("map",Args{},""),},"");
continue;
}
if (truth(binary("==",Args{v12031,txt("break")})))
{
if (truth(binary("==",Args{p4,V(false)})))
{
throw Failure(render(txt("break outside loop")));
}
output(txt("break;"));
}
else
if (truth(binary("==",Args{v12031,txt("continue")})))
{
if (truth(binary("==",Args{p4,V(false)})))
{
throw Failure(render(txt("continue outside loop")));
}
output(txt("continue;"));
}
else
if (truth(binary("==",Args{v12031,txt("print")})))
{
V v12719=call("expression",Args{p0,call("expect",Args{p0,p1,txt("("),},""),p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("output("),call("get",Args{v12719,number("0"),},"")}),txt(");")}));
p1=call("expect",Args{p0,call("get",Args{v12719,number("1"),},""),txt(")"),},"");
}
else
if (truth(binary("==",Args{v12031,txt("return")})))
{
V v12904=call("expression",Args{p0,p1,p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("return "),call("guard",Args{call("get",Args{p2,txt("@result"),},""),call("get",Args{v12904,number("0"),},""),},"")}),txt(";")}));
p1=call("get",Args{v12904,number("1"),},"");
}
else
if (truth(binary("==",Args{v12031,txt("throw")})))
{
V v13085=call("expression",Args{p0,p1,p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{txt("throw Failure(render("),call("get",Args{v13085,number("0"),},"")}),txt("));")}));
p1=call("get",Args{v13085,number("1"),},"");
}
else
if (truth(binary("==",Args{v12031,txt("let")})))
{
V v13254=call("token",Args{p0,p1,},"");
V v13288=call("name",Args{call("get",Args{v13254,number("0"),},""),},"");
if (truth(call("std.map.has",Args{p5,v13288,},"")))
{
throw Failure(render(binary("+",Args{txt("duplicate local "),v13288})));
}
V v13402=call("annotation",Args{p0,call("get",Args{v13254,number("1"),},""),txt(":"),},"");
V v13453=call("expression",Args{p0,call("expect",Args{p0,call("get",Args{v13402,number("1"),},""),txt("="),},""),p2,number("1"),number("0"),},"");
V v13522=binary("+",Args{txt("v"),call("str",Args{p1,},"")});
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("V "),v13522}),txt("=")}),call("guard",Args{call("get",Args{v13402,number("0"),},""),call("get",Args{v13453,number("0"),},""),},"")}),txt(";")}));
p2=call("put",Args{p2,v13288,v13522,},"");
p5=call("put",Args{p5,v13288,V(true),},"");
p1=call("get",Args{v13453,number("1"),},"");
}
else
{
if (truth(binary("==",Args{call("std.map.has",Args{p2,v12031,},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("unknown assignment "),v12031})));
}
V v13823=call("expression",Args{p0,call("expect",Args{p0,p1,txt("="),},""),p2,number("1"),number("0"),},"");
output(binary("+",Args{binary("+",Args{binary("+",Args{call("get",Args{p2,v12031,},""),txt("=")}),call("get",Args{v13823,number("0"),},"")}),txt(";")}));
p1=call("get",Args{v13823,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt(";"),},"");
}
output(txt("}"));
return call("expect",Args{p0,p1,txt("}"),},"");
}
return V();});
static Register entry14116("builtins",0,[](const Args& av)->V{Bindings g("");
{
V v14137=call("map",Args{},"");
v14137=call("put",Args{v14137,txt("std.text.trim"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.text.lower"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.text.upper"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.text.contains"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.text.starts_with"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.text.ends_with"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.text.replace"),number("3"),},"");
v14137=call("put",Args{v14137,txt("std.text.split"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.text.utf8"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.text.join"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.text.slice"),number("3"),},"");
v14137=call("put",Args{v14137,txt("std.text.len"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.math.abs"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.math.sqrt"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.math.floor"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.math.ceil"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.math.round"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.math.min"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.math.max"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.math.pow"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.math.dot"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.tensor.matmul"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.tensor.dense_relu"),number("3"),},"");
v14137=call("put",Args{v14137,txt("std.tensor.transpose"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.tensor.shape"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.ai.softmax"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.ai.cross_entropy"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.ai.grad"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.ai.dense"),number("3"),},"");
v14137=call("put",Args{v14137,txt("std.ai.mse_gradient"),number("3"),},"");
v14137=call("put",Args{v14137,txt("std.data.column"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.math.multiply"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.math.sigmoid"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.array.len"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.array.append"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.array.get"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.array.slice"),number("3"),},"");
v14137=call("put",Args{v14137,txt("std.array.reverse"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.array.sum"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.map.empty"),number("0"),},"");
v14137=call("put",Args{v14137,txt("std.map.put"),number("3"),},"");
v14137=call("put",Args{v14137,txt("std.map.get"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.map.has"),number("2"),},"");
v14137=call("put",Args{v14137,txt("std.map.keys"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.map.values"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.map.len"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.json.parse"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.json.stringify"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.json.is_null"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.convert.int"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.convert.float"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.convert.string"),number("1"),},"");
v14137=call("put",Args{v14137,txt("map"),number("0"),},"");
v14137=call("put",Args{v14137,txt("put"),number("3"),},"");
v14137=call("put",Args{v14137,txt("get"),number("2"),},"");
v14137=call("put",Args{v14137,txt("len"),number("1"),},"");
v14137=call("put",Args{v14137,txt("append"),number("2"),},"");
v14137=call("put",Args{v14137,txt("json_parse"),number("1"),},"");
v14137=call("put",Args{v14137,txt("json_stringify"),number("1"),},"");
v14137=call("put",Args{v14137,txt("dot"),number("2"),},"");
v14137=call("put",Args{v14137,txt("sigmoid"),number("1"),},"");
v14137=call("put",Args{v14137,txt("input"),number("0"),},"");
v14137=call("put",Args{v14137,txt("str"),number("1"),},"");
v14137=call("put",Args{v14137,txt("std.map.link"),number("3"),},"");
v14137=call("put",Args{v14137,txt("std.gc.collect"),number("0"),},"");
v14137=call("put",Args{v14137,txt("std.gc.reclaimed"),number("0"),},"");
v14137=call("put",Args{v14137,txt("std.source.read"),number("1"),},"");
v14137=call("put",Args{v14137,txt("await"),number("1"),},"");
return v14137;
}
return V();});
static Register entry16889("skip_body",2,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);
{
p1=call("expect",Args{p0,p1,txt("{"),},"");
V v16937=number("1");
while (truth(binary(">",Args{v16937,number("0")})))
{
V v16980=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v16980,number("0"),},""),txt("")})))
{
throw Failure(render(txt("unfinished body")));
}
if (truth(binary("==",Args{call("get",Args{v16980,number("0"),},""),txt("{")})))
{
v16937=binary("+",Args{v16937,number("1")});
}
if (truth(binary("==",Args{call("get",Args{v16980,number("0"),},""),txt("}")})))
{
v16937=binary("-",Args{v16937,number("1")});
}
p1=call("get",Args{v16980,number("1"),},"");
}
return p1;
}
return V();});
static Register entry17266("contract_info",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v17307=txt("");
V v17326=txt("");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("extends")})))
{
V v17381=call("token",Args{p0,call("expect",Args{p0,p1,txt("extends"),},""),},"");
v17307=binary("+",Args{p2,call("name",Args{call("get",Args{v17381,number("0"),},""),},"")});
p1=call("get",Args{v17381,number("1"),},"");
}
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("implements")})))
{
V v17524=call("token",Args{p0,call("expect",Args{p0,p1,txt("implements"),},""),},"");
v17326=binary("+",Args{p2,call("name",Args{call("get",Args{v17524,number("0"),},""),},"")});
p1=call("get",Args{v17524,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt("{"),},"");
V v17658=call("map",Args{},"");
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
V v17712=call("token",Args{p0,p1,},"");
p1=call("get",Args{v17712,number("1"),},"");
if (truth(binary("==",Args{call("get",Args{v17712,number("0"),},""),txt("")})))
{
throw Failure(render(txt("unfinished class")));
}
if (truth(binary("==",Args{call("get",Args{v17712,number("0"),},""),txt("fn")})))
{
V v17842=call("token",Args{p0,p1,},"");
V v17873=call("name",Args{call("get",Args{v17842,number("0"),},""),},"");
if (truth(call("std.map.has",Args{v17658,v17873,},"")))
{
throw Failure(render(binary("+",Args{txt("duplicate method "),v17873})));
}
p1=call("expect",Args{p0,call("generic",Args{p0,call("get",Args{v17842,number("1"),},""),},""),txt("("),},"");
V v18042=txt("(");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v18136=call("token",Args{p0,p1,},"");
V v18174=call("annotation",Args{p0,call("get",Args{v18136,number("1"),},""),txt(":"),},"");
v18042=binary("+",Args{binary("+",Args{v18042,call("get",Args{v18174,number("0"),},"")}),txt(",")});
p1=call("get",Args{v18174,number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
V v18415=call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},"");
v17658=call("put",Args{v17658,v17873,binary("+",Args{binary("+",Args{v18042,txt(")")}),call("get",Args{v18415,number("0"),},"")}),},"");
p1=call("get",Args{v18415,number("1"),},"");
if (truth(binary("==",Args{p3,txt("interface")})))
{
p1=call("expect",Args{p0,p1,txt(";"),},"");
}
else
{
p1=call("skip_body",Args{p0,p1,},"");
}
}
}
return array_value(Args{p3,v17307,v17326,v17658,});
}
return V();});
static Register entry18705("check_contracts",1,[](const Args& av)->V{Bindings g("");V p0=av.at(0);
{
V v18737=call("std.map.keys",Args{p0,},"");
V v18771=number("0");
while (truth(binary("<",Args{v18771,call("len",Args{v18737,},"")})))
{
V v18812=call("get",Args{v18737,v18771,},"");
v18771=binary("+",Args{v18771,number("1")});
if (truth(binary("==",Args{call("std.text.starts_with",Args{v18812,txt("@class:"),},""),V(false)})))
{
continue;
}
V v18922=v18812;
V v18947=call("map",Args{},"");
V v18971=call("map",Args{},"");
V v18997=call("map",Args{},"");
while (truth(binary("!=",Args{v18922,txt("")})))
{
if (truth(call("std.map.has",Args{v18947,v18922,},"")))
{
throw Failure(render(txt("inheritance cycle")));
}
v18947=call("put",Args{v18947,v18922,V(true),},"");
if (truth(binary("==",Args{call("std.map.has",Args{p0,v18922,},""),V(false)})))
{
throw Failure(render(txt("unknown base class")));
}
V v19247=call("get",Args{p0,v18922,},"");
if (truth(binary("!=",Args{call("get",Args{v19247,number("0"),},""),txt("class")})))
{
throw Failure(render(txt("invalid base class")));
}
V v19354=call("get",Args{v19247,number("3"),},"");
V v19394=call("std.map.keys",Args{v19354,},"");
V v19442=number("0");
while (truth(binary("<",Args{v19442,call("len",Args{v19394,},"")})))
{
V v19500=call("get",Args{v19394,v19442,},"");
if (truth(call("std.map.has",Args{v18971,v19500,},"")))
{
if (truth(binary("!=",Args{call("get",Args{v18971,v19500,},""),call("get",Args{v19354,v19500,},"")})))
{
throw Failure(render(binary("+",Args{txt("override signature mismatch "),v19500})));
}
}
v18971=call("put",Args{v18971,v19500,call("get",Args{v19354,v19500,},""),},"");
v19442=binary("+",Args{v19442,number("1")});
}
if (truth(binary("!=",Args{call("get",Args{v19247,number("2"),},""),txt("")})))
{
V v19828=binary("+",Args{txt("@interface:"),call("get",Args{v19247,number("2"),},"")});
if (truth(binary("==",Args{call("std.map.has",Args{p0,v19828,},""),V(false)})))
{
throw Failure(render(txt("unknown interface")));
}
V v19961=call("get",Args{call("get",Args{p0,v19828,},""),number("3"),},"");
V v20014=call("std.map.keys",Args{v19961,},"");
V v20062=number("0");
while (truth(binary("<",Args{v20062,call("len",Args{v20014,},"")})))
{
V v20127=call("get",Args{v20014,v20062,},"");
if (truth(call("std.map.has",Args{v18997,v20127,},"")))
{
if (truth(binary("!=",Args{call("get",Args{v18997,v20127,},""),call("get",Args{v19961,v20127,},"")})))
{
throw Failure(render(txt("conflicting interfaces")));
}
}
v18997=call("put",Args{v18997,v20127,call("get",Args{v19961,v20127,},""),},"");
v20062=binary("+",Args{v20062,number("1")});
}
}
v18922=txt("");
if (truth(binary("!=",Args{call("get",Args{v19247,number("1"),},""),txt("")})))
{
v18922=binary("+",Args{txt("@class:"),call("get",Args{v19247,number("1"),},"")});
}
}
V v20566=call("std.map.keys",Args{v18997,},"");
V v20608=number("0");
while (truth(binary("<",Args{v20608,call("len",Args{v20566,},"")})))
{
V v20658=call("get",Args{v20566,v20608,},"");
if (truth(binary("==",Args{call("std.map.has",Args{v18971,v20658,},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("missing method "),v20658})));
}
if (truth(binary("!=",Args{call("get",Args{v18971,v20658,},""),call("get",Args{v18997,v20658,},"")})))
{
throw Failure(render(binary("+",Args{txt("interface signature mismatch "),v20658})));
}
v20608=binary("+",Args{v20608,number("1")});
}
}
return number("0");
}
return V();});
static Register entry20920("scan",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("")})))
{
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
break;
}
V v21024=call("token",Args{p0,p1,},"");
V v21053=call("get",Args{v21024,number("0"),},"");
V v21083=call("token",Args{p0,call("get",Args{v21024,number("1"),},""),},"");
V v21120=binary("+",Args{p2,call("name",Args{call("get",Args{v21083,number("0"),},""),},"")});
p1=call("generic",Args{p0,call("get",Args{v21083,number("1"),},""),},"");
if (truth(binary("==",Args{v21053,txt("module")})))
{
if (truth(binary("!=",Args{p2,txt("")})))
{
throw Failure(render(txt("nested module")));
}
V v21281=call("scan",Args{p0,call("expect",Args{p0,p1,txt("{"),},""),binary("+",Args{v21120,txt(".")}),p3,},"");
p3=call("get",Args{v21281,number("0"),},"");
p1=call("expect",Args{p0,call("get",Args{v21281,number("1"),},""),txt("}"),},"");
continue;
}
if (truth(call("std.map.has",Args{p3,v21120,},"")))
{
throw Failure(render(binary("+",Args{txt("duplicate function or type "),v21120})));
}
if (truth(binary("==",Args{v21053,txt("fn")})))
{
p1=call("expect",Args{p0,p1,txt("("),},"");
V v21589=number("0");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v21687=call("token",Args{p0,p1,},"");
v21589=binary("+",Args{v21589,number("1")});
p1=call("get",Args{call("annotation",Args{p0,call("get",Args{v21687,number("1"),},""),txt(":"),},""),number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
p1=call("get",Args{call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},""),number("1"),},"");
p3=call("put",Args{p3,v21120,v21589,},"");
if (truth(binary("==",Args{v21120,txt("main")})))
{
if (truth(binary("!=",Args{v21589,number("0")})))
{
throw Failure(render(txt("main requires zero parameters")));
}
}
}
else
{
p3=call("put",Args{p3,v21120,binary("-",Args{V(),number("1")}),},"");
if (truth(binary("==",Args{v21053,txt("class")})))
{
p3=call("put",Args{p3,binary("+",Args{txt("@class:"),v21120}),call("contract_info",Args{p0,p1,p2,v21053,},""),},"");
}
if (truth(binary("==",Args{v21053,txt("interface")})))
{
p3=call("put",Args{p3,binary("+",Args{txt("@interface:"),v21120}),call("contract_info",Args{p0,p1,p2,v21053,},""),},"");
}
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("{")})))
{
V v22437=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v22437,number("0"),},""),txt("")})))
{
throw Failure(render(txt("expected type body")));
}
p1=call("get",Args{v22437,number("1"),},"");
}
}
p1=call("skip_body",Args{p0,p1,},"");
}
return array_value(Args{p3,p1,});
}
return V();});
static Register entry22637("resolve",3,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
V v22666=call("get",Args{p0,txt("@signatures"),},"");
V v22704=binary("+",Args{call("get",Args{p0,txt("@module"),},""),p1});
if (truth(call("std.map.has",Args{v22666,v22704,},"")))
{
p1=v22704;
}
if (truth(binary("==",Args{call("std.map.has",Args{v22666,p1,},""),V(false)})))
{
V v22836=call("get",Args{call("std.text.split",Args{p1,txt("."),},""),number("0"),},"");
if (truth(call("std.map.has",Args{v22666,v22836,},"")))
{
if (truth(binary("==",Args{call("get",Args{v22666,v22836,},""),binary("-",Args{V(),number("1")})})))
{
return p1;
}
}
throw Failure(render(binary("+",Args{txt("unknown function "),p1})));
}
V v23034=call("get",Args{v22666,p1,},"");
if (truth(binary(">=",Args{v23034,number("0")})))
{
if (truth(binary("!=",Args{v23034,p2})))
{
throw Failure(render(binary("+",Args{txt("wrong argument count for "),p1})));
}
}
return p1;
}
return V();});
static Register entry23168("function",5,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
V v23211=call("token",Args{p0,p1,},"");
V v23234=call("name",Args{call("get",Args{v23211,number("0"),},""),},"");
V v23261=binary("+",Args{p2,v23234});
V v23283=txt("");
V v23302=call("put",Args{call("put",Args{call("map",Args{},""),txt("@module"),p2,},""),txt("@signatures"),p4,},"");
V v23368=call("map",Args{},"");
V v23389=number("0");
if (truth(binary("!=",Args{p3,txt("")})))
{
v23261=binary("+",Args{binary("+",Args{p3,txt(".")}),v23234});
v23389=number("1");
v23283=txt("V receiver=av.at(0);");
v23302=call("put",Args{v23302,txt("self"),txt("receiver"),},"");
v23368=call("put",Args{v23368,txt("self"),V(true),},"");
}
V v23584=binary("+",Args{txt("entry"),call("str",Args{p1,},"")});
V v23614=call("get",Args{call("parameters",Args{p0,call("get",Args{v23211,number("1"),},""),},""),number("0"),},"");
v23283=binary("+",Args{binary("+",Args{binary("+",Args{txt("Bindings g("),call("quoted",Args{v23614,},"")}),txt(");")}),v23283});
p1=call("expect",Args{p0,call("generic",Args{p0,call("get",Args{v23211,number("1"),},""),},""),txt("("),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v23809=call("token",Args{p0,p1,},"");
V v23839=call("name",Args{call("get",Args{v23809,number("0"),},""),},"");
if (truth(call("std.map.has",Args{v23368,v23839,},"")))
{
throw Failure(render(txt("duplicate parameter")));
}
V v23956=call("annotation",Args{p0,call("get",Args{v23809,number("1"),},""),txt(":"),},"");
V v24003=binary("+",Args{txt("p"),call("str",Args{v23389,},"")});
v23283=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{v23283,txt("V ")}),v24003}),txt("=")}),call("guard",Args{call("get",Args{v23956,number("0"),},""),binary("+",Args{binary("+",Args{txt("av.at("),call("str",Args{v23389,},"")}),txt(")")}),},"")}),txt(";")});
v23302=call("put",Args{v23302,v23839,v24003,},"");
v23368=call("put",Args{v23368,v23839,V(true),},"");
v23389=binary("+",Args{v23389,number("1")});
p1=call("get",Args{v23956,number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
V v24323=call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},"");
v23302=call("put",Args{v23302,txt("@result"),call("get",Args{v24323,number("0"),},""),},"");
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("static Register "),v23584}),txt("(")}),call("quoted",Args{v23261,},"")}),txt(",")}),call("str",Args{v23389,},"")}),txt(",[](const Args& av)->V{")}),v23283}));
p1=call("statements",Args{p0,call("get",Args{v24323,number("1"),},""),v23302,number("0"),V(false),v23368,},"");
output(txt("return V();});"));
return p1;
}
return V();});
static Register entry24606("record",5,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
V v24646=call("token",Args{p0,p1,},"");
V v24669=binary("+",Args{p3,call("name",Args{call("get",Args{v24646,number("0"),},""),},"")});
V v24707=call("str",Args{p1,},"");
V v24727=call("get",Args{call("parameters",Args{p0,call("get",Args{v24646,number("1"),},""),},""),number("0"),},"");
p1=call("generic",Args{p0,call("get",Args{v24646,number("1"),},""),},"");
V v24800=txt("");
V v24819=txt("");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("extends")})))
{
V v24877=call("token",Args{p0,call("expect",Args{p0,p1,txt("extends"),},""),},"");
v24800=binary("+",Args{p3,call("name",Args{call("get",Args{v24877,number("0"),},""),},"")});
p1=call("get",Args{v24877,number("1"),},"");
}
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("implements")})))
{
V v25022=call("token",Args{p0,call("expect",Args{p0,p1,txt("implements"),},""),},"");
v24819=binary("+",Args{p3,call("name",Args{call("get",Args{v25022,number("0"),},""),},"")});
p1=call("get",Args{v25022,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt("{"),},"");
V v25157=txt("");
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
V v25209=call("token",Args{p0,p1,},"");
p1=call("get",Args{v25209,number("1"),},"");
if (truth(binary("==",Args{call("get",Args{v25209,number("0"),},""),txt("fn")})))
{
if (truth(binary("==",Args{p2,txt("interface")})))
{
V v25330=call("token",Args{p0,p1,},"");
v25157=binary("+",Args{binary("+",Args{v25157,call("quoted",Args{call("name",Args{call("get",Args{v25330,number("0"),},""),},""),},"")}),txt(",")});
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(";")})))
{
V v25477=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v25477,number("0"),},""),txt("")})))
{
throw Failure(render(txt("interface method")));
}
p1=call("get",Args{v25477,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt(";"),},"");
}
else
{
p1=call("function",Args{p0,p1,p3,v24669,p4,},"");
}
}
else
{
V v25764=call("name",Args{call("get",Args{v25209,number("0"),},""),},"");
if (truth(binary("==",Args{p2,txt("enum")})))
{
V v25838=txt("");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("(")})))
{
V v25911=call("token",Args{p0,call("expect",Args{p0,p1,txt("("),},""),},"");
p1=call("expect",Args{p0,call("get",Args{v25911,number("1"),},""),txt(")"),},"");
v25838=txt("\"value\"");
}
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("static Type variant"),call("str",Args{p1,},"")}),txt("(")}),call("quoted",Args{binary("+",Args{binary("+",Args{v24669,txt(".")}),v25764}),},"")}),txt(",\"\",\"\",{")}),v25838}),txt("});")}));
}
else
{
V v26205=call("annotation",Args{p0,p1,txt(":"),},"");
v25157=binary("+",Args{binary("+",Args{v25157,call("quoted",Args{binary("+",Args{binary("+",Args{v25764,txt(":")}),call("get",Args{v26205,number("0"),},"")}),},"")}),txt(",")});
p1=call("get",Args{v26205,number("1"),},"");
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
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("static Type type"),v24707}),txt("(")}),call("quoted",Args{v24669,},"")}),txt(",")}),call("quoted",Args{v24800,},"")}),txt(",")}),call("quoted",Args{v24819,},"")}),txt(",{")}),v25157}),txt("},")}),call("str",Args{binary("==",Args{p2,txt("interface")}),},"")}),txt(",")}),call("quoted",Args{v24727,},"")}),txt(");")}));
}
return call("expect",Args{p0,p1,txt("}"),},"");
}
return V();});
static Register entry26764("declarations",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("")})))
{
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
break;
}
V v26876=call("token",Args{p0,p1,},"");
V v26904=call("get",Args{v26876,number("0"),},"");
p1=call("get",Args{v26876,number("1"),},"");
if (truth(binary("==",Args{v26904,txt("fn")})))
{
p1=call("function",Args{p0,p1,p2,txt(""),p3,},"");
}
else
if (truth(binary("==",Args{v26904,txt("module")})))
{
if (truth(binary("!=",Args{p2,txt("")})))
{
throw Failure(render(txt("nested module")));
}
V v27101=call("token",Args{p0,p1,},"");
p1=call("declarations",Args{p0,call("expect",Args{p0,call("get",Args{v27101,number("1"),},""),txt("{"),},""),binary("+",Args{call("name",Args{call("get",Args{v27101,number("0"),},""),},""),txt(".")}),p3,},"");
p1=call("expect",Args{p0,p1,txt("}"),},"");
}
else
{
if (truth(binary("==",Args{call("std.text.contains",Args{txt(" class struct interface enum "),binary("+",Args{binary("+",Args{txt(" "),v26904}),txt(" ")}),},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("unknown declaration "),v26904})));
}
p1=call("record",Args{p0,p1,v26904,p2,p3,},"");
}
}
return p1;
}
return V();});
static Register entry27446("expand",3,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
if (truth(binary(">",Args{p2,number("12")})))
{
throw Failure(render(txt("import depth")));
}
V v27523=number("0");
V v27536=txt("");
while (truth(binary("==",Args{call("peek",Args{p0,v27523,},""),txt("import")})))
{
V v27590=call("token",Args{p0,call("expect",Args{p0,v27523,txt("import"),},""),},"");
V v27638=call("get",Args{v27590,number("0"),},"");
if (truth(binary("!=",Args{call("std.text.slice",Args{v27638,number("0"),number("1"),},""),txt("\"")})))
{
throw Failure(render(txt("expected local import")));
}
V v27745=binary("+",Args{p1,call("std.text.slice",Args{v27638,number("1"),binary("-",Args{call("len",Args{v27638,},""),number("1")}),},"")});
V v27803=call("len",Args{v27745,},"");
while (truth(binary(">",Args{v27803,number("0")})))
{
if (truth(binary("==",Args{call("std.text.slice",Args{v27745,binary("-",Args{v27803,number("1")}),v27803,},""),txt("/")})))
{
break;
}
v27803=binary("-",Args{v27803,number("1")});
}
v27536=binary("+",Args{binary("+",Args{v27536,call("expand",Args{call("std.source.read",Args{v27745,},""),call("std.text.slice",Args{v27745,number("0"),v27803,},""),binary("+",Args{p2,number("1")}),},"")}),txt("\n")});
v27523=call("expect",Args{p0,call("get",Args{v27590,number("1"),},""),txt(";"),},"");
}
if (truth(binary("==",Args{v27523,number("0")})))
{
return p0;
}
return binary("+",Args{v27536,call("std.text.slice",Args{p0,v27523,call("len",Args{p0,},""),},"")});
}
return V();});
static Register entry28145("main",0,[](const Args& av)->V{Bindings g("");
{
V v28162=call("expand",Args{call("input",Args{},""),txt(""),number("0"),},"");
output(txt("#include \"runtime.hpp\""));
V v28233=call("get",Args{call("scan",Args{v28162,number("0"),txt(""),call("builtins",Args{},""),},""),number("0"),},"");
V v28279=call("check_contracts",Args{v28233,},"");
V v28321=call("declarations",Args{v28162,number("0"),txt(""),v28233,},"");
if (truth(binary("!=",Args{call("peek",Args{v28162,v28321,},""),txt("")})))
{
throw Failure(render(txt("trailing input")));
}
}
return V();});
