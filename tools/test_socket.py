"""Native endpoint checks using a masked RFC 6455 client without Node."""
import base64
import hashlib
import json
import os
import socket
import struct

def test_socket(port):
    for path,payload,want in [("restock",{"stock":2,"minimum":8},{"order":6}),
                              ("score",[[3,2],[1,7]],[[4],[0]])]:
        with socket.create_connection(("127.0.0.1",port),timeout=5) as sock:
            with sock.makefile("rb") as rx:
                key=base64.b64encode(os.urandom(16))
                expected=base64.b64encode(hashlib.sha1(key+b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11").digest())
                sock.sendall(f"GET /ws/api/{path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: ".encode()+key+b"\r\n\r\n")
                assert rx.readline().startswith(b"HTTP/1.1 101")
                headers={}
                while line:=rx.readline().strip():
                    name,value=line.split(b":",1)
                    headers[name.lower()]=value.strip()
                assert headers[b"sec-websocket-accept"]==expected
                def frame(op,data):
                    mask=os.urandom(4)
                    sock.sendall(bytes([op,128+len(data)])+mask+bytes(b^mask[i%4] for i,b in enumerate(data)))
                def read(op):
                    code,length=rx.read(2)
                    assert code==op and length<126
                    return rx.read(length)
                frame(129,b"{")
                assert json.loads(read(129))=={"status":400}
                msg=json.dumps(payload).encode()
                frame(1,msg[:3])
                frame(137,b"hi")
                assert read(138)==b"hi"
                frame(128,msg[3:])
                assert json.loads(read(129))=={"status":200,"output":want}
                sock.sendall(b"\x81\x00")
                assert struct.unpack("!H",read(136))[0]==1002
    print("Native WebSocket routes, invalid JSON, fragmentation, ping and masking passed")
