"""Export one gateway SQLite snapshot into a PostgreSQL or MySQL metrics table."""
import argparse
import os
from pathlib import Path
import re
import sqlite3
from contextlib import closing

CREATE = """CREATE TABLE IF NOT EXISTS nexa_runs (
    source_id VARCHAR(64) NOT NULL, run_id BIGINT NOT NULL,
    recorded_at VARCHAR(32) NOT NULL, transport VARCHAR(8) NOT NULL,
    status INTEGER NOT NULL, ms BIGINT NOT NULL,
    PRIMARY KEY(source_id, run_id))"""
INSERT = """INSERT INTO nexa_runs
(source_id,run_id,recorded_at,transport,status,ms)
VALUES (%s,%s,%s,%s,%s,%s)"""
SUFFIX = {
    "postgres": " ON CONFLICT (source_id,run_id) DO NOTHING",
    "mysql": " ON DUPLICATE KEY UPDATE run_id=run_id",
}

def snapshot(path, source):
    if not re.fullmatch(r"[a-z0-9_-]{1,64}", source):
        raise ValueError("invalid source ID")
    with closing(sqlite3.connect(path.resolve().as_uri()+"?mode=ro",uri=True)) as db:
        rows = db.execute("SELECT id,time,transport,status,ms FROM runs ORDER BY id LIMIT 10001").fetchall()
    if len(rows)>10000:
        raise ValueError("expected at most 10000 gateway records")
    for key,stamp,transport,status,ms in rows:
        if (type(key) is not int or key<1 or not isinstance(stamp,str) or len(stamp)>32
                or transport not in ("http","ws") or type(status) is not int
                or not 100<=status<=599 or type(ms) is not int or ms<0):
            raise ValueError("invalid gateway record")
    return [(source,*row) for row in rows]

def connect(engine):
    params = dict(host=os.environ["NEXA_DB_HOST"],user=os.environ["NEXA_DB_USER"],
                  password=os.environ["NEXA_DB_PASSWORD"],connect_timeout=10,
                  port=int(os.getenv("NEXA_DB_PORT","5432" if engine=="postgres" else "3306")))
    name = os.environ["NEXA_DB_NAME"]
    if engine=="postgres":
        import psycopg
        return psycopg.connect(dbname=name,**params)
    import pymysql
    return pymysql.connect(database=name,read_timeout=30,write_timeout=30,**params)

def write(db,engine,rows):
    try:
        with closing(db.cursor()) as cur:
            cur.execute(CREATE)
            if rows:
                cur.executemany(INSERT+SUFFIX[engine],rows)
        db.commit()
    except Exception:
        db.rollback()
        raise

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("engine",choices=SUFFIX)
    parser.add_argument("database",type=Path)
    parser.add_argument("--source",required=True)
    args=parser.parse_args()
    rows=snapshot(args.database,args.source)
    with closing(connect(args.engine)) as db:
        write(db,args.engine,rows)
    print(f"Processed {len(rows)} records")

if __name__=="__main__":
    main()
