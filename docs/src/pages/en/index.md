---
layout: ../../layouts/Doc.astro
title: OpenShip documentation
description: Write once on Windows, push one tag, ship Android, iOS and a PWA
---

OpenShip lets solo developers who only have Windows ship one Flutter codebase to every platform with a single git tag:

- **Android**: a signed APK on GitHub Releases
- **iOS**: an unsigned IPA plus a SideStore source; each user signs it on their own phone with their own Apple ID
- **Web (PWA)**: for iPhone users who prefer not to sideload
- **Download page**: shows the right install option for each phone

No Mac and no US$99/year Apple membership required.

## For developers

1. [First release](dev/getting-started/)
2. [Android signing](dev/android-signing/)
3. [openship.yaml reference](dev/configuration/)
4. [Local iOS builds on Windows](dev/local-ios/) (experimental)

## For app users

- iPhone: [install SideStore](user/install-sidestore/) → [automatic refresh](user/auto-refresh/) → [troubleshooting](user/troubleshooting/)
- Android: [install the APK](user/android/)

## What OpenShip never does

- Store, proxy or forward anyone's Apple ID credentials (the installer signs in to Apple directly from the user's own PC)
- Use enterprise certificates, exploits or jailbreaks
- Redistribute Xcode, the iOS SDK or any other Apple files
- Support paid apps or in-app purchases; use the App Store for those
