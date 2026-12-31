import os
from pathlib import Path
import sqlite3
from contextlib import closing
import unittest
from unittest.mock import MagicMock
import uuid
import export_metrics as metrics

class Metrics(unittest.TestCase):
    def setUp(self):
        self.path=Path("target")/(uuid.uuid4().hex+".sqlite")
        self.path.parent.mkdir(exist_ok=True)
        self.addCleanup(self.path.unlink,missing_ok=True)
        with closing(sqlite3.connect(self.path)) as db:
            db.execute("CREATE TABLE runs(id INTEGER PRIMARY KEY,time TEXT,transport TEXT,status INTEGER,ms INTEGER)")
            db.execute("INSERT INTO runs VALUES (1,CURRENT_TIMESTAMP,'ws',200,9)")
            db.commit()
        self.source=uuid.uuid4().hex
        self.rows=metrics.snapshot(self.path,self.source)

    def test_replay(self):
        with closing(sqlite3.connect(":memory:")) as db:
            db.execute(metrics.CREATE)
            sql=(metrics.INSERT+metrics.SUFFIX["postgres"]).replace("%s","?")
            db.executemany(sql,self.rows*2)
            self.assertEqual(db.execute("SELECT count(*) FROM nexa_runs").fetchone(),(1,))
        with self.assertRaises(ValueError):
            metrics.snapshot(self.path,"invalid name")

    def test_rollback(self):
        for engine in metrics.SUFFIX:
            db=MagicMock()
            db.cursor.return_value.executemany.side_effect=ValueError("failed")
            with self.assertRaises(ValueError):
                metrics.write(db,engine,self.rows)
            db.rollback.assert_called_once()
            db.commit.assert_not_called()

    @unittest.skipUnless(os.getenv("NEXA_TEST_DATABASES")=="1","requires database services")
    def test_servers(self):
        for engine in metrics.SUFFIX:
            with closing(metrics.connect(engine)) as db:
                for _ in range(2):
                    metrics.write(db,engine,self.rows)
                with closing(db.cursor()) as cur:
                    cur.execute("SELECT count(*) FROM nexa_runs WHERE source_id=%s",(self.source,))
                    self.assertEqual(cur.fetchone(),(1,))
                    cur.execute("DELETE FROM nexa_runs WHERE source_id=%s",(self.source,))
                db.commit()

if __name__=="__main__":
    unittest.main()
