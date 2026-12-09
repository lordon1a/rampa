# Rampa

A launcher for **larp** and the other community GTA VI PC ports. It picks the right settings for your PC, installs and
updates mods without conflicts, and tells you why the game stutters.

**It doesn't include any game or port files.** You download larp (or another port) from its own GitHub releases, or
Rampa downloads it for you from there and verifies it. Your game files stay where they are.

**Download:** [lordon1a/rampa-surumler releases](https://github.com/lordon1a/rampa-surumler/releases/latest). Rampa is
a single `rampa.exe` with nothing to install. It updates itself, and every update is signed (`rampa.exe.sig`, Ed25519).
An update whose signature doesn't match is never installed.

## Supported ports
- **larp** (official, NVIDIA, AMD and Intel Arc builds)
- **larp-dilih**
- **Gimzzy**
- **SAS-CNF**
- **VODKA**
- Any other port, through **Custom exe**. Rampa starts it with your arguments, and keyboard icons and the mod loader
  work if the exe supports them.

Rampa finds the ports on your PC by itself (unpacked folders, plus zips in Downloads and on the Desktop). You can
switch between ports at any time.

## What it does
- **Play:** starts each port the way its own launcher does (same environment, arguments and settings). It walks you
  through any missing step, such as the port folder, the game folder or the shader preparation.
- **Graphics:** rates your PC on six levels and explains why. Presets come with an estimated FPS. **Classic** keeps the
  game's own settings and is the recommended default. Settings that depend on each other, like frame generation and
  the upscaler, stay compatible automatically.
- **Mods:** one-click install, update, turn on/off and remove, straight from each mod's official GitHub release with
  SHA-256 checks. Mods update themselves when you turn on auto-update. Rampa knows which mods share a loader slot
  (`dxgi.dll`, `winmm.dll`) and solves the clash itself: when you install one, it turns the other off (the files are
  kept and the card's switch brings it back) instead of overwriting it. If a file Rampa didn't install is in the way,
  it tells you which mod owns it and its full path.
  Available: OptiScaler, XeMFG + OptiScaler (eziogg), XeSS MFG Unlocker, NVIDIA Streamline SDK, DLSS 5 Neural
  Rendering, DelusionFix, Menyoo DX12, VISE (Script Extender) and its plugins, Kerosene, Protagonist Swap, World
  Smith Trainer, TrueKeys and more.
- **Keys:** keyboard and mouse by default, keyboard icons in game, 1:1 mouse camera, key binding.
- **System:** one-click optimisation (power plan, NVIDIA shader cache size, page file), shows what's eating your RAM.
- **Report:** one line per session and the cause of each stutter (shaders, RAM, VRAM, CPU, disk). It can compare two
  ports on your own PC.
- **Profiles:** several people can play on one PC, each with their own saves and settings.
- **Turkish patch:** installs, updates and removes the community translation
  ([emretascii/gta6-tr-yama](https://github.com/emretascii/gta6-tr-yama)) without clashing with frame generation mods.
- **Interface:** English and Turkish. The groundwork for Spanish, Brazilian Portuguese, German, French, Italian,
  Polish and Russian is in place, but those translations aren't done yet.

## Building

```powershell
cargo build --release
```

Tests:

```powershell
cargo test --profile hizli
```

Regenerating the image assets (Python + Edge):

```powershell
python -I araclar\varliklar.py; powershell -File araclar\varliklar.ps1
```

Most of the source code (identifiers and comments) is in Turkish.

## License and credits
Rampa only launches the ports and mods, and downloads them from their own releases. Every port and mod belongs to its
authors and keeps its own license.
