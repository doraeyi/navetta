---
layout: ../../../layouts/Doc.astro
title: navetta.yaml reference
description: 'Every field in navetta.yaml: app name, bundle id, platforms to release, download page language, and iOS developer signing.'
---

`navetta.yaml` lives at the repository root. The workflow, the SideStore source and the download page all read it. Unknown keys are rejected by `navetta validate` instead of being silently ignored.

```yaml
app:
  name: Hello Navetta            # required
  bundle_id: dev.example.hello    # required, iOS bundle id
  android_package: dev.example.hello  # optional, defaults to bundle_id
  developer: Your Name            # required
  subtitle: One-line pitch        # optional
  description: |                  # required
    Longer description.
  icon: assets/icon.png           # required, 512×512 PNG recommended
  screenshots: []                 # optional
  tint_color: "#3B82F6"           # optional
  min_ios_version: "13.0"         # optional

platforms: [android, ios, web]

source:
  name: Hello Navetta            # optional
  identifier: dev.example.hello.source  # optional; never change after publishing

site:
  language: en                    # zh-TW or en

flutter:
  project_dir: .

android:
  split_per_abi: false            # true: one APK per CPU architecture

ios:
  developer_signing:              # optional, only for developer signing
    team_id: ABCDE12345           # required, Team ID of the signing Apple ID
    release_tag: signed           # optional, release holding the signed IPA
    udid_service: https://udid.example.com  # optional, rarely needed
```

## Notes

- **Bundle ids must match the native projects.** `navetta validate` compares them with `ios/Runner.xcodeproj` and `android/app/build.gradle(.kts)`.
- **Android package names** may only contain letters, digits and underscores, with each segment starting with a letter. If your iOS bundle id contains `-`, set `android_package`.
- **Never change `source.identifier` after publishing.** The CLI refuses to generate `apps.json` if it changes.
- **One APK per architecture.** With `android.split_per_abi: true` you get one APK for each CPU architecture (arm64-v8a, armeabi-v7a, x86_64), each about a third of the single APK, which matters most for apps with native libraries such as ML Kit. The main download button uses arm64-v8a and the others are listed under "Other architectures". All three share one versionCode, so users can update from any of them.
- **iOS developer signing.** Without `ios.developer_signing`, iPhones install through the installer or SideStore only. With it, the signing station re-signs every week with your Apple ID and the download page shows "Install or update directly". The signing station shows your `team_id` after you sign in. `udid_service` is an optional registration service; installing over USB the first time registers the iPhone automatically, so most setups leave it out. See [Developer signing](../developer-signing/) for the full steps.

## Workflow inputs

| Input | Default | Meaning |
| --- | --- | --- |
| `navetta-ref` | `v0` | Navetta version; keep it equal to the `@` in `uses:` |
| `flutter-version` | empty (latest stable) | Pin Flutter, e.g. `3.44.4` |
| `site-url` | empty | Custom domain for the download page |
| `app-dir` | `.` | Folder containing `navetta.yaml` |
| `publish` | `true` | `false` builds without publishing |
