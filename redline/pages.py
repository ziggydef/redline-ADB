from PySide6.QtWidgets import *
from PySide6.QtCore import Qt,QTimer
from redline.adb import ADB
from redline.database import History
class MainWindow(QMainWindow):
 def __init__(self):
  super().__init__();self.setWindowTitle("REDLINE ADB — Android Workstation");self.resize(1200,780);self.adb=ADB();self.history=History();self.logs=[]
  base=QWidget();self.setCentralWidget(base);root=QHBoxLayout(base);root.setContentsMargins(0,0,0,0)
  side=QWidget();side.setObjectName("Sidebar");side.setFixedWidth(205);sv=QVBoxLayout(side);brand=QLabel("REDLINE");brand.setObjectName("Brand");sv.addWidget(brand);sv.addWidget(QLabel("ANDROID WORKSTATION"));sv.addSpacing(25)
  self.stack=QStackedWidget();self.nav=[]
  for name in ("Overview","App inventory","ADB console","Logcat","History"):
   b=QPushButton(name);b.setObjectName("Nav");b.setCheckable(True);b.clicked.connect(lambda checked=False,n=name:self.goto(n));sv.addWidget(b);self.nav.append(b)
  sv.addStretch();sv.addWidget(QLabel("READ-ONLY DIAGNOSTICS"));root.addWidget(side)
  main=QWidget();v=QVBoxLayout(main);top=QHBoxLayout();title=QLabel("DEVICE CONTROL CENTER");title.setObjectName("Title");top.addWidget(title);top.addStretch()
  self.devicebox=QComboBox();self.devicebox.setMinimumWidth(300);self.devicebox.currentIndexChanged.connect(self.refresh_page);top.addWidget(self.devicebox)
  r=QPushButton("↻ Refresh");r.setObjectName("Primary");r.clicked.connect(self.refresh_devices);top.addWidget(r);v.addLayout(top)
  self.views={}
  for n in ("Overview","App inventory","ADB console","Logcat","History"):
   page=self.make_page(n);self.views[n]=page;self.stack.addWidget(page)
  v.addWidget(self.stack,1);root.addWidget(main,1);self.statusBar().showMessage("Connect an Android device with USB debugging enabled")
  self.nav[0].setChecked(True);self.refresh_devices();self.timer=QTimer(self);self.timer.timeout.connect(self.refresh_devices);self.timer.start(10000)
 def device(self):return self.devicebox.currentData()
 def goto(self,n):
  self.stack.setCurrentWidget(self.views[n])
  for b in self.nav:b.setChecked(b.text()==n)
  self.refresh_page()
 def refresh_devices(self):
  try:
   old=self.device();ds=self.adb.devices();self.devicebox.blockSignals(True);self.devicebox.clear()
   for s,state,model in ds:self.devicebox.addItem(f"{model} · {s} [{state}]",s)
   ix=self.devicebox.findData(old) if old else -1
   if ix>=0:self.devicebox.setCurrentIndex(ix)
   self.devicebox.blockSignals(False)
   if not ds:self.devicebox.addItem("No ADB devices",None)
   self.statusBar().showMessage(f"{len(ds)} device(s) connected")
   self.refresh_page()
  except Exception as e:self.statusBar().showMessage(str(e))
 def refresh_page(self):
  n=self.stack.currentIndex()
  if n==0:self.overview()
  elif n==1:self.load_packages()
  elif n==4:self.load_history()
 def make_page(self,n):
  w=QWidget();l=QVBoxLayout(w);h=QLabel(n);h.setObjectName("Title");l.addWidget(h)
  if n=="Overview":
   self.overviewtext=QPlainTextEdit();self.overviewtext.setReadOnly(True);l.addWidget(self.overviewtext)
   b=QPushButton("Collect device diagnostics");b.setObjectName("Primary");b.clicked.connect(self.overview);l.addWidget(b)
  elif n=="App inventory":
   row=QHBoxLayout();self.pkgsearch=QLineEdit();self.pkgsearch.setPlaceholderText("Filter package names…");self.pkgsearch.textChanged.connect(self.filter_packages);row.addWidget(self.pkgsearch)
   self.pkgkind=QComboBox();self.pkgkind.addItems(["All packages","Third-party only"]);self.pkgkind.currentIndexChanged.connect(self.load_packages);row.addWidget(self.pkgkind)
   b=QPushButton("Load");b.clicked.connect(self.load_packages);row.addWidget(b);l.addLayout(row)
   self.pkgt=QTableWidget(0,2);self.pkgt.setHorizontalHeaderLabels(["PACKAGE","CLASS"]);self.pkgt.horizontalHeader().setStretchLastSection(True);self.pkgt.setAlternatingRowColors(True);l.addWidget(self.pkgt,1)
   l.addWidget(QLabel("Read-only inventory. App modification and security-control removal are not supported."))
  elif n=="ADB console":
   l.addWidget(QLabel("Restricted diagnostic commands only. Arbitrary shell and package/security changes are blocked."))
   row=QHBoxLayout();self.cmd=QComboBox();self.cmd.setEditable(True);self.cmd.addItems(["getprop","df -h","free","uptime","date","id","wm size","wm density","dumpsys battery","dumpsys meminfo","pm list packages","cat /proc/meminfo","cat /proc/cpuinfo"]);row.addWidget(self.cmd,1)
   b=QPushButton("Run");b.setObjectName("Primary");b.clicked.connect(self.execute);row.addWidget(b);l.addLayout(row)
   self.consoleout=QPlainTextEdit();self.consoleout.setReadOnly(True);l.addWidget(self.consoleout,1)
  elif n=="Logcat":
   row=QHBoxLayout();self.logfilter=QLineEdit();self.logfilter.setPlaceholderText("Filter…");self.logfilter.textChanged.connect(self.filter_logs);row.addWidget(self.logfilter)
   b=QPushButton("Capture");b.clicked.connect(self.capture_logs);row.addWidget(b);s=QPushButton("Export");s.clicked.connect(self.export_logs);row.addWidget(s);l.addLayout(row)
   self.logout=QPlainTextEdit();self.logout.setReadOnly(True);l.addWidget(self.logout,1)
  else:
   self.hist=QTableWidget(0,4);self.hist.setHorizontalHeaderLabels(["TIME","DEVICE","ACTION","DETAIL"]);self.hist.horizontalHeader().setStretchLastSection(True);l.addWidget(self.hist,1)
  return w
 def overview(self):
  s=self.device()
  if not s:self.overviewtext.setPlainText("No ADB device selected.");return
  try:
   data=[("Model","ro.product.model"),("Manufacturer","ro.product.manufacturer"),("Android","ro.build.version.release"),("Build","ro.build.display.id"),("Serial","ro.serialno")]
   out=[]
   for label,key in data:out.append(f"{label}: "+self.adb.shell("getprop "+key,s))
   out += ["\nBATTERY\n"+self.adb.shell("dumpsys battery",s),"\nSTORAGE\n"+self.adb.shell("df -h",s),"\nMEMORY\n"+self.adb.shell("cat /proc/meminfo",s)]
   self.overviewtext.setPlainText("\n".join(out));self.history.add(s,"Device diagnostics","Properties, battery, storage, memory")
  except Exception as e:self.overviewtext.setPlainText(str(e))
 def load_packages(self):
  if not self.device():return
  try:self.pkgs=self.adb.packages(self.device(),self.pkgkind.currentIndex()==1);self.filter_packages();self.history.add(self.device(),"Package inventory",str(len(self.pkgs))+" packages")
  except Exception as e:QMessageBox.warning(self,"ADB",str(e))
 def filter_packages(self):
  if not hasattr(self,"pkgs"):return
  q=self.pkgsearch.text().lower();rows=[p for p in self.pkgs if q in p.lower()];self.pkgt.setRowCount(len(rows))
  for i,p in enumerate(rows):self.pkgt.setItem(i,0,QTableWidgetItem(p));self.pkgt.setItem(i,1,QTableWidgetItem("Third-party" if p.startswith("com.") else "System / other"))
 def execute(self):
  try:
   c=self.cmd.currentText();out=self.adb.shell(c,self.device());self.consoleout.appendPlainText("$ adb shell "+c+"\n"+out+"\n");self.history.add(self.device(),"Diagnostic command",c)
  except Exception as e:self.consoleout.appendPlainText("ERROR: "+str(e))
 def capture_logs(self):
  try:self.logs=self.adb.run(["logcat","-d","-t","1500"],self.device(),50).splitlines();self.filter_logs();self.history.add(self.device(),"Logcat capture",str(len(self.logs))+" lines")
  except Exception as e:QMessageBox.warning(self,"Logcat",str(e))
 def filter_logs(self):
  if hasattr(self,"logs"):
   q=self.logfilter.text().lower();self.logout.setPlainText("\n".join(x for x in self.logs if q in x.lower()))
 def export_logs(self):
  p,_=QFileDialog.getSaveFileName(self,"Export Logcat","redline-logcat.txt","Text (*.txt)")
  if p:open(p,"w",encoding="utf-8").write(self.logout.toPlainText())
 def load_history(self):
  rows=self.history.recent();self.hist.setRowCount(len(rows))
  for i,row in enumerate(rows):
   for j,val in enumerate(row):self.hist.setItem(i,j,QTableWidgetItem(str(val or "")))
