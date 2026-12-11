---
layout: ../../../layouts/Doc.astro
title: Install the app on iPhone
description: 'Install the app on your iPhone from Windows with the Navetta installer and your own free Apple ID, in about 5 minutes, with no Mac, SideStore or VPN.'
---

The Navetta installer signs apps that aren't on the App Store with **your own Apple ID** and installs them straight onto your iPhone. Nothing else is needed on the phone, and no VPN.

## You need

- A Windows PC and your iPhone's USB cable
- An Apple ID. Your main one works; a separate one just for signing is safer
- About 5 minutes

## Steps

Download the installer, `Navetta_<version>_x64-setup.exe`, from [Navetta Releases](https://github.com/doraeyi/navetta/releases/latest), open it and follow the six steps.

> **Seeing "Windows protected your PC"?** The installer isn't signed with a paid Microsoft code-signing certificate yet, so SmartScreen warns the first time you run it. Make sure you downloaded it from the GitHub Releases page above, then choose **More info → Run anyway**. Later automatic updates carry Navetta's own signature and are verified before they install.

1. **Check the PC**: if Apple's device service is missing, install the Apple Devices app from the Microsoft Store (or iTunes).
2. **Connect the iPhone**: plug it in, unlock it, tap **Trust** and enter your passcode.
3. **Sign in with your Apple ID**: free signing needs your own Apple ID. Enter the 6-digit code if two-factor authentication is on. Keep "Remember" checked so the installer can re-sign automatically.
4. **Choose the app**: paste the address of the app's download page (for example `https://user.github.io/app/`) and press Load.
5. **Install**: the installer downloads the latest version, signs it with your Apple ID, installs it and turns on Wi-Fi re-signing.
6. **Finish on the phone**: enable Developer Mode and trust the developer (below).

> **Your Apple ID password** goes from your PC straight to Apple's sign-in servers and never passes through a Navetta server. With "Remember" checked it is kept in Windows Credential Manager and used only to re-sign before the app expires; otherwise it isn't stored.
>
> **The outside servers used at sign-in**: Apple also requires device identification data (anisette) at sign-in, normally produced by a Mac or iTunes. The installer gets it from public servers run by the SideStore community and others. **These servers never receive your Apple ID or password.** They are third-party services, though, so if none of them can be reached you can't sign in for a while; see [Troubleshooting](../troubleshooting/).

## Developer Mode (iOS 16+)

Settings → Privacy & Security → Developer Mode → on, restart, then confirm. If the option is missing, press "I can't find this setting" in the installer.

## Trust the developer

Settings → General → VPN & Device Management → your Apple ID → Trust.

## Afterwards

The installer stays in the Windows notification area and starts in the background when the PC starts. As long as **the PC is on and the iPhone is on the same Wi-Fi**, it re-signs the app before it expires and installs new versions the developer publishes. See [automatic re-signing](../auto-refresh/).

To install another app, open the installer and press "Install another app". The installer checks for its own updates too.

## Already using SideStore?

The download page has "Add to SideStore" under Advanced, or paste the source URL (the download page address followed by `apps.json`) in SideStore → Sources.
