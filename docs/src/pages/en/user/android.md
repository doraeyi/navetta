---
layout: ../../../layouts/Doc.astro
title: Install the APK on Android
description: 'Install and update the APK from the download page on Android, and what to do about "unverified developer" or package conflict messages.'
---

1. Tap **Download APK** on the app's download page.
2. Open the downloaded file.
3. The first time, Android asks whether this browser may install unknown apps. Allow it and tap **Install**.

For updates, install the new APK over the old one; data is kept.

**"Unverified developer"**: Google is rolling out developer verification (some countries from September 2026, worldwide in 2027). Follow the advanced steps on screen or use `adb install app.apk`.

**"Package conflicts with an existing package"**: the new version uses a different signing key. Uninstall the old version first (its data will be removed).
