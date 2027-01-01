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
