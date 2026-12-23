import sqlite3
from pathlib import Path
from datetime import datetime
class History:
 def __init__(self):
  self.path=Path.home()/".local/share/redline-adb/history.sqlite3";self.path.parent.mkdir(parents=True,exist_ok=True)
  with sqlite3.connect(self.path) as c:c.execute("CREATE TABLE IF NOT EXISTS events(ts TEXT,serial TEXT,action TEXT,detail TEXT)")
 def add(self,serial,action,detail=""):
  with sqlite3.connect(self.path) as c:c.execute("INSERT INTO events VALUES(?,?,?,?)",(datetime.now().astimezone().isoformat(timespec="seconds"),serial,action,detail))
 def recent(self,n=200):
  with sqlite3.connect(self.path) as c:return c.execute("SELECT * FROM events ORDER BY rowid DESC LIMIT ?",(n,)).fetchall()
