import shutil,subprocess
class ADBError(RuntimeError):pass
class ADB:
 SAFE=("getprop","id","whoami","date","uptime","df","free","wm size","wm density","pm list packages","dumpsys battery","dumpsys meminfo","dumpsys activity processes","cat /proc/meminfo","cat /proc/cpuinfo","cat /proc/uptime")
 def __init__(self):self.bin=shutil.which("adb") or "adb"
 def run(self,args,serial=None,timeout=35):
  cmd=[self.bin]+(["-s",serial] if serial else [])+list(args)
  try:p=subprocess.run(cmd,capture_output=True,text=True,timeout=timeout)
  except FileNotFoundError:raise ADBError("ADB не найден. Установи Android Platform Tools.")
  except subprocess.TimeoutExpired:raise ADBError("ADB: превышено время ожидания.")
  if p.returncode:raise ADBError((p.stderr or p.stdout or "ADB error").strip())
  return p.stdout.strip()
 def devices(self):
  out=self.run(["devices","-l"]);items=[]
  for line in out.splitlines()[1:]:
   a=line.split()
   if len(a)>=2:
    meta=dict(x.split(":",1) for x in a[2:] if ":" in x)
    items.append((a[0],a[1],meta.get("model","Unknown")))
  return items
 def shell(self,cmd,serial):
  cmd=cmd.strip()
  if not any(cmd==x or cmd.startswith(x+" ") for x in self.SAFE):raise ADBError("Команда не входит в список безопасной диагностики.")
  if any(x in cmd for x in (";","&","|",">","<","$","\\",chr(96),"\n")):raise ADBError("Цепочки команд и перенаправления запрещены.")
  return self.run(["shell"]+cmd.split(),serial)
 def packages(self,serial,third=False):
  args=["shell","pm","list","packages"]+(["-3"] if third else [])
  return sorted(x[8:] for x in self.run(args,serial,50).splitlines() if x.startswith("package:"))
