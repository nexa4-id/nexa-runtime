"""Check admission before JSON parsing, rejected uploads and recovery on loopback."""
import http.client
import json
from pathlib import Path
import socket
import sys
import time
import uuid
from contextlib import ExitStack
from run import HERE, service


def verify(port):
    def request(path,body=None,chunked=False):
        client=http.client.HTTPConnection("127.0.0.1",port,timeout=5)
        try:
            client.request("GET" if body is None else "POST",path,body,
                           {"Content-Type":"application/json"},encode_chunked=chunked)
            response=client.getresponse()
            return response.status,response.getheader("Retry-After"),response.read()
        finally:
            client.close()

    def wait_bytes(expected):
        for _ in range(100):
            status,_,data=request("/health/load")
            assert status==200
            if json.loads(data)["reserved_bytes"]==expected:
                return
            time.sleep(.02)
        raise RuntimeError(data)

    with ExitStack() as sockets:
        for _ in range(16):
            conn=sockets.enter_context(socket.create_connection(("127.0.0.1",port),timeout=5))
            conn.sendall(b"POST /api/echo HTTP/1.1\r\nHost: localhost\r\nContent-Length: 65536\r\n\r\n{")
        wait_bytes(1048576)
        status,retry,_=request("/api/echo",b"{}")
        assert (status,retry)==(503,"1")
        assert request("/health")[0]==200
    wait_bytes(0)
    assert request("/api/echo",b"0"*65537)[0]==413
    assert request("/api/echo",b"{")[0]==400
    assert request("/run",b"{")[0]==400
    status,_,body=request("/api/echo",iter([b'{"id":',b'77}']),True)
    assert status==200 and json.loads(body)=={"id":77}
    wait_bytes(0)
    assert json.loads(request("/health")[2])=={"instances":1,"available":1}


if __name__=="__main__":
    log=Path("target")/("admission-"+uuid.uuid4().hex+".log")
    with service([Path(sys.argv[1]).resolve(),"serve",HERE/"service.nx","--workers","1",
                  "--port","0","--queue-mib","1","--connections","64"],log) as (_,port):
        verify(port)
    print("Upload budget, 503, 413, malformed JSON, chunked body and recovery passed")
