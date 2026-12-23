import sys
from PySide6.QtWidgets import QApplication
from redline.app import MainWindow
from redline.theme import STYLE
app=QApplication(sys.argv)
app.setApplicationName("REDLINE ADB")
app.setStyleSheet(STYLE)
w=MainWindow(); w.show()
sys.exit(app.exec())
