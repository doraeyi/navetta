---
layout: ../../../layouts/Doc.astro
title: Troubleshooting
---

## Only 3 apps

A free Apple ID can have **3** active sideloaded apps, and **SideStore itself is one of them**. Deactivate apps you aren't using in SideStore → My Apps; data is kept.

## Out of App IDs (10 per week)

Each free Apple ID can register **10 App IDs every 7 days**. Apps with extensions use more than one. Wait for the weekly reset, or skip app extensions when installing.

## The app opens and closes immediately

The signature has probably expired. Open SideStore → My Apps → refresh, then set up [automatic refresh](../auto-refresh/).

## SideStore refresh fails

1. Is SideStore's VPN app running?
2. Is the phone online?
3. Is the pairing file still valid? After an iOS update or resetting trust, reinstall SideStore with the installer to put a fresh one in place.

## "Untrusted developer"

Settings → General → VPN & Device Management → your Apple ID → Trust.

## No "Developer Mode" setting

It appears only after a computer or SideStore has talked to the phone. Finish installer step 2 first. iOS 15 and earlier don't have it.

## The installer can't see the iPhone

Try another cable (some only charge), unlock the phone and tap Trust, make sure Apple Devices or iTunes is installed, and restart.

## Prefer not to sideload

If the app has a web version, open it in Safari and use Share → Add to Home Screen. It never expires.
