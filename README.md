<div align="center">

# ⚡ ModeDeck

### One click to switch your PC between Gaming, Coding, and Chilling.

![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?style=for-the-badge&logo=windows11&logoColor=white)
![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Native-000000?style=for-the-badge&logo=rust&logoColor=white)
![Lightweight](https://img.shields.io/badge/Super-Fast-10B981?style=for-the-badge)

</div>

---

## 🎯 What does ModeDeck do?

ModeDeck is a tiny popup menu that sits in the bottom-right corner of your screen.  
Press **`Ctrl + Shift + M`** (or click its tray icon) and pick a mood:

| Mode | Color | What it does |
| :--- | :---: | :--- |
| 🎮 **Gaming Mode** | 🟢 Emerald | Boosts PC power, opens **Discord** & **Steam**, closes work apps |
| 💻 **Dev / Focus Mode** | 🔵 Cyan | Opens **Spotify** + **your IDE / VS Code**, closes **Discord** & games |
| 🎧 **Chill / Media Mode** | 🟡 Amber | Closes work apps, opens **Spotify** & your **default browser** |

*(You can change any app in 2 seconds right inside the app — no coding needed!)*

---

## 🚀 How to Install (Super Easy — 3 Steps!)

1. **Go to the Releases page:**  
   👉 **[Download ModeDeck](https://github.com/SotosV1/ModeDeck/releases)**
2. **Download the Setup Wizard:**  
   Click the file that ends in **`setup.exe`** (example: `ModeDeck_0.1.0_x64-setup.exe`).
3. **Double-click it and click "Next → Install":**  
   That's it! Open **ModeDeck** from your Start Menu. No admin password needed.

---

## ✨ How to Use It

- **Open / Hide:** Press **`Ctrl + Shift + M`** anywhere on your PC (or click the ModeDeck icon near your clock).
- **Switch Modes:** Click **Gaming**, **Dev / Focus**, or **Chill / Media**.
- **Pick Your Own Apps:** Click the tiny **sliders icon** on any card → check the apps you want to **Open** or **Close** → click **Save**.
- **Auto-Save Your Current Screen:** Open the apps you like, click **Capture Current Setup**, and ModeDeck remembers them for you!
- **Reset Everything:** Click **Smart Defaults** at the bottom to auto-find your apps again.

---

## 🛠️ For Builders (Run From Source)

Want to build ModeDeck yourself? You need **Node.js**, **Rust**, and **Visual Studio 2022 C++ Build Tools**.

```powershell
# 1. Install packages
npm install

# 2. Run ModeDeck
npm run tauri dev

# 3. Build the Windows Setup Wizard (.exe)
npm run tauri build
```

Your finished setup wizard will appear in:
```
src-tauri\target\release\bundle\nsis\ModeDeck_0.1.0_x64-setup.exe
```

---

## 📦 Make a New GitHub Release

```powershell
git add .
git commit -m "Update ModeDeck"
git tag v0.1.0
git push origin main --tags
```

GitHub automatically builds the `.exe` setup wizard and puts it on your **Releases** page!

---

<div align="center">

Made by **[SotosV1](https://github.com/SotosV1)** · Powered by Rust & Tauri v2

</div>
