# REDLINE ADB

**A native Linux desktop application** for Android device diagnostics, package inventory and log inspection. Built with Tauri 2, React, TypeScript and Rust.

## Interface
A custom black/red cyberpunk workspace with layered gradients, subtle motion, device status cards, responsive panels and a dedicated diagnostic terminal.

## Current features
- USB and already-paired wireless ADB device discovery
- Multi-device selector and live connection refresh
- Device overview: model, manufacturer, Android/API version, build, battery and storage
- Installed package inventory with search and third-party filter
- Curated read-only diagnostic console
- Logcat snapshot, text filter and export-ready view
- Native Linux bundle targets: DEB and AppImage
- GitHub Actions Linux build workflow

## Build on Linux Mint / Ubuntu
Install system dependencies:
```bash
sudo apt update && sudo apt install -y build-essential curl wget file libssl-dev libwebkit2gtk-4.1-dev libxdo-dev librsvg2-dev patchelf
```
Install Node.js 20+ and Rust stable, then:
```bash
npm install
npm run tauri build
```
Packages are generated under `src-tauri/target/release/bundle/`.

For development:
```bash
npm run tauri dev
```

Install Android Platform Tools separately and ensure `adb` is available in PATH. Enable USB debugging and authorize the computer on the Android device.

## Safety boundary
The current app provides read-only package and device inspection. It does not expose arbitrary shell execution, package uninstall/disable, device-policy changes, parental-control removal, or security-setting modification.

## Stack
- Tauri 2 / Rust backend
- React + TypeScript + Vite
- Framer Motion
- Lucide icons
