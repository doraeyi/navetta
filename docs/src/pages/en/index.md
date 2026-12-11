---
layout: ../../layouts/Doc.astro
title: 'Navetta: ship it the day you finish it'
seoTitle: 'Navetta: release Flutter apps to iOS, Android and web in one step, sign iOS IPAs without a Mac'
description: 'Push one Git tag to release an Android APK, an iOS IPA and a web app together. No Mac and no Apple developer fee: sign with a free Apple ID and re-sign automatically, with signing keys and accounts kept on your own PC.'
home: true
---

With AI, building an app takes days. What slows you down is everything after: signing the Android build, needing a Mac and $99 a year for iOS, signing the IPA, making a download page, free signatures expiring every 7 days, and users who don't know how to update.

**Navetta connects the whole path from deploy to release.** Push a git tag, and about 15 minutes later you have:

- **Android**: a signed APK in a GitHub Release
- **iOS**: the IPA and a way to install it. Users sign with their own free Apple ID, or your PC signs it for everyone as a signing station
- **Web app (PWA)**: for anyone who'd rather not sideload
- **Download page**: shows the right install method for each phone, with a QR code on desktop

No Mac, and no $99 a year to Apple.

> **About the name**: Navetta (na-VET-ta) is Italian for a shuttle boat, and also for the shuttle that runs back and forth on a loom. In Venice nobody needs to sail their own boat: the shuttle carries people and goods across, on time, every day. You build the app; Navetta delivers every version to your users on time, and comes back every 7 days to re-sign it.

## Signing keys and accounts stay on your PC

- Apple IDs sign in directly with Apple, never through a Navetta server; a remembered password is kept only in Windows Credential Manager
- The only outside service is the community-run sign-in helper (anisette), which supplies the device data Apple requires and never sees your credentials
- iOS signing certificates are created and used on your own PC; private keys are never uploaded
- Android signing keys live in your own repo's GitHub Secrets
- Installer updates are signed and verified before they install
- No enterprise certificates, exploits or jailbreaks

## Nothing to babysit after release

- **Automatic re-signing**: free signatures expire every 7 days; Navetta re-signs before they do and updates the app when you publish
- **Developer signing station**: your PC signs every week, and users update with one tap on the download page, with no PC or Apple ID of their own. Best for small groups such as classmates, clubs and small teams
- **In-app update prompts**: add the [`navetta_update`](dev/in-app-update/) package to a Flutter app and it prompts users when a new version or signature is ready; one tap installs it

## Common misconceptions

- **"So it only works on my own phone?"** Depends on the mode. When users sign it themselves, each person installs on their own iPhone with their own Apple ID. With the developer signing station, you sign for classmates and friends, and they need no PC and no Apple ID.
- **"Does the app stop working once I leave my home network?"** No. A signed app opens anywhere, with or without a network. A connection only matters for re-signing:
  - Users signing themselves: be on the same Wi‑Fi as the PC (or plugged in over USB) once within 7 days. Re-signing starts after day 5.
  - Developer signing station: users update from the download page on any network, as long as your PC is on and online at least once every 7 days.
- **"If it goes 7 days without re-signing, is my data gone?"** No. The app just won't open for a while. Your data stays, and it comes back once it's re-signed.

## For developers

1. [First release](dev/getting-started/): from the template to your first version
2. [Android signing](dev/android-signing/): create a keystore and set the GitHub secrets
3. [Developer signing](dev/developer-signing/): users need no PC and no Apple ID
4. [In-app update prompts](dev/in-app-update/): remind users to update inside your app
5. [navetta.yaml reference](dev/configuration/): what each field means
6. [Local iOS builds on Windows](dev/local-ios/): build and install on an iPhone without the cloud (experimental)

## For app users

- iPhone: [Install the app](user/install-sidestore/) → [Automatic re-signing](user/auto-refresh/) → [Troubleshooting](user/troubleshooting/)
- Android: [Install the APK](user/android/)

## What Navetta doesn't do

- Store, proxy or forward anyone's Apple ID credentials
- Use enterprise certificates, exploits or jailbreaks
- Distribute Xcode, the iOS SDK or other Apple files
- Support paid apps or in-app purchases: use the App Store for those
