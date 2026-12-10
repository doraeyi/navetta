---
layout: ../../../layouts/Doc.astro
title: Developer signing
description: 'Use your own PC as a signing station that re-signs your iOS IPA automatically. After one USB install, iPhone users update with one tap, with no Mac and no Apple ID of their own.'
---

Normally each iPhone user signs the app with their own Windows PC and Apple ID. In developer signing mode, **the developer signs it every week**: each iPhone is installed once over USB on the developer's PC, and after that users tap "Install or update directly" on the download page to update. **Users don't need their own PC or Apple ID.**

| | Users sign it (default) | Developer signing |
| --- | --- | --- |
| Users need | A Windows PC and an Apple ID | Just the iPhone |
| First install | Over USB on the user's PC | Once over USB on the developer's PC |
| Every 7 days | The user's PC re-signs automatically | The developer's PC re-signs; users tap the button again |
| Developers need | Nothing extra | An always-on Windows PC and an Apple ID used only for signing |

> **Why the first install needs USB**: in testing, if the iPhone has no app from this developer yet, installing a free-account-signed app from a web link fails ("Unable to install, try again later"). After one install over USB, the web link can update it. If the user deletes the app, it needs USB again.

> **Limits**: this uses a free Apple ID's development signing to distribute to other people. Free accounts can only register a limited number of devices, it isn't what Apple designed them for, and Apple may lock the account. It suits classmates, clubs and small teams who can meet in person. For many users or long-term reliability, use TestFlight with a paid account.

## How it works

```
Developer pushes a tag ─→ GitHub Actions builds the IPA, download page, manifest.plist and signing.json
                                   │
Navetta signing station on the developer's PC ←─┘ reads signing.json
  ├─ Install over USB: register the iPhone → re-sign and upload to the "signed" GitHub release → install over USB
  └─ Every 5 days, or when there's a new version: re-sign and upload automatically

User's iPhone
  ├─ First time: installed over USB on the developer's PC
  └─ After that: download page "Install or update directly" → downloads the signed IPA from the GitHub release
```

## 1. Create an Apple ID just for signing

Create a new Apple ID at [appleid.apple.com](https://appleid.apple.com/) and **use it only for the signing station**.

A free Apple ID can only have **one** signing certificate at a time. If the signing station shares an account with "My apps" or another tool, they revoke each other's certificates and apps suddenly stop opening.

## 2. Create a GitHub token

On GitHub, go to **Settings → Developer settings → Fine-grained tokens** and create a token:

- **Repository access**: only this app's repo
- **Permissions**: Contents "Read and write" (to upload the signed IPA). If you use the optional UDID service below, add Issues "Read and write"
- **Expiration**: 1 year is a good choice; replace it when it expires

## 3. Set up the signing station and get the Team ID

1. Install [Navetta](https://github.com/doraeyi/navetta/releases/latest) on the developer's Windows PC. On first launch choose "I'm a developer setting up signing"; if you've used it before, turn on "Show developer tools" in Settings and a "Developer" section appears in the sidebar.
2. In "Station settings", enter the download page URL, the GitHub token and the signing Apple ID and password, then click "Save and sign in".
3. The "Signing status" page shows the Apple ID's **Team ID** (10 letters and digits) and the settings to add to navetta.yaml.

## 4. Update navetta.yaml and release

```yaml
ios:
  developer_signing:
    team_id: ABCDE12345     # Team ID from step 3
    # release_tag: signed   # release that holds the signed IPA, default "signed"
```

Push a new version tag. After it's published, the download page's iPhone section shows "Install or update directly". Go back to the "Signing status" page and click "Sign and upload now". From then on, the top of that page tells you whether anything needs doing: a blue button only appears when it does.

## 5. Install on each iPhone over USB once

1. Connect the user's iPhone to the signing station's PC over USB and unlock it. Tap "Trust" when the iPhone asks.
2. Click "Install over USB" in the sidebar, find the iPhone in the list and click **"Install over USB"**. The station registers the iPhone, re-signs and uploads, then installs over USB.
3. Before opening the app the first time, trust the developer in Settings → General → VPN & Device Management on the iPhone and turn on Developer Mode when asked.

From then on the station stays in the system tray: it re-signs on day 5 (free signing expires after 7 days) and whenever you publish a new version.

## What users do

1. First time: hand the iPhone to the developer to install over USB.
2. Within every 7 days, open the download page in Safari, tap "Install or update directly", then "Install". **There's no prompt after that**; the app updates in the background on the Home Screen.

So users don't have to remember the download page, add [in-app update prompts](../in-app-update/) to your app: it reminds them, and they tap Update inside the app.

## Optional: UDID service

`udid-service/` is a small Cloudflare Workers service that lets users install a profile on a web page and send an iPhone registration request (opened as a GitHub issue) for the signing station to approve. Since the first install needs USB anyway, and installing over USB registers the iPhone automatically, **most setups don't need it**. See [udid-service/README.md](https://github.com/doraeyi/navetta/tree/main/udid-service) to deploy it, and put its URL in `ios.developer_signing.udid_service`.

## FAQ

**Does the signing PC have to stay on?**
It has to be on and online at least once every 7 days so the station can re-sign. If it misses the window, users' apps stop opening until the station re-signs and they tap the button again (the app is still on the phone, so no USB needed).

**What about two-factor codes?**
The station opens a window for you to enter the code. Apple asks again from time to time, so the signing Apple ID must be able to receive codes.

**"Unable to install" after tapping "Install or update directly"?**
Usually the app isn't on this iPhone (first time, or it was deleted). Install it over USB once first.
