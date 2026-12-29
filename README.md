# Screenshot

Takes and annotates screenshots. Part of [Leven OS](https://github.com/Leven-OS).

![Screenshot](docs/screenshot.png)

## What it does
- Region, window or full screen (`--cutout`, `--window`, `--whole`)
- Crop, pen, highlighter, arrow, rectangle, blur
- Copy, save, delete

## Layout
| Folder | Contents |
|---|---|
| `qml/` | selection overlay and editor |
| `src/` | capture through KWin, clipboard, canvas |
| `core/` | Rust: drawing, blurring, saving files |

Translations are in `translations/` folders; texts in code are English.

## Depends on
[design](https://github.com/Leven-OS/design) (elements and colours), [platform](https://github.com/Leven-OS/platform) (build recipes).

## Install
Ubuntu 26.04. Download `leven-screenshot` from [Releases](https://github.com/Leven-OS/screenshot/releases) and `leven-design` from [design](https://github.com/Leven-OS/design/releases), then:

```bash
sudo apt install ./leven-design_*.deb ./leven-screenshot_*.deb
```

Flatpak: no: it needs direct access to the window manager.

## Build and test
Ubuntu 26.04 with Qt 6 and KF6.

```bash
cmake -S . -B build -G Ninja && ninja -C build && ctest --test-dir build
```
The shared parts are downloaded from Leven-OS. To use local copies, add `-DPARTS=<folder with design and platform>`.
Click tests that need the whole system are in [leven](https://github.com/Leven-OS/leven).

## Before you change it
Look and behaviour: [9. Design language of the apps](https://github.com/Leven-OS/docs/blob/main/docs/specification/09-app-language.md). Shared elements belong to `design`, no private copies here.

Licence: GPL-3.0-or-later.
