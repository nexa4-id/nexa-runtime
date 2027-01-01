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
static Register entry16841("skip_body",2,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);
{
p1=call("expect",Args{p0,p1,txt("{"),},"");
V v16889=number("1");
while (truth(binary(">",Args{v16889,number("0")})))
{
V v16932=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v16932,number("0"),},""),txt("")})))
{
throw Failure(render(txt("unfinished body")));
}
if (truth(binary("==",Args{call("get",Args{v16932,number("0"),},""),txt("{")})))
{
v16889=binary("+",Args{v16889,number("1")});
}
if (truth(binary("==",Args{call("get",Args{v16932,number("0"),},""),txt("}")})))
{
v16889=binary("-",Args{v16889,number("1")});
}
p1=call("get",Args{v16932,number("1"),},"");
}
return p1;
}
return V();});
static Register entry17218("contract_info",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
V v17259=txt("");
V v17278=txt("");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("extends")})))
{
V v17333=call("token",Args{p0,call("expect",Args{p0,p1,txt("extends"),},""),},"");
v17259=binary("+",Args{p2,call("name",Args{call("get",Args{v17333,number("0"),},""),},"")});
p1=call("get",Args{v17333,number("1"),},"");
}
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("implements")})))
{
V v17476=call("token",Args{p0,call("expect",Args{p0,p1,txt("implements"),},""),},"");
v17278=binary("+",Args{p2,call("name",Args{call("get",Args{v17476,number("0"),},""),},"")});
p1=call("get",Args{v17476,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt("{"),},"");
V v17610=call("map",Args{},"");
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
V v17664=call("token",Args{p0,p1,},"");
p1=call("get",Args{v17664,number("1"),},"");
if (truth(binary("==",Args{call("get",Args{v17664,number("0"),},""),txt("")})))
{
throw Failure(render(txt("unfinished class")));
}
if (truth(binary("==",Args{call("get",Args{v17664,number("0"),},""),txt("fn")})))
{
V v17794=call("token",Args{p0,p1,},"");
V v17825=call("name",Args{call("get",Args{v17794,number("0"),},""),},"");
if (truth(call("std.map.has",Args{v17610,v17825,},"")))
{
throw Failure(render(binary("+",Args{txt("duplicate method "),v17825})));
}
p1=call("expect",Args{p0,call("generic",Args{p0,call("get",Args{v17794,number("1"),},""),},""),txt("("),},"");
V v17994=txt("(");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v18088=call("token",Args{p0,p1,},"");
V v18126=call("annotation",Args{p0,call("get",Args{v18088,number("1"),},""),txt(":"),},"");
v17994=binary("+",Args{binary("+",Args{v17994,call("get",Args{v18126,number("0"),},"")}),txt(",")});
p1=call("get",Args{v18126,number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
V v18367=call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},"");
v17610=call("put",Args{v17610,v17825,binary("+",Args{binary("+",Args{v17994,txt(")")}),call("get",Args{v18367,number("0"),},"")}),},"");
p1=call("get",Args{v18367,number("1"),},"");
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
return array_value(Args{p3,v17259,v17278,v17610,});
}
return V();});
static Register entry18657("check_contracts",1,[](const Args& av)->V{Bindings g("");V p0=av.at(0);
{
V v18689=call("std.map.keys",Args{p0,},"");
V v18723=number("0");
while (truth(binary("<",Args{v18723,call("len",Args{v18689,},"")})))
{
V v18764=call("get",Args{v18689,v18723,},"");
v18723=binary("+",Args{v18723,number("1")});
if (truth(binary("==",Args{call("std.text.starts_with",Args{v18764,txt("@class:"),},""),V(false)})))
{
continue;
}
V v18874=v18764;
V v18899=call("map",Args{},"");
V v18923=call("map",Args{},"");
V v18949=call("map",Args{},"");
while (truth(binary("!=",Args{v18874,txt("")})))
{
if (truth(call("std.map.has",Args{v18899,v18874,},"")))
{
throw Failure(render(txt("inheritance cycle")));
}
v18899=call("put",Args{v18899,v18874,V(true),},"");
if (truth(binary("==",Args{call("std.map.has",Args{p0,v18874,},""),V(false)})))
{
throw Failure(render(txt("unknown base class")));
}
V v19199=call("get",Args{p0,v18874,},"");
if (truth(binary("!=",Args{call("get",Args{v19199,number("0"),},""),txt("class")})))
{
throw Failure(render(txt("invalid base class")));
}
V v19306=call("get",Args{v19199,number("3"),},"");
V v19346=call("std.map.keys",Args{v19306,},"");
V v19394=number("0");
while (truth(binary("<",Args{v19394,call("len",Args{v19346,},"")})))
{
V v19452=call("get",Args{v19346,v19394,},"");
if (truth(call("std.map.has",Args{v18923,v19452,},"")))
{
if (truth(binary("!=",Args{call("get",Args{v18923,v19452,},""),call("get",Args{v19306,v19452,},"")})))
{
throw Failure(render(binary("+",Args{txt("override signature mismatch "),v19452})));
}
}
v18923=call("put",Args{v18923,v19452,call("get",Args{v19306,v19452,},""),},"");
v19394=binary("+",Args{v19394,number("1")});
}
if (truth(binary("!=",Args{call("get",Args{v19199,number("2"),},""),txt("")})))
{
V v19780=binary("+",Args{txt("@interface:"),call("get",Args{v19199,number("2"),},"")});
if (truth(binary("==",Args{call("std.map.has",Args{p0,v19780,},""),V(false)})))
{
throw Failure(render(txt("unknown interface")));
}
V v19913=call("get",Args{call("get",Args{p0,v19780,},""),number("3"),},"");
V v19966=call("std.map.keys",Args{v19913,},"");
V v20014=number("0");
while (truth(binary("<",Args{v20014,call("len",Args{v19966,},"")})))
{
V v20079=call("get",Args{v19966,v20014,},"");
if (truth(call("std.map.has",Args{v18949,v20079,},"")))
{
if (truth(binary("!=",Args{call("get",Args{v18949,v20079,},""),call("get",Args{v19913,v20079,},"")})))
{
throw Failure(render(txt("conflicting interfaces")));
}
}
v18949=call("put",Args{v18949,v20079,call("get",Args{v19913,v20079,},""),},"");
v20014=binary("+",Args{v20014,number("1")});
}
}
v18874=txt("");
if (truth(binary("!=",Args{call("get",Args{v19199,number("1"),},""),txt("")})))
{
v18874=binary("+",Args{txt("@class:"),call("get",Args{v19199,number("1"),},"")});
}
}
V v20518=call("std.map.keys",Args{v18949,},"");
V v20560=number("0");
while (truth(binary("<",Args{v20560,call("len",Args{v20518,},"")})))
{
V v20610=call("get",Args{v20518,v20560,},"");
if (truth(binary("==",Args{call("std.map.has",Args{v18923,v20610,},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("missing method "),v20610})));
}
if (truth(binary("!=",Args{call("get",Args{v18923,v20610,},""),call("get",Args{v18949,v20610,},"")})))
{
throw Failure(render(binary("+",Args{txt("interface signature mismatch "),v20610})));
}
v20560=binary("+",Args{v20560,number("1")});
}
}
return number("0");
}
return V();});
static Register entry20872("scan",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("")})))
{
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
break;
}
V v20976=call("token",Args{p0,p1,},"");
V v21005=call("get",Args{v20976,number("0"),},"");
V v21035=call("token",Args{p0,call("get",Args{v20976,number("1"),},""),},"");
V v21072=binary("+",Args{p2,call("name",Args{call("get",Args{v21035,number("0"),},""),},"")});
p1=call("generic",Args{p0,call("get",Args{v21035,number("1"),},""),},"");
if (truth(binary("==",Args{v21005,txt("module")})))
{
if (truth(binary("!=",Args{p2,txt("")})))
{
throw Failure(render(txt("nested module")));
}
V v21233=call("scan",Args{p0,call("expect",Args{p0,p1,txt("{"),},""),binary("+",Args{v21072,txt(".")}),p3,},"");
p3=call("get",Args{v21233,number("0"),},"");
p1=call("expect",Args{p0,call("get",Args{v21233,number("1"),},""),txt("}"),},"");
continue;
}
if (truth(call("std.map.has",Args{p3,v21072,},"")))
{
throw Failure(render(binary("+",Args{txt("duplicate function or type "),v21072})));
}
if (truth(binary("==",Args{v21005,txt("fn")})))
{
p1=call("expect",Args{p0,p1,txt("("),},"");
V v21541=number("0");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v21639=call("token",Args{p0,p1,},"");
v21541=binary("+",Args{v21541,number("1")});
p1=call("get",Args{call("annotation",Args{p0,call("get",Args{v21639,number("1"),},""),txt(":"),},""),number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
p1=call("get",Args{call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},""),number("1"),},"");
p3=call("put",Args{p3,v21072,v21541,},"");
if (truth(binary("==",Args{v21072,txt("main")})))
{
if (truth(binary("!=",Args{v21541,number("0")})))
{
throw Failure(render(txt("main requires zero parameters")));
}
}
}
else
{
p3=call("put",Args{p3,v21072,binary("-",Args{V(),number("1")}),},"");
if (truth(binary("==",Args{v21005,txt("class")})))
{
p3=call("put",Args{p3,binary("+",Args{txt("@class:"),v21072}),call("contract_info",Args{p0,p1,p2,v21005,},""),},"");
}
if (truth(binary("==",Args{v21005,txt("interface")})))
{
p3=call("put",Args{p3,binary("+",Args{txt("@interface:"),v21072}),call("contract_info",Args{p0,p1,p2,v21005,},""),},"");
}
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("{")})))
{
V v22389=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v22389,number("0"),},""),txt("")})))
{
throw Failure(render(txt("expected type body")));
}
p1=call("get",Args{v22389,number("1"),},"");
}
}
p1=call("skip_body",Args{p0,p1,},"");
}
return array_value(Args{p3,p1,});
}
return V();});
static Register entry22589("resolve",3,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
V v22618=call("get",Args{p0,txt("@signatures"),},"");
V v22656=binary("+",Args{call("get",Args{p0,txt("@module"),},""),p1});
if (truth(call("std.map.has",Args{v22618,v22656,},"")))
{
p1=v22656;
}
if (truth(binary("==",Args{call("std.map.has",Args{v22618,p1,},""),V(false)})))
{
V v22788=call("get",Args{call("std.text.split",Args{p1,txt("."),},""),number("0"),},"");
if (truth(call("std.map.has",Args{v22618,v22788,},"")))
{
if (truth(binary("==",Args{call("get",Args{v22618,v22788,},""),binary("-",Args{V(),number("1")})})))
{
return p1;
}
}
throw Failure(render(binary("+",Args{txt("unknown function "),p1})));
}
V v22986=call("get",Args{v22618,p1,},"");
if (truth(binary(">=",Args{v22986,number("0")})))
{
if (truth(binary("!=",Args{v22986,p2})))
{
throw Failure(render(binary("+",Args{txt("wrong argument count for "),p1})));
}
}
return p1;
}
return V();});
static Register entry23120("function",5,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
V v23163=call("token",Args{p0,p1,},"");
V v23186=call("name",Args{call("get",Args{v23163,number("0"),},""),},"");
V v23213=binary("+",Args{p2,v23186});
V v23235=txt("");
V v23254=call("put",Args{call("put",Args{call("map",Args{},""),txt("@module"),p2,},""),txt("@signatures"),p4,},"");
V v23320=call("map",Args{},"");
V v23341=number("0");
if (truth(binary("!=",Args{p3,txt("")})))
{
v23213=binary("+",Args{binary("+",Args{p3,txt(".")}),v23186});
v23341=number("1");
v23235=txt("V receiver=av.at(0);");
v23254=call("put",Args{v23254,txt("self"),txt("receiver"),},"");
v23320=call("put",Args{v23320,txt("self"),V(true),},"");
}
V v23536=binary("+",Args{txt("entry"),call("str",Args{p1,},"")});
V v23566=call("get",Args{call("parameters",Args{p0,call("get",Args{v23163,number("1"),},""),},""),number("0"),},"");
v23235=binary("+",Args{binary("+",Args{binary("+",Args{txt("Bindings g("),call("quoted",Args{v23566,},"")}),txt(");")}),v23235});
p1=call("expect",Args{p0,call("generic",Args{p0,call("get",Args{v23163,number("1"),},""),},""),txt("("),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(")")})))
{
while (truth(V(true)))
{
V v23761=call("token",Args{p0,p1,},"");
V v23791=call("name",Args{call("get",Args{v23761,number("0"),},""),},"");
if (truth(call("std.map.has",Args{v23320,v23791,},"")))
{
throw Failure(render(txt("duplicate parameter")));
}
V v23908=call("annotation",Args{p0,call("get",Args{v23761,number("1"),},""),txt(":"),},"");
V v23955=binary("+",Args{txt("p"),call("str",Args{v23341,},"")});
v23235=binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{v23235,txt("V ")}),v23955}),txt("=")}),call("guard",Args{call("get",Args{v23908,number("0"),},""),binary("+",Args{binary("+",Args{txt("av.at("),call("str",Args{v23341,},"")}),txt(")")}),},"")}),txt(";")});
v23254=call("put",Args{v23254,v23791,v23955,},"");
v23320=call("put",Args{v23320,v23791,V(true),},"");
v23341=binary("+",Args{v23341,number("1")});
p1=call("get",Args{v23908,number("1"),},"");
if (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(",")})))
{
break;
}
p1=call("expect",Args{p0,p1,txt(","),},"");
}
}
V v24275=call("annotation",Args{p0,call("expect",Args{p0,p1,txt(")"),},""),txt("->"),},"");
v23254=call("put",Args{v23254,txt("@result"),call("get",Args{v24275,number("0"),},""),},"");
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("static Register "),v23536}),txt("(")}),call("quoted",Args{v23213,},"")}),txt(",")}),call("str",Args{v23341,},"")}),txt(",[](const Args& av)->V{")}),v23235}));
p1=call("statements",Args{p0,call("get",Args{v24275,number("1"),},""),v23254,number("0"),V(false),v23320,},"");
output(txt("return V();});"));
return p1;
}
return V();});
static Register entry24558("record",5,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);V p4=av.at(4);
{
V v24598=call("token",Args{p0,p1,},"");
V v24621=binary("+",Args{p3,call("name",Args{call("get",Args{v24598,number("0"),},""),},"")});
V v24659=call("str",Args{p1,},"");
V v24679=call("get",Args{call("parameters",Args{p0,call("get",Args{v24598,number("1"),},""),},""),number("0"),},"");
p1=call("generic",Args{p0,call("get",Args{v24598,number("1"),},""),},"");
V v24752=txt("");
V v24771=txt("");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("extends")})))
{
V v24829=call("token",Args{p0,call("expect",Args{p0,p1,txt("extends"),},""),},"");
v24752=binary("+",Args{p3,call("name",Args{call("get",Args{v24829,number("0"),},""),},"")});
p1=call("get",Args{v24829,number("1"),},"");
}
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("implements")})))
{
V v24974=call("token",Args{p0,call("expect",Args{p0,p1,txt("implements"),},""),},"");
v24771=binary("+",Args{p3,call("name",Args{call("get",Args{v24974,number("0"),},""),},"")});
p1=call("get",Args{v24974,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt("{"),},"");
V v25109=txt("");
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
V v25161=call("token",Args{p0,p1,},"");
p1=call("get",Args{v25161,number("1"),},"");
if (truth(binary("==",Args{call("get",Args{v25161,number("0"),},""),txt("fn")})))
{
if (truth(binary("==",Args{p2,txt("interface")})))
{
V v25282=call("token",Args{p0,p1,},"");
v25109=binary("+",Args{binary("+",Args{v25109,call("quoted",Args{call("name",Args{call("get",Args{v25282,number("0"),},""),},""),},"")}),txt(",")});
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt(";")})))
{
V v25429=call("token",Args{p0,p1,},"");
if (truth(binary("==",Args{call("get",Args{v25429,number("0"),},""),txt("")})))
{
throw Failure(render(txt("interface method")));
}
p1=call("get",Args{v25429,number("1"),},"");
}
p1=call("expect",Args{p0,p1,txt(";"),},"");
}
else
{
p1=call("function",Args{p0,p1,p3,v24621,p4,},"");
}
}
else
{
V v25716=call("name",Args{call("get",Args{v25161,number("0"),},""),},"");
if (truth(binary("==",Args{p2,txt("enum")})))
{
V v25790=txt("");
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("(")})))
{
V v25863=call("token",Args{p0,call("expect",Args{p0,p1,txt("("),},""),},"");
p1=call("expect",Args{p0,call("get",Args{v25863,number("1"),},""),txt(")"),},"");
v25790=txt("\"value\"");
}
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("static Type variant"),call("str",Args{p1,},"")}),txt("(")}),call("quoted",Args{binary("+",Args{binary("+",Args{v24621,txt(".")}),v25716}),},"")}),txt(",\"\",\"\",{")}),v25790}),txt("});")}));
}
else
{
V v26157=call("annotation",Args{p0,p1,txt(":"),},"");
v25109=binary("+",Args{binary("+",Args{v25109,call("quoted",Args{binary("+",Args{binary("+",Args{v25716,txt(":")}),call("get",Args{v26157,number("0"),},"")}),},"")}),txt(",")});
p1=call("get",Args{v26157,number("1"),},"");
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
output(binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{binary("+",Args{txt("static Type type"),v24659}),txt("(")}),call("quoted",Args{v24621,},"")}),txt(",")}),call("quoted",Args{v24752,},"")}),txt(",")}),call("quoted",Args{v24771,},"")}),txt(",{")}),v25109}),txt("},")}),call("str",Args{binary("==",Args{p2,txt("interface")}),},"")}),txt(",")}),call("quoted",Args{v24679,},"")}),txt(");")}));
}
return call("expect",Args{p0,p1,txt("}"),},"");
}
return V();});
static Register entry26716("declarations",4,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);V p3=av.at(3);
{
while (truth(binary("!=",Args{call("peek",Args{p0,p1,},""),txt("")})))
{
if (truth(binary("==",Args{call("peek",Args{p0,p1,},""),txt("}")})))
{
break;
}
V v26828=call("token",Args{p0,p1,},"");
V v26856=call("get",Args{v26828,number("0"),},"");
p1=call("get",Args{v26828,number("1"),},"");
if (truth(binary("==",Args{v26856,txt("fn")})))
{
p1=call("function",Args{p0,p1,p2,txt(""),p3,},"");
}
else
if (truth(binary("==",Args{v26856,txt("module")})))
{
if (truth(binary("!=",Args{p2,txt("")})))
{
throw Failure(render(txt("nested module")));
}
V v27053=call("token",Args{p0,p1,},"");
p1=call("declarations",Args{p0,call("expect",Args{p0,call("get",Args{v27053,number("1"),},""),txt("{"),},""),binary("+",Args{call("name",Args{call("get",Args{v27053,number("0"),},""),},""),txt(".")}),p3,},"");
p1=call("expect",Args{p0,p1,txt("}"),},"");
}
else
{
if (truth(binary("==",Args{call("std.text.contains",Args{txt(" class struct interface enum "),binary("+",Args{binary("+",Args{txt(" "),v26856}),txt(" ")}),},""),V(false)})))
{
throw Failure(render(binary("+",Args{txt("unknown declaration "),v26856})));
}
p1=call("record",Args{p0,p1,v26856,p2,p3,},"");
}
}
return p1;
}
return V();});
static Register entry27398("expand",3,[](const Args& av)->V{Bindings g("");V p0=av.at(0);V p1=av.at(1);V p2=av.at(2);
{
if (truth(binary(">",Args{p2,number("12")})))
{
throw Failure(render(txt("import depth")));
}
V v27475=number("0");
V v27488=txt("");
while (truth(binary("==",Args{call("peek",Args{p0,v27475,},""),txt("import")})))
{
V v27542=call("token",Args{p0,call("expect",Args{p0,v27475,txt("import"),},""),},"");
V v27590=call("get",Args{v27542,number("0"),},"");
if (truth(binary("!=",Args{call("std.text.slice",Args{v27590,number("0"),number("1"),},""),txt("\"")})))
{
throw Failure(render(txt("expected local import")));
}
V v27697=binary("+",Args{p1,call("std.text.slice",Args{v27590,number("1"),binary("-",Args{call("len",Args{v27590,},""),number("1")}),},"")});
V v27755=call("len",Args{v27697,},"");
while (truth(binary(">",Args{v27755,number("0")})))
{
if (truth(binary("==",Args{call("std.text.slice",Args{v27697,binary("-",Args{v27755,number("1")}),v27755,},""),txt("/")})))
{
break;
}
v27755=binary("-",Args{v27755,number("1")});
}
v27488=binary("+",Args{binary("+",Args{v27488,call("expand",Args{call("std.source.read",Args{v27697,},""),call("std.text.slice",Args{v27697,number("0"),v27755,},""),binary("+",Args{p2,number("1")}),},"")}),txt("\n")});
v27475=call("expect",Args{p0,call("get",Args{v27542,number("1"),},""),txt(";"),},"");
}
if (truth(binary("==",Args{v27475,number("0")})))
{
return p0;
}
return binary("+",Args{v27488,call("std.text.slice",Args{p0,v27475,call("len",Args{p0,},""),},"")});
}
return V();});
static Register entry28097("main",0,[](const Args& av)->V{Bindings g("");
{
V v28114=call("expand",Args{call("input",Args{},""),txt(""),number("0"),},"");
output(txt("#include \"runtime.hpp\""));
V v28185=call("get",Args{call("scan",Args{v28114,number("0"),txt(""),call("builtins",Args{},""),},""),number("0"),},"");
V v28231=call("check_contracts",Args{v28185,},"");
V v28273=call("declarations",Args{v28114,number("0"),txt(""),v28185,},"");
if (truth(binary("!=",Args{call("peek",Args{v28114,v28273,},""),txt("")})))
{
throw Failure(render(txt("trailing input")));
}
}
return V();});
