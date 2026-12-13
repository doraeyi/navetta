---
layout: ../../../layouts/Doc.astro
title: Automatic re-signing
description: 'Apps signed with a free Apple ID expire every 7 days. The Navetta installer re-signs and updates them before they expire; this page explains how and how to see the days left.'
---

Apps signed with a free Apple ID **expire after 7 days** and won't open afterwards. The Navetta installer re-signs them before that happens.

## How it works

- After installing an app, the installer stays in the Windows notification area and starts in the background with Windows.
- Every 15 minutes it checks. Once an app is 5 days old and the iPhone is reachable (**same Wi-Fi** or USB), it is re-signed.
- New versions from the developer are installed during re-signing.
- You get a notification when it succeeds, and a reminder if there's less than a day left.

All you need: **keep the PC on and let the phone join the same Wi-Fi.**

## My apps

Click the Navetta icon in the notification area to see how many days each app has left and whether the phone is connected, or press "Re-sign now". The right-click menu has "Re-sign now" too.

## Notes

- Automatic re-signing needs the Apple ID to be remembered ("Remember" when signing in). Otherwise open the installer, sign in and press "Re-sign now" before the app expires.
- Turning off "Start in the background" or choosing Quit from the menu stops automatic re-signing.
- The phone must be connected by USB once so the installer can turn on its Wi-Fi connection.
- If Apple asks for a two-factor code again, the installer opens its window and asks for it.

## How many days are left

- Open "My apps" in the installer.
- Apps built from the Navetta template show a reminder on screen shortly before they expire.

## With SideStore

SideStore users can create a daily Shortcuts automation that runs SideStore's "Refresh All Apps". It needs SideStore's VPN app running and the phone on Wi-Fi.
