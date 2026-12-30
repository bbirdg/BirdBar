<p align="center"><picture><source srcset="docs/images/banner-en.avif" type="image/avif"><img src="docs/images/banner-en.png" width="100%" alt="BirdBar: a glass bar that takes the colours behind it, while the pill in its middle shows a song, a message and the volume"></picture></p>
<h1 align="center">BirdBar</h1>
<p align="center">A floating glass bar for Windows 11 and 10, in place of the taskbar.<br>Free, open source, no account, no tracking. 40 languages.</p>
<p align="center"><a href="https://github.com/bbirdg/BirdBar/releases/latest/download/BirdBar-Setup.exe"><img src="docs/images/download-en.png" height="76" alt="Download BirdBar for Windows 11 and 10, free"></a></p>
<p align="center"><a href="README.ar.md"><b>اقرأها بالعربي</b></a> · <a href="CHANGELOG.md">What's new</a> · <a href="http://bbgam.es/dc">Discord</a></p>

<p align="center"><a href="https://github.com/bbirdg/BirdBar/raw/main/docs/images/film.avif"><picture><source srcset="docs/images/film.avif" type="image/avif"><img src="docs/images/dark.png" width="100%" alt="BirdBar in motion: a pinned panel dragged across the screen, a Spotify playlist, a photo dropped on Paint, then joined islands in the light theme, and Arabic"></picture></a></p>

## Install

<p align="center"><img src="docs/images/install-en.png" width="100%" alt="1 download it and open it, 2 More info, then Run anyway, 3 done"></p>

If *Windows protected your PC* appears, press **More info**, then **Run anyway**. It appears because the file has no paid signature.

| | |
|---|---|
| **Needs** | Windows 11, or Windows 10 version 2004 and later |
| **Update** | the bar tells you, one click installs it. Coming from 1.0.0, install once more by hand |
| **Quit** | right click on the clock, then *Quit* |
| **Remove** | Windows *Settings → Apps → Installed apps → BirdBar* |
| **Taskbar missing?** | run `birdbar.exe --restore` |

## What it does

- **The bar** floats at any edge of any screen. Drag its islands and apps, or join two islands into one
- **The pill** in the middle shows music, messages, timers, login codes and screenshots. Click it for the home panel
- **Start and search** find apps, files, settings and the web, and do sums
- **Pinned panels** stay open, several at once. Drag them anywhere, also to another screen
- **AI usage**: what is left of Claude, ChatGPT Codex and Antigravity, with a warm-up for the 5 hours
- **Music**: Spotify playlists also without Premium, and lyrics
- **Your PC**: processor, graphics card, memory, network, disks, temperatures, and an alert when something is wrong
- **Batteries** of a wireless mouse, keyboard or headset (Logitech and Bluetooth)
- **What you copied**: texts, pictures and files, encrypted on this PC
- **Quick settings**: Wi-Fi, Bluetooth, brightness, night light, and a volume for each app
- **Calendar, prayer times, to-do list, weather, notifications** and a focus timer
- **Arabic and Persian** run from right to left, in search and dates too

![Dark, with AI usage and a Spotify playlist](docs/images/dark.png)
![Search, the clipboard list, settings, the volume mixer and the batteries](docs/images/more.png)
![Light, with the processor and graphics card joined](docs/images/light.png)
![Arabic](docs/images/arabic.png)

## Keys

| | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Alt</kbd> + <kbd>Tab</kbd> | windows |
| <kbd>Win</kbd> + <kbd>V</kbd> | what you copied |
| <kbd>Win</kbd> + <kbd>A</kbd> | quick settings |
| <kbd>Win</kbd> + <kbd>N</kbd> | notifications |
| <kbd>Win</kbd> + <kbd>1</kbd> … <kbd>9</kbd> | that app on the bar |
| Wheel over the pill | volume |
| Right click | a menu, on everything |

Each can be handed back to Windows in the settings.

<p align="center"><a href="http://bbgam.es/dc"><img src="docs/images/discord-en.png" width="100%" alt="Join us on Discord: questions, ideas and news about new versions"></a></p>

## Is it safe?

- **Built by GitHub** from the code here, with checksums in `SHA256SUMS.txt`
- **Your data stays** in `%LOCALAPPDATA%\BirdBar`
- **Goes online** for new versions (you can switch that off), playlist covers, and for weather, calendars, lyrics and GitHub if you add them
- **AI usage** comes from each service's own tool. BirdBar never sees your sign-in
- **If it ever freezes**, BirdBar closes itself and brings the Windows taskbar back
- **Processor temperature** (Beta) installs the [PawnIO](https://pawnio.eu) driver, only if you ask. If an anti-cheat complains, uninstall PawnIO. Not needed while [HWiNFO](https://www.hwinfo.com) runs

> **Never paste a command from a comment into PowerShell to "fix" BirdBar.** Those comments are malware.

## Build

Needs [Rust](https://rustup.rs) and the Visual Studio C++ build tools, and [Inno Setup 6](https://jrsoftware.org/isinfo.php) for the setup.

```
cargo test --workspace
cargo build --release -p smooth-shell -p birdbar-sensors
installer\build.ps1
```

How it works: [docs/DESIGN.md](docs/DESIGN.md)

## Licence

[GNU GPL 3](LICENSE). BirdBar is based on [Smooth](https://github.com/fursonek/smooth) by fursonek and contributors, changed since December 2026.
The crates `motion`, `shapes` and `compose` also under MIT or Apache 2.0. Fonts: [SIL Open Font License](crates/shell/res/fonts).
The BlackBird name and logo are not included: use your own if you publish a changed version.

Weather by [Open-Meteo](https://open-meteo.com), CC BY 4.0. Not affiliated with Microsoft.
