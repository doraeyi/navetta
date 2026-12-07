---
layout: ../../../layouts/Doc.astro
title: Install SideStore on iPhone
---

SideStore installs apps that aren't on the App Store using **your own Apple ID**, and re-signs them on the phone without a computer. You only set it up once.

You need a Windows PC, the iPhone's USB cable, an Apple ID (your main one works; a separate one just for signing is safer), and about 10 minutes.

## Using the OpenShip installer

Download `OpenShip Installer` from [OpenShip Releases](https://github.com/doraeyi/openship/releases) and follow its six steps. The installer checks for new versions on its own, so you only download it once.

1. **Check this PC**: install the "Apple Devices" app from the Microsoft Store (or iTunes) if prompted.
2. **Connect the iPhone**: plug it in, unlock it, tap **Trust** and enter your passcode.
3. **Sign in with your Apple ID**: free signing needs your own Apple ID. Enter the 6-digit code if two-factor authentication is on.
4. **Install SideStore** with one click: the installer downloads the latest SideStore, signs it with your Apple ID, installs it and places the pairing file inside SideStore.
5. **Finish on the phone**: enable Developer Mode, trust the developer and install LocalDevVPN (below). The installer detects when Developer Mode is on.
6. **Add the app source**: paste the address of the app's download page (for example `https://user.github.io/app/`). The installer finds the `apps.json` source file on its own. Then scan the QR code with the iPhone camera.

> **Your Apple ID password** goes from your PC straight to Apple's sign-in servers. It never passes through an OpenShip server and the installer doesn't store it. The signing certificate is kept in Windows Credential Manager so reinstalling doesn't need a new one.

Start the installer with `--source https://…/apps.json` to pre-fill step 6.

## Developer Mode (iOS 16+)

Settings → Privacy & Security → Developer Mode → on, then restart and confirm. If the option is missing, click "I can't find this option" in the installer to make it appear.

## Trust the profile

Settings → General → VPN & Device Management → your Apple ID → Trust.

## Install LocalDevVPN

Install "LocalDevVPN" from the App Store, open it and connect. SideStore needs it to re-sign apps on the phone without a computer.

## First launch of SideStore

SideStore asks you to sign in with the same Apple ID. The installer has already placed the pairing file, so there's nothing to pick.

> The pairing file grants this PC access to your phone. The installer only puts it in SideStore's own folder.

Then set up [automatic refresh](../auto-refresh/).
