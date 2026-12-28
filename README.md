<p align="center"><a href="https://github.com/bbirdg/BirdBar/raw/main/docs/images/film.avif"><picture><source srcset="docs/images/film.avif" type="image/avif"><img src="docs/images/dark.png" width="100%" alt="BirdBar in motion: AI usage, a Spotify playlist, a photo dropped on Paint, then joined islands in the light theme, and Arabic"></picture></a></p>
<h1 align="center">BirdBar</h1>
<p align="center">A floating glass bar for Windows 11, in place of the taskbar.<br>Free, open source, no account, no tracking. English, Arabic and Polish.</p>
<p align="center"><a href="https://github.com/bbirdg/BirdBar/releases/latest/download/BirdBar-Setup.exe"><img src="docs/images/download-en.png" height="76" alt="Download BirdBar for Windows 11, free"></a></p>
<p align="center"><a href="README.ar.md"><b>اقرأها بالعربي</b></a> · <a href="https://github.com/fursonek/smooth">Smooth, the original</a></p>

## Install

<p align="center"><img src="docs/images/install-en.png" width="100%" alt="1 download it and open it, 2 More info, then Run anyway, 3 done"></p>

If *Windows protected your PC* appears, press **More info**, then **Run anyway**. It appears because the file has no paid signature.

| | |
|---|---|
| **Update** | the bar tells you, one click installs it. Coming from 1.0.0, install once more by hand |
| **Quit** | right click on the clock, then *Quit* |
| **Remove** | Windows *Settings → Apps → Installed apps → BirdBar* |
| **Taskbar missing?** | run `birdbar.exe --restore` |

## What's new

- **AI usage** on the bar: what is left of Claude, ChatGPT Codex and Antigravity. It can also start your 5 hours early
- **Spotify playlists** open out of the player, also without Premium
- **Temperatures** of the processor and the disks
- **Join islands**, such as processor and graphics card, into one
- **PC alerts**: a failing or hot disk, little space, a screen below its Hz
- **Search** in the settings, and a new logo

[All changes](CHANGELOG.md)

## What it adds to Smooth

BirdBar is made from **[Smooth](https://github.com/fursonek/smooth)** by fursonek and contributors: the idea, the glass, the movement and most of the code are theirs.

- **Arabic**, from right to left, also in search, dates and timers
- **Keyboard language** on the bar, one click changes it
- **Other screens only**, if you like: the main one keeps the Windows taskbar
- **Graphics card, temperatures**, clock speed and fans
- **See-through** where it lies over your window, and clicks go through
- **AI usage, Spotify playlists, PC alerts**, joined islands
- **Encrypted** clipboard list; copied pictures are saved as ordinary files
- **Left out:** GitHub activity, login codes from notifications, other languages

![Dark, with AI usage and a Spotify playlist](docs/images/dark.png)
![Search, the clipboard list, settings, the volume mixer and the weather](docs/images/more.png)
![Light, with the processor and graphics card joined](docs/images/light.png)
![Arabic](docs/images/arabic.png)

## Is it safe?

GitHub builds every file from the code here. `SHA256SUMS.txt` has the checksums.

Your data stays in `%LOCALAPPDATA%\BirdBar`. BirdBar asks GitHub once a day for a new version, which you can switch off. Weather and calendars go online only if you add them, and playlist covers come from Spotify. AI usage is read by the tools of each service on your PC: BirdBar never sees your sign-in.

The processor's temperature needs the [PawnIO](https://pawnio.eu) driver. BirdBar installs it only if you ask for it. This is a Beta: if an anti-cheat complains, uninstall PawnIO in Windows under *Settings → Apps → Installed apps*. With [HWiNFO](https://www.hwinfo.com) running it is not needed.

> **Never paste a command from a comment into PowerShell to "fix" BirdBar or Smooth.** Those comments are malware.

## Build

Needs [Rust](https://rustup.rs) and the Visual Studio C++ build tools, and [Inno Setup 6](https://jrsoftware.org/isinfo.php) for the setup.

```
cargo test --workspace
cargo build --release -p smooth-shell -p birdbar-sensors
installer\build.ps1
```

How it works: [docs/DESIGN.md](docs/DESIGN.md)

## Licence

[GNU GPL 3](LICENSE), like Smooth. The crates `motion`, `shapes` and `compose` also under MIT or Apache 2.0. Fonts: [SIL Open Font License](crates/shell/res/fonts).
The BlackBird name and logo are not included: use your own if you publish a changed version.

Weather by [Open-Meteo](https://open-meteo.com), CC BY 4.0. Not affiliated with Microsoft or the makers of Smooth.
