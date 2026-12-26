# BirdBar

A private version of [Smooth](https://github.com/fursonek/smooth) 0.5.0 for one PC: a floating glass bar for Windows 11, written in Rust.
Not published. Made by fursonek and contributors, changed here; GPL 3.0, see [LICENSE](LICENSE).

## What is different from Smooth

- The bar can live on the other screens only; the main one keeps the Windows taskbar and its keys. This is the default.
- No space is kept under the bar by default, so windows reach the bottom of the screen.
- Shows the language of the keyboard and changes it (Smooth pull request 265), app badges (319), and does not trip Explorer when it restarts (221).
- Gone: the updater, the installer, AI limits and agents, GitHub activity, login codes from notifications.
- BlackBird mark, font and colour. Only the pill has the shape of a pill; numbers without rings; no greeting.

## Use

```
birdbar.exe              start, or open the settings of the running copy
birdbar.exe --try        beside the Windows taskbar: nothing hidden, no keys taken
birdbar.exe --quit       end it; the Windows taskbars come back
birdbar.exe --restore    bring the Windows taskbars back
```

Settings and data: `%LOCALAPPDATA%\BirdBar`. Installed in `E:\NVMEProgramFiles\BirdBar`.

## Build

```
cargo test --workspace
cargo build --release -p smooth-shell      ->  target\release\birdbar.exe
```

How it works: [docs/DESIGN.md](docs/DESIGN.md). `upstream` is the original repository, for reading only; pushing to it is switched off.
