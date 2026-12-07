---
layout: ../../../layouts/Doc.astro
title: Developer signing
---

Normally each iPhone user signs the app with their own Windows PC and Apple ID. In developer signing mode, **the developer signs it every week** and users tap "Install directly" on the download page. **No PC, no VPN and no Apple ID needed on the user's side.**

| | Users sign it (default) | Developer signing |
| --- | --- | --- |
| Users need | A Windows PC and an Apple ID | Just the iPhone |
| Every 7 days | The user's PC re-signs automatically | The developer's PC re-signs; users tap Install again |
| Developers need | Nothing extra | An always-on Windows PC and an Apple ID used only for signing |
| First install | Install over USB | Register the iPhone first; install after the developer approves |

> **Limits**: this uses a free Apple ID's development signing to distribute to other people. Free accounts can only register a limited number of devices, it isn't what Apple designed them for, and Apple may lock the account. It suits classmates, clubs and small teams. For many users or long-term reliability, use TestFlight with a paid account.

## How it works

```
Developer pushes a tag ─→ GitHub Actions builds the IPA, download page, manifest.plist and signing.json
                                   │
OpenShip signing station on the developer's PC ←─┘ reads signing.json
  ├─ Every 5 days, or when there's a new version: download IPA → sign with the signing Apple ID → upload to the "signed" GitHub release
  └─ Every hour: read iPhone registration requests from GitHub issues and notify the developer

User's iPhone
  ├─ First time: download page "Register this iPhone" → install profile → send request (opens an issue)
  └─ After approval: download page "Install directly" → the iPhone downloads the signed IPA from the GitHub release
```

## 1. Create an Apple ID just for signing

Create a new Apple ID at [appleid.apple.com](https://appleid.apple.com/) and **use it only for the signing station**.

A free Apple ID can only have **one** signing certificate at a time. If the signing station shares an account with "My apps" or another tool, they revoke each other's certificates and apps suddenly stop opening.

## 2. Create a GitHub token

On GitHub, go to **Settings → Developer settings → Fine-grained tokens** and create a token:

- **Repository access**: only this app's repo
- **Permissions**: Contents "Read and write", Issues "Read and write"

The signing station (uploads, requests) and the UDID service (opens request issues) both use this token.

## 3. Set up the signing station and get the Team ID

1. Install [OpenShip](https://github.com/doraeyi/openship/releases/latest) on the developer's Windows PC and click "For developers: signing station" in the sidebar.
2. Enter the download page URL, the GitHub token and the signing Apple ID and password, then click "Save and sign in".
3. The station shows the Apple ID's **Team ID** (10 letters and digits).

## 4. Deploy the UDID service

iPhones don't let web pages read the UDID. The only way is a profile the user installs, after which iOS sends the UDID back. OpenShip includes a small Cloudflare Workers service for this; the free plan is enough.

```powershell
cd udid-service
```

Edit `REPO`, `APP_NAME` and `PAGE_URL` in `wrangler.toml`, then:

```powershell
npx wrangler login
```

```powershell
npx wrangler secret put GITHUB_TOKEN
```

```powershell
npx wrangler deploy
```

You get a URL like `https://openship-udid.<your-account>.workers.dev`.

## 5. Update openship.yaml and release

```yaml
ios:
  developer_signing:
    team_id: ABCDE12345                                   # Team ID from step 3
    udid_service: https://openship-udid.example.workers.dev  # URL from step 4
    # release_tag: signed                                 # release that holds the signed IPA, default "signed"
```

Push a new version tag. After it's published, the download page's iPhone section shows "Install directly" and "Register this iPhone".

Go back to the signing station and click "Sign and upload now". Users can install once the first signing finishes. From then on the station stays in the system tray:

- Re-signs on day 5 (free signing expires after 7 days)
- Re-signs when you publish a new version
- Notifies you about new iPhone requests; "Approve" registers the device, re-signs and replies to the request

## What users do

1. Open the download page in Safari on the iPhone, tap "Register this iPhone", install the profile and send the request.
2. Wait for the developer to approve it.
3. Go back to the download page and tap "Install directly". After the first install, trust the developer in Settings → General → VPN & Device Management and turn on Developer Mode when asked.
4. Within every 7 days, tap "Install directly" again to get the newly signed build.

## FAQ

**Does the signing PC have to stay on?**
It has to be on and online at least once every 7 days so the station can re-sign. If it misses the window, users' apps stop opening until the station re-signs and they install again.

**What about two-factor codes?**
The station opens a window for you to enter the code. Apple asks again from time to time, so the signing Apple ID must be able to receive codes.

**"Unable to install" on the iPhone?**
Usually the iPhone isn't registered yet, or it was registered after the last signing. Check that the request was approved and that the "Signed" time is after the approval.
