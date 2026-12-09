Phi-TKC is a Vuetify + Tauri front-end for the Phi chart renderer, rebuilt around a Vulkan pipeline with a glass-inspired interface.

## Downloads

- **Linux (x86_64)** — `.deb`, `.AppImage`, or a portable `.tar.gz` with renderer assets. The AppImage needs FUSE 2, or run it with `--appimage-extract-and-run`.
- **Windows (x86_64)** — NSIS installer or portable `.zip` / `.7z`, including renderer assets, WebView2Loader.dll, and the CPU/Vulkan ProRes `ffmpeg-prores.exe` sidecar. Its matching LGPL source, build configuration, and licenses are included. Other codecs may require a full FFmpeg installation. The GUI requires the WebView2 Runtime.
- **macOS (Apple Silicon)** — `.dmg`, macOS 11 or newer; unsigned, so right-click → Open the first time.
- **Android (arm64-v8a)** — `.apk`, signed with a persistent release key. Updates from v1.3.8 onward install over the existing app; older releases need one reinstall because they used temporary signing keys. The matching ProRes source archive is included in the APK at `assets/licenses/android-prores-source.tar.xz`.
- **iOS / iPadOS** — unsigned `.ipa`; re-sign it with your own Apple team before sideloading.

## Notes

Rendering is headless: the CLI (`Phi-TKC -i chart.pez -o out.mp4`) and bundled HTTP/WebSocket server never open a window. The GUI uses the same Vulkan pipeline for previews. CLI, server and preview output share the colored logger, including startup errors and per-job render diagnostics.
