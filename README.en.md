<p align="center">
  <img src="installer/icon.svg" alt="OpenShip" width="112" />
</p>

<h1 align="center">OpenShip</h1>

<p align="center">
  <strong>Ship your Flutter app to iPhone, Android and the web — no Mac, no Apple developer fee.</strong><br />
  Push one Git tag to release everywhere. iPhone users plug in once, then the app re-signs and updates itself.
</p>

<p align="center">
  <a href="https://github.com/doraeyi/openship/actions/workflows/ci.yml"><img src="https://github.com/doraeyi/openship/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/doraeyi/openship/releases/latest"><img src="https://img.shields.io/github/v/release/doraeyi/openship" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue" alt="License" /></a>
  <a href="https://doraeyi.github.io/openship/en/"><img src="https://img.shields.io/badge/docs-en%20%7C%20zh--TW-informational" alt="Docs" /></a>
</p>

<p align="center">
  <a href="README.md">繁體中文</a> · <strong>English</strong> · Docs: <a href="https://doraeyi.github.io/openship/en/">English</a> · <a href="https://doraeyi.github.io/openship/zh-TW/">繁體中文</a>
</p>

> **Status: v0.3, early release.** The release pipeline is built end to end in CI with a sample app, and iPhone installs work on real devices. Automatic re-signing over Wi‑Fi and developer signing are still being tested. Feedback and bug reports are welcome.

---

## Why OpenShip

### 🚀 One tag, every platform

Push `v1.0.0` and about 15 minutes later you have a signed Android APK, an iOS IPA, a web app, and a download page that shows each visitor the right way to install. Everything runs on GitHub Actions, free for public repos. No server to run, no Mac to buy.

### 📱 Free iPhone installs, without SideStore or a VPN

Without Apple's $99/year developer program, your app can't go on the App Store or TestFlight. OpenShip's Windows installer lets each user sign the app **with their own free Apple ID** and installs it straight onto their iPhone:

- Plug in USB → sign in with Apple ID → paste the download page URL → click Install. About 5 minutes.
- **Only your app** ends up on the phone. No SideStore, AltStore or VPN app needed.
- The password goes directly to Apple, never through a third-party server.

### 🔄 Automatic re-signing and updates

Free signatures expire every 7 days, which is why most people give up on sideloading. After installing, the OpenShip installer stays in the Windows system tray:

- When the iPhone and the PC are on the same Wi‑Fi, it **re-signs the app before it expires**. The user does nothing.
- When you publish a new version, it **updates the app** during the next re-sign.
- The "My apps" page shows how many days each app has left and sends a notification when one is about to expire.
- The installer keeps itself up to date too.

### 🧑‍💻 Developer signing: users don't need their own PC (experimental)

If you'd rather not have users sign the app themselves, your own PC can sign it every week. Each iPhone is installed once over USB in the OpenShip signing station on your PC (an iPhone limit), and from then on users tap "Install or update directly" on the download page to update. **No PC and no Apple ID on their side.** The station re-signs before the signature expires and whenever you publish a new version. It suits small groups who can meet in person; see [Developer signing](https://doraeyi.github.io/openship/en/dev/developer-signing/). Flutter apps can also add the [`openship_update` package](https://doraeyi.github.io/openship/en/dev/in-app-update/) so the app reminds users itself and they update with one tap inside it.

### Compared with other options

| | App Store / TestFlight | SideStore / AltStore | **OpenShip** |
| --- | --- | --- | --- |
| Developer cost | $99 per year | Free | **Free** |
| Developer needs a Mac | Yes | Depends | **No** |
| What's on the phone | Just the app | SideStore + a VPN app | **Just the app** |
| 7-day re-signing | Not needed | User refreshes in SideStore | **PC re-signs automatically** |
| Android, web app, download page | Separate work | Not included | **Built together** |

## Features

Push a tag (for example `v1.0.0`) and within about 15 minutes GitHub Actions produces:

| Platform | Output | How users install |
| --- | --- | --- |
| Android | Signed APK | Straight from the download page |
| iOS | Unsigned IPA plus an app source (`apps.json`, also readable by SideStore/AltStore) | The OpenShip installer signs it with the user's own Apple ID, then re-signs and updates it before it expires |
| Web | PWA | Open in a browser or add to the home screen |
| Download page | Static site on GitHub Pages | Shows the right install option per device; desktops get a QR code |

Also included:

- **Version sync**: the tag's version is written into `pubspec.yaml`, `Info.plist` and `build.gradle`, and the build number is derived from it.
- **Release history**: `apps.json` and the download page list past versions and their release notes.
- **Pre-release checks**: `openship validate` compares the bundle id in your config with the native projects, so users don't silently stop receiving updates.
- **Expiry reminder**: the sample app shows a reminder screen before its signature expires.
- **English and Chinese**: the download page follows the language in `openship.yaml`, the docs site is available in both, and the installer follows the Windows display language (switchable in Settings).

## How it works

```
Developer pushes a tag
  └─ GitHub Actions (free for public repos)
       ├─ ubuntu: flutter build apk → sign with apksigner
       ├─ macOS : flutter build ios --no-codesign → package IPA
       ├─ ubuntu: flutter build web → PWA
       └─ publish: GitHub Release + apps.json + download page → GitHub Pages

Users
  ├─ Android: download page → install the APK
  ├─ iPhone : install once over USB with the OpenShip installer → re-signed and updated automatically over Wi‑Fi
  └─ Others : open the web app
```

An IPA that hasn't been signed through Apple can't run on an iPhone. That is the one iOS rule nobody can get around. OpenShip lets every user sign the app on their own Windows PC with their own free Apple ID, and the installer re-signs it before it expires. People who already use [SideStore](https://github.com/SideStore/SideStore) can add the same source there instead.

## Quick start

### Requirements

- Windows (macOS and Linux work too) with [Flutter](https://docs.flutter.dev/get-started/install) and Git
- A **public** GitHub repo, so the macOS runner that builds iOS is free
- In the repo, set **Settings → Pages → Source** to **GitHub Actions**, and under **Settings → Environments → github-pages** allow deployments from `v*` tags (by default GitHub only allows the default branch; see [Your first release](https://doraeyi.github.io/openship/en/dev/getting-started/))

### 1. Add the workflow

Create `.github/workflows/release.yml` in your Flutter project:

```yaml
name: Release
on:
  push:
    tags: ["v*"]
permissions:
  contents: write
  pages: write
  id-token: write
jobs:
  release:
    uses: doraeyi/openship/.github/workflows/release.yml@v0
    secrets: inherit
```

`@v0` always uses the latest 0.x release. To pin a version, use something like `@v0.2.1`.

### 2. Add a config file

Create `openship.yaml` in the project root. Generate it with `openship init`, or start from [`template-repo/openship.yaml`](template-repo/openship.yaml):

```yaml
app:
  name: My App
  bundle_id: com.example.myapp        # must match the iOS project
  android_package: com.example.myapp  # must match the Android applicationId
  developer: Your Name
  description: |
    What this app does.
  icon: web/icons/Icon-512.png

platforms: [android, ios, web]
```

Every field is described in [openship.yaml reference](https://doraeyi.github.io/openship/en/dev/configuration/).

### 3. Release

```bash
git tag v1.0.0
git push origin v1.0.0
```

When it finishes:

| Output | Where |
| --- | --- |
| APK, IPA | GitHub Release `v1.0.0` |
| Download page | `https://<user>.github.io/<repo>/` |
| App source | `https://<user>.github.io/<repo>/apps.json` |
| Web app | `https://<user>.github.io/<repo>/app/` |

Step by step: [Developers: your first release](https://doraeyi.github.io/openship/en/dev/getting-started/).

### Android signing (recommended)

Add these secrets under **Settings → Secrets and variables → Actions** so the APK is signed with your real key:

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | The keystore file, base64-encoded |
| `ANDROID_KEYSTORE_PASSWORD` | Keystore password |
| `ANDROID_KEY_ALIAS` | Key alias |
| `ANDROID_KEY_PASSWORD` | Key password (can be omitted if it matches the keystore password) |

Releases work without them, but use a debug key. If you switch to a real key later, users have to uninstall the old version first. See [Android signing](https://doraeyi.github.io/openship/en/dev/android-signing/).

## Downloads

From [Releases](https://github.com/doraeyi/openship/releases/latest):

| File | Purpose |
| --- | --- |
| `OpenShip.Installer_<version>_x64-setup.exe` | Windows installer for iPhone users: installs apps and re-signs them automatically (self-updating since 0.1.5) |
| `latest.json` | Version info the installer uses to update itself |
| `openship-x86_64-pc-windows-msvc.zip` | CLI for Windows |
| `openship-aarch64-apple-darwin.tar.gz` | CLI for macOS (Apple Silicon) |
| `openship-x86_64-apple-darwin.tar.gz` | CLI for macOS (Intel) |
| `openship-x86_64-unknown-linux-gnu.tar.gz` | CLI for Linux |

The CLI is a single executable: extract it into a folder on your `PATH`. The release workflow downloads the CLI on its own, so you only need it locally for checks.

## CLI

| Command | What it does |
| --- | --- |
| `openship init` | Create `openship.yaml` |
| `openship validate` | Check the config and icons, and that bundle ids match the native projects |
| `openship version` | Derive version and build number from a tag; `--sync` writes them into the Flutter project |
| `openship source` | Generate a SideStore/AltStore source, keeping past versions |
| `openship site` | Generate download page data and copy icons and screenshots |
| `openship devices` | List iPhones connected over USB |
| `openship pair` | Create a SideStore pairing file |
| `openship dev ios` | (Experimental) Build and install to an iPhone from Windows, wrapping [xcross](https://github.com/arxdeus/xcross) or [xtool](https://github.com/xtool-org/xtool) |
| `openship doctor` | Check the local development setup |

## Limitations

These come from iOS sideloading itself, and OpenShip can't remove them:

- Apps signed with a free Apple ID **expire after 7 days**. The installer re-signs them, but the PC has to be on and the iPhone has to share its Wi‑Fi (or be plugged in) at least once every 7 days.
- A free Apple ID can have at most **3** self-signed apps installed at a time.
- Users need a Windows PC. Those without one can use the web app.
- Building for iOS needs a macOS runner, so the repo has to be public to do it for free.

## Repository layout

```
openship/
├─ .github/workflows/      # release.yml (called by your repo), ci, docs, release-tools
├─ crates/openship-core/   # shared core: config, version sync, source generation, usbmuxd, pairing files
├─ cli/                    # the openship CLI
├─ installer/              # Windows installer (Tauri 2)
├─ site-template/          # download page template (Astro)
├─ udid-service/           # optional web registration service for developer signing (Cloudflare Workers)
├─ packages/openship_update/ # Flutter package: in-app update prompts for developer-signed apps
├─ docs/                   # English and Chinese docs site (Astro)
├─ examples/flutter-hello/ # sample app; CI runs the full release flow with it
├─ template-repo/          # OpenShip files for the new-project template
└─ scripts/                # workflow scripts, template assembly, local release simulation
```

## Development

You need Rust (stable), Node.js 22 and Flutter.

```bash
cargo test --workspace                     # Rust: core, CLI, installer
(cd site-template && npm ci && npm test)   # download page
(cd installer && npm ci && npm test)       # installer front end
(cd examples/flutter-hello && flutter test)
bash scripts/e2e-publish.sh                # simulate two releases with fake IPAs and check apps.json and the download page
```

Run the installer with `cd installer && npm run tauri dev`. After changing `installer/icon.svg`, run `npx tauri icon icon.svg` in the `installer` folder to regenerate every icon size (it also creates `android` and `ios` folders you can delete).

The installer's update files are signed with `TAURI_SIGNING_PRIVATE_KEY`, and the private key lives only in GitHub Secrets. For a local `npm run tauri build`, set `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` first. `tauri dev` doesn't need them.

To release OpenShip itself, bump `version` in `Cargo.toml` (and the `openship-core` version that `cli` and `installer` depend on), then push a matching tag such as `v0.2.0`. CI checks that they match, builds the CLI for every platform and the installer, and moves the `v0` tag.

## Principles

OpenShip only uses mechanisms Apple and Google allow:

- It never relays anyone's Apple ID credentials. The installer signs in to Apple directly from the user's own PC, without any OpenShip server in between. If the user ticks "remember", the password is stored only in Windows Credential Manager on their PC and used only for re-signing.
- No enterprise certificates, exploits or jailbreaks.
- No Xcode, iOS SDK or Apple firmware bundled in the repo or the installer.
- No central store. Each app belongs to its developer, and the download page links to the source code and commit.

## Acknowledgements

The installer's signing and install flow is based on [iloader](https://github.com/nab138/iloader) and uses [isideload](https://github.com/nab138/isideload) and [idevice](https://github.com/jkcoxson/idevice), all MIT licensed.

## Contributing

Issues and pull requests are welcome. Beginner-friendly tasks, such as translating docs or styling the download page, are labeled `good first issue`. Please run the tests above before opening a PR.

## License

[Apache License 2.0](LICENSE)
