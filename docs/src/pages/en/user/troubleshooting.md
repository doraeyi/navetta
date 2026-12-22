---
layout: ../../../layouts/Doc.astro
title: Troubleshooting
description: 'Common iPhone sideloading problems: the 3-app limit, running out of App IDs, apps that won''t open, re-signing that doesn''t happen, untrusted developer, iPhone not detected.'
---

## Only 3 apps

A free Apple ID can have **3** self-signed apps on the phone (SideStore counts as one if you use it). Delete one you don't need, then press "Stop re-signing" for it in the installer.

## Out of App IDs (10 per week)

Each free Apple ID can register **10 App IDs every 7 days**. Apps with extensions use more than one. Wait for the weekly reset. Re-signing the same app doesn't use more.

## The app opens and closes immediately

The signature has probably expired. Connect the iPhone by USB, open the installer's My apps and press "Re-sign now". Your data is kept.

## It didn't re-sign automatically

1. Is the PC on, with the Navetta icon in the notification area?
2. Are the iPhone and PC on the same Wi-Fi? Some office or school networks block devices from seeing each other; use the USB cable instead.
3. Does My apps show why the last attempt failed?
4. After an iOS update or resetting trust, connect by USB once and tap Trust again.

## "Windows protected your PC" when running the installer

The installer isn't code-signed by Microsoft yet, so SmartScreen blocks the first run. Make sure it came from [Navetta Releases](https://github.com/doraeyi/navetta/releases/latest), then choose **More info → Run anyway**. Automatic updates won't show this again.

## 503 or "sign-in helper server" errors

The sign-in helper (anisette) servers produce the device data Apple asks for at sign-in. They are run by the SideStore community and others, and the installer tries four of them in turn. This error usually means Apple or these servers are busy, or there were too many sign-ins in a short time. Wait 15-30 minutes before trying again; repeated attempts can get the account temporarily locked.

## "Environment mismatch" (-29004) when signing in

Apple rejected the sign-in identification data stored on the PC. Your email and password are not the problem. Recent versions of the installer reset this data and try other servers automatically, and may ask for a verification code again.

If it still fails, update Navetta to the latest version and wait a while before trying again; repeated attempts can get the account temporarily locked.

## "Untrusted developer"

Settings → General → VPN & Device Management → your Apple ID → Trust.

## No "Developer Mode" setting

It appears after a self-signed app is installed. In the installer's "Set up the iPhone" step, press "I can't find this setting". iOS 15 and earlier don't have it.

## The installer can't see the iPhone

Try another cable (some only charge), unlock the phone and tap Trust, make sure Apple Devices or iTunes is installed, and restart.

## Prefer not to sideload

If the app has a web version, open it in Safari and use Share → Add to Home Screen. It never expires, and it works without a Windows PC.
