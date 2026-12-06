---
layout: ../../../layouts/Doc.astro
title: Install SideStore on iPhone
---

SideStore installs apps that aren't on the App Store using **your own Apple ID**, and re-signs them on the phone without a computer. You only set it up once.

You need a Windows PC, the iPhone's USB cable, an Apple ID (preferably a secondary one), and about 10 minutes.

## Using the OpenShip installer

Download `OpenShip Installer` from [OpenShip Releases](https://github.com/doraeyi/openship/releases) and follow its six steps:

1. **Check this PC**: install the "Apple Devices" app from the Microsoft Store (or iTunes) if prompted.
2. **Connect the iPhone**: plug it in, unlock it, tap **Trust** and enter your passcode.
3. **Create the pairing file**: saved to `Documents\OpenShip`.
4. **Install SideStore** with its official installer. Your Apple ID is entered only there; the OpenShip installer never handles it.
5. **Enable Developer Mode and trust the profile** (below).
6. **Add the app source**: paste the source URL from the app's download page and scan the QR code with the iPhone camera.

Start the installer with `--source https://…/apps.json` to pre-fill step 6.

## Developer Mode (iOS 16+)

Settings → Privacy & Security → Developer Mode → on, then restart and confirm.

## Trust the profile

Settings → General → VPN & Device Management → your Apple ID → Trust.

## First launch of SideStore

1. SideStore asks for the pairing file. Move the `.mobiledevicepairing` file to the Files app first, e.g. via iCloud Drive or by emailing it to yourself.
2. Install the VPN app SideStore asks for; refreshing depends on it.

> **The pairing file grants this PC access to your phone.** Never share it.

Then set up [automatic refresh](../auto-refresh/).
