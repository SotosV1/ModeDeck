# ModeDeck

Ultra-lightweight, frameless Windows 11 environment switcher built with **Tauri v2**, **Rust**, **React**, **TypeScript**, and **Tailwind CSS**.

Switch between **Gaming Mode**, **Dev / Focus Mode**, and **Chill / Media Mode** with one click, the system tray, or a global hotkey (`Ctrl+Shift+M`).

## Features

- **Native OS control with zero console flash** — runs `tasklist`, `taskkill`, `powercfg`, and app launches with `CREATE_NO_WINDOW`.
- **Auto-discovered installed apps** — searchable checklist powered by `Get-StartApps` (supports both `.exe` programs and Microsoft Store/UWP apps).
- **Auto-scanned running apps** — filters out Windows system noise so the "Close" checklist shows only real desktop apps.
- **One-click "Capture Current Setup"** — snapshots your currently open apps and active power plan directly into a mode.
- **Smart first-run defaults** — auto-detects installed apps like Discord, Steam, Spotify, VS Code/IDEs, browsers, and launchers on first launch (or via **Smart Defaults**).
- **Frameless dark glass popup** — `340×480`, always-on-top, hidden from taskbar, anchored bottom-right above the taskbar, auto-hides on blur.
- **Human-readable config** — stored at `%APPDATA%\ModeDeck\config.json`.

## Development

Prerequisites: Node.js 20+, Rust (`rustup`), and Visual Studio 2022 Build Tools (**Desktop development with C++**).

```powershell
npm install
npm run tauri dev
```

## Build the Windows Setup Wizard Locally

```powershell
npm run tauri build
```

This generates ready-to-distribute Windows installers in:

- `src-tauri\target\release\bundle\nsis\ModeDeck_0.1.0_x64-setup.exe` *(recommended setup wizard)*
- `src-tauri\target\release\bundle\msi\ModeDeck_0.1.0_x64_en-US.msi`

## Publish to GitHub Releases Automatically

1. Push this repo to GitHub.
2. Create and push a version tag:
   ```powershell
   git add .
   git commit -m "Release v0.1.0"
   git tag v0.1.0
   git push origin main --tags
   ```
3. GitHub Actions ([`.github/workflows/release.yml`](.github/workflows/release.yml)) automatically builds the Windows setup wizard and attaches both `.exe` and `.msi` installers to the **Releases** page.
