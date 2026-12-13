---
layout: ../../../layouts/Doc.astro
title: Local iOS builds on Windows (experimental)
description: 'An experimental way to build a Flutter iOS app on Windows and install it on an iPhone without waiting for the cloud.'
---

> Experimental. The wrapped tools, xcross and xtool, change quickly. **Always ship releases through the cloud build.**

`navetta dev ios` builds and installs your app on a USB-connected iPhone without waiting for CI. Navetta does not compile or sign anything itself; it calls an existing tool based on the project type:

| Project | Tool | Runs |
| --- | --- | --- |
| Flutter (`pubspec.yaml`) | [xcross](https://github.com/arxdeus/xcross) | natively on Windows |
| SwiftPM (`Package.swift`) | [xtool](https://github.com/xtool-org/xtool) | through WSL |

Run `navetta doctor` first to see what is missing.

**You provide the Apple SDK yourself.** Navetta never downloads or bundles Apple files: download `Xcode.xip` with your Apple ID and hand it to the tool. Review the Xcode license before use.

## Flutter with xcross

```powershell
irm https://raw.githubusercontent.com/arxdeus/xcross/main/install.ps1 | iex
xcross setup
xcross sdk install C:\Downloads\Xcode.xip
```

xcross needs Swift 6.4 or later; `xcross setup` walks you through installing it. Then:

```bash
navetta dev ios             # build, install, launch with hot reload (xcross flutter run)
navetta dev ios --release   # install a release build you can unplug (xcross flutter install --release)
navetta dev ios --udid <UDID>
navetta dev ios --wifi      # iOS 17+, Developer Mode on
```

On iOS 17+, run `xcross tunnel` once in an **administrator** PowerShell before hot reload. `--release` over USB does not need it.

## SwiftPM with xtool

Install xtool inside WSL following its [installation guide](https://xtool.sh/documentation/xtooldocs/installation-linux), then attach the iPhone to WSL with [usbipd-win](https://github.com/dorssel/usbipd-win):

```powershell
winget install usbipd
usbipd list
usbipd attach --wsl --busid <BUSID>
```

Then run this in the project folder:

```bash
navetta dev ios
```

## Passing arguments through

Everything after `--` goes straight to xcross or xtool:

```bash
navetta dev ios -- --help
navetta dev ios --dry-run   # only print the commands it would run
```
