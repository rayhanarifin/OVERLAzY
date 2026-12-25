# FramePill

Ultra-lightweight minimalist game performance & frame-time monitor for Android (**Shizuku / ADB**), powered by **Rust**.

## Features
- **Zero-overhead Rust core** (`libframepill.so`) with no external dependencies
- **Real-time SurfaceFlinger latency parser** (Avg FPS, Avg Frame-Time, 1% Low FPS, Worst Frame)
- **Battery temperature** monitoring
- **Minimalist floating pill overlay** with Canvas sparkline graph
- **CSV logging** support via CLI (`--csv`)

## Build APK without Android Studio (GitHub Actions)
1. Push this repository to GitHub.
2. Go to the **Actions** tab and wait for **Build FramePill APK** to finish.
3. Download **`FramePill-debug-apk`** from **Artifacts**.
4. Extract and install `app-debug.apk` on your Android device.
5. Start **Shizuku**, grant overlay permission, and tap **Start FramePill**.

## Manual CLI Usage (ADB / Shizuku)
```bash
cargo ndk -t arm64-v8a build --release
adb push target/aarch64-linux-android/release/framepill /data/local/tmp/
adb shell chmod +x /data/local/tmp/framepill
adb shell /data/local/tmp/framepill com.kurogame.wutheringwaves.global --interval 1000 --csv /sdcard/Download/wuwa_log.csv
```
