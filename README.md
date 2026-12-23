# REDLINE ADB
Linux desktop ADB workstation built with Python + PySide6.

## Features
- USB and already-paired wireless device discovery; multi-device selection
- Installed package inventory with search and third-party filter
- Device properties, battery, storage and memory diagnostics
- Restricted read-only ADB diagnostic console
- Logcat capture, text filtering and export
- Local SQLite operation history
- Black/red interface, responsive navigation and refresh

## Safety
Package inventory and diagnostics are read-only. This app intentionally does not provide app uninstall/disable, device-policy or parental-control modification, security-setting changes, or arbitrary shell execution.

## Install
Debian / Linux Mint: `sudo apt update && sudo apt install adb python3-venv`
Then: `chmod +x install.sh run.sh && ./install.sh && ./run.sh`

Python 3.10+, Android Platform Tools and PySide6 required.
