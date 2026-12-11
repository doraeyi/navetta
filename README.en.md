<p align="center">
  <img src="installer/icon.svg" alt="Navetta" width="112" />
</p>

<h1 align="center">Navetta</h1>

<p align="center">
  <strong>Ship your app the day you finish it. iPhone, Android and web in one release, with signing keys that never leave your hands.</strong><br />
  No Mac and no Apple developer fee. Push a Git tag and your app reaches every user, then keeps itself signed and up to date.
</p>

<p align="center">
  <a href="https://github.com/doraeyi/navetta/actions/workflows/ci.yml"><img src="https://github.com/doraeyi/navetta/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/doraeyi/navetta/releases/latest"><img src="https://img.shields.io/github/v/release/doraeyi/navetta" alt="Release" /></a>
  <a href="https://pub.dev/packages/navetta_update"><img src="https://img.shields.io/pub/v/navetta_update?label=navetta_update" alt="pub.dev" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue" alt="License" /></a>
  <a href="https://doraeyi.github.io/navetta/en/"><img src="https://img.shields.io/badge/docs-zh--TW%20%7C%20en-informational" alt="Docs" /></a>
</p>

<p align="center">
  <a href="README.md">繁體中文</a> · <strong>English</strong> · Docs: <a href="https://doraeyi.github.io/navetta/zh-TW/">繁體中文</a> · <a href="https://doraeyi.github.io/navetta/en/">English</a>
</p>

> **Status: v0.4, early release.** The release pipeline is built end to end in CI with a sample app, and iPhone installs, developer signing and web updates are tested on real devices. Feedback and bug reports are welcome.

---

## Writing apps got fast. Shipping them didn't.

With AI, one person can build an app in a few days. The hard part is everything after: signing the Android build, needing a Mac and $99 a year for iOS, signing the IPA, making a download page, free signatures expiring every 7 days, and users who don't know how to update.

Navetta connects all of it, from pushing a tag, to the app on your users' phones, to re-signing and updating it every week.

## About the name

**Navetta** (na-VET-ta) is Italian, and it has two meanings:

- **A shuttle boat.** In Venice the canals are the streets. Nobody needs to sail their own boat: water shuttles run on a timetable and carry people and goods across, on time, every day.
- **A loom shuttle.** It passes back and forth between the threads and weaves them into cloth.

Both describe what Navetta does. You don't have to learn signing, certificates and packaging yourself. Push a tag and Navetta carries each version along a fixed route to iPhone, Android and the browser, then comes back every 7 days to re-sign it, going back and forth between you and your users.

## Why Navetta

### 🚀 From deploy to release with one tag

Push `v1.0.0` and about 15 minutes later you have a signed Android APK, an iOS IPA, a web app (PWA), and a download page that picks the right install method for each phone. It all runs on GitHub Actions, free for public repos, with no server and no Mac.

### 🔐 Signing keys and accounts stay on your computer

Signing is the most sensitive part of releasing an app. Navetta's rule is that **none of it leaves your machine**:

- **Apple IDs sign in directly with Apple**, never through a Navetta server. With "Remember this account", the password is kept only in Windows Credential Manager.
- **The only outside service is the sign-in helper (anisette).** Apple requires device identification data at sign-in, and the installer gets it from public servers run by the SideStore community and others. They never receive your Apple ID or password, but if none of them can be reached you can't sign in for a while.
- **iOS signing certificates are created and used on your own PC.** Private keys are never uploaded to any cloud or third party.
- **Android signing keys live in your repo's GitHub Secrets** and are used only in your own Actions runs.
- **Installer updates are signed.** Each update is verified with a built-in public key before it installs.
- No enterprise certificates, exploits or jailbreaks. Only mechanisms Apple and Google allow.
- No Xcode, iOS SDK or Apple firmware bundled, and no central store: each app belongs to its developer, and the download page links to the source code and commit.

### ✍️ Sign iOS IPAs your way

- **Users sign it themselves**: the Windows installer signs with **each user's own free Apple ID**. Plug in, sign in, click Install, about 5 minutes. The phone gets only your app, with no SideStore, AltStore or VPN.
- **Developer signing station**: your PC signs every week. Each iPhone is installed over USB once; after that users update with one tap on the download page, **with no PC and no Apple ID of their own**. This uses a free Apple ID to sign for other people, which isn't what Apple designed it for, so it suits small groups such as classmates, clubs and small teams. For more users or long-term stability, use TestFlight with a paid account. See [Developer signing](https://doraeyi.github.io/navetta/en/dev/developer-signing/).

### 🔄 Automatic re-signing and updates

Free signatures expire every 7 days, which is why most people give up on sideloading. Navetta handles it in the background:

- While the iPhone is on the same Wi‑Fi as the PC, apps are **re-signed before they expire**, and updated when you publish a new version
- The signing station re-signs on day 5 and whenever you publish
- "My apps" shows how many days each app has left, with a notification when one is about to expire

### ❓ Common misconceptions

- **"So it only works on my own phone?"** Depends on the mode. When users sign it themselves, each person installs on their own iPhone with their own Apple ID. With the developer signing station, you sign for classmates and friends, and they need no PC and no Apple ID.
- **"Does the app stop working once I leave my home network?"** No. A signed app opens anywhere, with or without a network. A connection only matters for re-signing:
  - Users signing themselves: be on the same Wi‑Fi as the PC (or plugged in over USB) once within 7 days. Re-signing starts after day 5.
  - Developer signing station: users update from the download page on any network, as long as your PC is on and online at least once every 7 days.
- **"If it goes 7 days without re-signing, is my data gone?"** No. The app just won't open for a while. Your data stays, and it comes back once it's re-signed.

### 📦 In-app updates with `navetta_update`

One line in a Flutter app shows an update card when the station has re-signed or you've published a new version. Users tap Update and install it right away, without going back to the download page.

```sh
flutter pub add navetta_update
```

See [In-app update prompts](https://doraeyi.github.io/navetta/en/dev/in-app-update/). It's optional: the download page and signing station work without it.

### Compared with other options

| | App Store / TestFlight | SideStore / AltStore | **Navetta** |
| --- | --- | --- | --- |
| Developer cost | $99 a year | Free | **Free** |
| Developer needs a Mac | Yes | Sometimes | **No** |
| What's on the phone | Just the app | SideStore + VPN app | **Just the app** |
| 7-day re-signing | Not needed | Users refresh in SideStore | **PC re-signs automatically** |
| Where signing keys live | Apple | The user's phone | **Your own PC** |
| In-app update prompts | Built in | None | **`navetta_update` package** |
| Android, web app, download page | Separate work | Not included | **Built together** |

## Features

Push a tag (for example `v1.0.0`) and within about 15 minutes GitHub Actions produces:

| Platform | Output | How users install |
| --- | --- | --- |
| Android | Signed APK | Straight from the download page |
| iOS | Unsigned IPA plus an app source (`apps.json`, also readable by SideStore/AltStore) | The Navetta installer signs it with the user's own Apple ID, then re-signs and updates it before it expires |
| Web | PWA | Open in a browser or add to the home screen |
| Download page | Static site on GitHub Pages | Shows the right install option per device; desktops get a QR code |

Also included:

- **Version sync**: the tag's version is written into `pubspec.yaml`, `Info.plist` and `build.gradle`, and the build number is derived from it.
- **Release history**: `apps.json` and the download page list past versions and their release notes.
- **Pre-release checks**: `navetta validate` compares the bundle id in your config with the native projects, so users don't silently stop receiving updates.
- **Expiry reminder**: the sample app shows a reminder screen before its signature expires.
- **English and Chinese**: the download page follows the language in `navetta.yaml`, the docs site is available in both, and the installer follows the Windows display language (switchable in Settings).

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
  ├─ iPhone : install once over USB with the Navetta installer → re-signed and updated automatically over Wi‑Fi
  └─ Others : open the web app
```

An IPA that hasn't been signed through Apple can't run on an iPhone. That is the one iOS rule nobody can get around. Navetta lets every user sign the app on their own Windows PC with their own free Apple ID, and the installer re-signs it before it expires. People who already use [SideStore](https://github.com/SideStore/SideStore) can add the same source there instead.

## Quick start

### Requirements

- Windows (macOS and Linux work too) with [Flutter](https://docs.flutter.dev/get-started/install) and Git
- A **public** GitHub repo, so the macOS runner that builds iOS is free
- In the repo, set **Settings → Pages → Source** to **GitHub Actions**, and under **Settings → Environments → github-pages** allow deployments from `v*` tags (by default GitHub only allows the default branch; see [Your first release](https://doraeyi.github.io/navetta/en/dev/getting-started/))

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
    uses: doraeyi/navetta/.github/workflows/release.yml@v0
    secrets: inherit
```

`@v0` always uses the latest 0.x release. To pin a version, use something like `@v0.2.1`.

### 2. Add a config file

Create `navetta.yaml` in the project root. Generate it with `navetta init`, or start from [`template-repo/navetta.yaml`](template-repo/navetta.yaml):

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

Every field is described in [navetta.yaml reference](https://doraeyi.github.io/navetta/en/dev/configuration/).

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

Step by step: [Developers: your first release](https://doraeyi.github.io/navetta/en/dev/getting-started/).

### Android signing (recommended)

Add these secrets under **Settings → Secrets and variables → Actions** so the APK is signed with your real key:

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | The keystore file, base64-encoded |
| `ANDROID_KEYSTORE_PASSWORD` | Keystore password |
| `ANDROID_KEY_ALIAS` | Key alias |
| `ANDROID_KEY_PASSWORD` | Key password (can be omitted if it matches the keystore password) |

Releases work without them, but use a debug key. If you switch to a real key later, users have to uninstall the old version first. See [Android signing](https://doraeyi.github.io/navetta/en/dev/android-signing/).

## Downloads

From [Releases](https://github.com/doraeyi/navetta/releases/latest):

| File | Purpose |
| --- | --- |
| `Navetta_<version>_x64-setup.exe` | Windows installer for iPhone users: installs apps and re-signs them automatically (self-updating since 0.1.5). If the first run shows "Windows protected your PC", choose More info → Run anyway |
| `latest.json` | Version info the installer uses to update itself |
| `navetta-x86_64-pc-windows-msvc.zip` | CLI for Windows |
| `navetta-aarch64-apple-darwin.tar.gz` | CLI for macOS (Apple Silicon) |
| `navetta-x86_64-apple-darwin.tar.gz` | CLI for macOS (Intel) |
| `navetta-x86_64-unknown-linux-gnu.tar.gz` | CLI for Linux |

The CLI is a single executable: extract it into a folder on your `PATH`. The release workflow downloads the CLI on its own, so you only need it locally for checks.

## CLI

| Command | What it does |
| --- | --- |
| `navetta init` | Create `navetta.yaml` |
| `navetta validate` | Check the config and icons, and that bundle ids match the native projects |
| `navetta version` | Derive version and build number from a tag; `--sync` writes them into the Flutter project |
| `navetta source` | Generate a SideStore/AltStore source, keeping past versions |
| `navetta site` | Generate download page data and copy icons and screenshots |
| `navetta devices` | List iPhones connected over USB |
| `navetta pair` | Create a SideStore pairing file |
| `navetta dev ios` | (Experimental) Build and install to an iPhone from Windows, wrapping [xcross](https://github.com/arxdeus/xcross) or [xtool](https://github.com/xtool-org/xtool) |
| `navetta doctor` | Check the local development setup |

## Limitations

These come from iOS sideloading itself, and Navetta can't remove them:

- Apps signed with a free Apple ID **expire after 7 days**. The installer re-signs them, but the PC has to be on and the iPhone has to share its Wi‑Fi (or be plugged in) at least once every 7 days.
- A free Apple ID can have at most **3** self-signed apps installed at a time.
- Users need a Windows PC. Those without one can use the web app.
- Building for iOS needs a macOS runner, so the repo has to be public to do it for free.

## Repository layout

```
navetta/
├─ .github/workflows/      # release.yml (called by your repo), ci, docs, release-tools
├─ crates/navetta-core/   # shared core: config, version sync, source generation, usbmuxd, pairing files
├─ cli/                    # the navetta CLI
├─ installer/              # Windows installer (Tauri 2)
├─ site-template/          # download page template (Astro)
├─ udid-service/           # optional web registration service for developer signing (Cloudflare Workers)
├─ packages/navetta_update/ # Flutter package: in-app update prompts for developer-signed apps
├─ docs/                   # English and Chinese docs site (Astro)
├─ examples/flutter-hello/ # sample app; CI runs the full release flow with it
├─ template-repo/          # Navetta files for the new-project template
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

To release Navetta itself, bump `version` in `Cargo.toml` (and the `navetta-core` version that `cli` and `installer` depend on), then push a matching tag such as `v0.2.0`. CI checks that they match, builds the CLI for every platform and the installer, and moves the `v0` tag.

## Acknowledgements

The installer's signing and install flow is based on [iloader](https://github.com/nab138/iloader) and uses [isideload](https://github.com/nab138/isideload) and [idevice](https://github.com/jkcoxson/idevice), all MIT licensed.

## Contributing

Issues and pull requests are welcome. Beginner-friendly tasks, such as translating docs or styling the download page, are labeled `good first issue`. Please run the tests above before opening a PR. Please report security issues privately as described in [SECURITY.md](SECURITY.md), not in a public issue.

## Renamed from OpenShip

Navetta was called OpenShip until 0.4. Existing projects keep working:

- `openship.yaml` is still read. Rename it to `navetta.yaml` whenever you like.
- GitHub redirects `uses: doraeyi/openship/...@v0` to the new repo; switch to `uses: doraeyi/navetta/.github/workflows/release.yml@v0` when convenient. The old `openship-ref` input still works.
- The installer updates itself to Navetta and keeps the remembered Apple ID, signing station settings and app list. After the update, uninstall "OpenShip Installer" from Windows' Installed apps.
- The `openship_update` package is now `navetta_update`. Replace `OpenShip` with `Navetta` in the import and class names.

## License

[Apache License 2.0](LICENSE)
