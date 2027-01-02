import json
import subprocess
import sys

for engine in ("postgres","mysql"):
    def call(sql,params):
        return json.loads(subprocess.check_output([sys.argv[1],"db-native",engine],
            input=json.dumps(dict(sql=sql,params=params)),text=True,timeout=30))
    value="O'Reilly %s"
    assert call("SELECT CAST(%s AS INTEGER) AS n, CAST(%s AS TEXT) AS label" if engine=="postgres"
                else "SELECT CAST(%s AS SIGNED) AS n, CAST(%s AS CHAR) AS label",[42,value])["rows"]==[[42,value]]
    assert call("SELECT 42 AS answer, NULL AS empty_value",[])=={"columns":["answer","empty_value"],"rows":[[42,None]]}
    call("CREATE TABLE nexa_native(id INTEGER PRIMARY KEY, label VARCHAR(80))",[])
    assert call("INSERT INTO nexa_native VALUES (%s,%s)",[7,value])=={"affected":1}
    assert call("SELECT label FROM nexa_native WHERE id=%s",[7])["rows"]==[[value]]
    call("DROP TABLE nexa_native",[])
    print(engine,"native parameter binding passed")

    def pooled(size, batches):
        data = "".join(json.dumps([dict(sql=q) for q in queries])+"\n" for queries in batches)
        lines = subprocess.check_output([sys.argv[1], "db-pool", engine, str(size)],
                                        input=data, text=True, timeout=45).splitlines()
        assert len(lines) == len(batches)
        return [json.loads(line) for line in lines]

    pid = "SELECT pg_backend_pid()" if engine == "postgres" else "SELECT CONNECTION_ID()"
    set_state, check_state = (("SET application_name='nexa_pool_test'",
        "SELECT CAST(current_setting('application_name') AS TEXT)") if engine == "postgres"
        else ("SET @pool_state='nexa_pool_test'", "SELECT @pool_state"))
    a, b, c, d, e = pooled(1, [[pid], [set_state], [pid, check_state],
                              ["SELECT * FROM nexa_missing_table"], ["SELECT 42"]])
    assert a[0]["ok"] and a[0] == c[0] and b[0]["ok"]
    assert c[1]["result"]["rows"][0][0] != "nexa_pool_test"
    assert not d[0]["ok"] and e[0]["result"]["rows"] == [[42]]
    replies, = pooled(2, [[f"SELECT {i}" for i in range(7)]])
    assert [r["result"]["rows"][0][0] for r in replies] == list(range(7))
    print(engine, "pool reuse, reset, error recovery and ordering passed")
