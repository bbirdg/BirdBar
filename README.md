<p align="center"><img src="docs/images/dark.jpg" width="100%" alt="BirdBar: quick settings, the home panel and Start above the bar"></p>
<h1 align="center">BirdBar</h1>
<p align="center">A floating glass bar for Windows 11, in place of the taskbar.<br>Free and open source. No account, no tracking. In English, Arabic and Polish.</p>
<p align="center"><a href="https://github.com/bbirdg/BirdBar/releases/latest/download/BirdBar-Setup.exe"><img src="docs/images/download-en.png" height="76" alt="Download BirdBar for Windows 11, free"></a></p>
<p align="center"><a href="README.ar.md"><b>اقرأها بالعربي</b></a> · <a href="https://github.com/fursonek/smooth">Smooth, the original</a></p>

## Install in a minute

<p align="center"><img src="docs/images/install-en.png" width="100%" alt="1 download it and open it, 2 More info, then Run anyway, 3 done"></p>

1. Press **Download BirdBar** above and open the file. No administrator rights are needed.
2. If *Windows protected your PC* appears, press **More info**, then **Run anyway**. It appears because the file has no paid signature. If you would
   rather not, that is fine; you can also [build it yourself](#build).
3. Pick your language, then **Install**. The new bar takes the place of the taskbar.

| | |
|---|---|
| **Another language** | *Settings → General → Language* |
| **New versions** | a note on the bar tells when there is one, and one click installs it. **From 1.0.0** install once more by hand, over the old one: settings stay |
| **Quit it** | right click on the clock of the bar, then *Quit*: the Windows taskbar is back at once |
| **Remove it** | *Settings → Apps → Installed apps → BirdBar* |

BirdBar is an enhanced version of **[Smooth](https://github.com/fursonek/smooth)** by fursonek and its contributors. The idea, the glass, the movement and most
of the code are theirs. This version changes what got in the way for me and adds Arabic.

## What is different from Smooth

| | |
|---|---|
| **Arabic** | the whole interface, with panels laid out from right to left; dates, timers and search understand it, too |
| **Keyboard language** | shown on the bar, one click changes it |
| **More than one screen** | the bar can live on the other screens only; the main one keeps the Windows taskbar and its keys |
| **It steps back** | with *Keep space for the bar* switched off, what lies over your window turns faint and lets clicks through; a double click there brings the bar back |
| **Updates** | the setup does them, after one click, so Windows always lists the right version |
| **What you copied** | the list is kept encrypted |
| **App badges** | unread numbers of Discord and others on their icons |
| **A calmer look** | one scale for text, corners and words; text that meets WCAG AA contrast; the typeface comes with the program |
| **Taken out** | AI limits, GitHub activity, reading login codes from notifications, languages other than these three |

![Search, the clipboard list, settings, the volume mixer and the weather](docs/images/more.jpg)
*Search, everything you copied, settings, the volume mixer and the weather.*

![Light](docs/images/light.jpg)
*Light, or whatever Windows uses.*

![Arabic](docs/images/arabic.jpg)
*Arabic, from right to left.*

## Is it safe?

`birdbar.exe` in the release is the program alone, without a setup.

Every file of a release is built by GitHub from the code you see here, and `SHA256SUMS.txt` has its sum. If your antivirus reports it, compare the sum
first, then please open an issue with the name it gives.

> **Never paste a command from a comment into PowerShell to "fix" BirdBar or Smooth.** Such comments have been posted under Smooth, and they are malware.
> A fix only ever comes as a release on this page.

## Good to know

- Needs Windows 11 on x64. It has been used on a few computers only, so expect rough edges.
- Quit it with a right click on the clock. After a crash a small helper brings the Windows taskbar back. If all else fails: `birdbar.exe --restore`.
- `birdbar.exe --try` shows it beside the Windows taskbar without changing anything.
- Virtual desktops and Win+Tab stay with Windows. While a program that runs as administrator is in front, Windows keeps its keys to itself.
- Settings, notes and the clipboard list stay in `%LOCALAPPDATA%\BirdBar` on your computer. The program asks GitHub once a day whether there is a new version, and you can switch that off. Weather and calendars go online once you add them.

## Build

[Rust](https://rustup.rs) and the Visual Studio C++ build tools are all that is needed; [Inno Setup 6](https://jrsoftware.org/isinfo.php) makes the setup.

```
cargo test --workspace
cargo build --release -p smooth-shell      target\release\birdbar.exe
installer\build.ps1                        target\setup\BirdBar-Setup-….exe
```

How it works and why: [docs/DESIGN.md](docs/DESIGN.md).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE), like Smooth. The crates `motion`, `shapes` and `compose` can be used under MIT or
Apache 2.0, too. BlackBird Sans and BlackBird Display are under the [SIL Open Font License](crates/shell/res/fonts), made from Montserrat and Alexandria.
The BlackBird name and logo are not part of these licences: please use your own if you publish a changed version.

Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0. Not affiliated with Microsoft, nor with the makers of Smooth.
