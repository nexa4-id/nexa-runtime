"""Single parameterized query via libpq or the MySQL Connector C extension."""
import json
import os
import sys
from contextlib import closing

def query(engine, payload):
    if len(payload)>65536:
        raise ValueError("input limit")
    spec=json.loads(payload)
    sql=spec["sql"]
    params=spec.get("params",[])
    if not isinstance(sql,str) or not sql.strip() or not isinstance(params,list) or len(params)>256:
        raise ValueError("expected sql and params")
    if any(isinstance(x,(dict,list)) for x in params):
        raise ValueError("expected scalar parameters")
    host=os.environ.get("NEXA_DB_HOST","127.0.0.1")
    options=dict(host=host,user=os.environ["NEXA_DB_USER"],password=os.environ["NEXA_DB_PASSWORD"],
                 database=os.environ["NEXA_DB_NAME"],port=int(os.environ.get("NEXA_DB_PORT",5432 if engine=="postgres" else 3306)))
    local=host in ("127.0.0.1","::1")
    if engine=="postgres":
        import psycopg
        options["dbname"]=options.pop("database")
        connection=psycopg.connect(**options,connect_timeout=8,sslmode="prefer" if local else "verify-full",
                                   options="-c statement_timeout=15000")
    else:
        import mysql.connector
        tls={} if local else dict(ssl_ca=os.environ["NEXA_DB_CA"],ssl_verify_cert=True,ssl_verify_identity=True)
        connection=mysql.connector.connect(**options,**tls,use_pure=False,connection_timeout=8,read_timeout=15,write_timeout=15)
    with closing(connection) as db:
        with db.cursor(**({"prepared":True} if engine=="mysql" else {})) as cursor:
            cursor.execute(sql,tuple(params),**({"prepare":True} if engine=="postgres" else {}))
            if cursor.description:
                rows=cursor.fetchmany(1001)
                if len(rows)>1000:
                    raise ValueError("row limit")
                result={"columns":[c[0] for c in cursor.description],"rows":rows}
            else:
                result={"affected":cursor.rowcount}
            data=json.dumps(result,allow_nan=False,default=str)
            if len(data)>4194304:
                raise ValueError("response limit")
        db.commit()
        return data

if __name__=="__main__":
    try:
        print(query(sys.argv[1],sys.stdin.buffer.read(65537)))
    except ImportError:
        sys.exit("Install psycopg[binary] or mysql-connector-python in the NEXA_PYTHON environment")
    except Exception as error:
        sys.exit("Database request failed ("+type(error).__name__+")")
