---
layout: ../../../layouts/Doc.astro
title: openship.yaml reference
---

`openship.yaml` lives at the repository root. The workflow, the SideStore source and the download page all read it. Unknown keys are rejected by `openship validate` instead of being silently ignored.

```yaml
app:
  name: Hello OpenShip            # required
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
  name: Hello OpenShip            # optional
  identifier: dev.example.hello.source  # optional; never change after publishing

site:
  language: en                    # zh-TW or en

flutter:
  project_dir: .
```

## Notes

- **Bundle ids must match the native projects.** `openship validate` compares them with `ios/Runner.xcodeproj` and `android/app/build.gradle(.kts)`.
- **Android package names** may only contain letters, digits and underscores, with each segment starting with a letter. If your iOS bundle id contains `-`, set `android_package`.
- **Never change `source.identifier` after publishing.** The CLI refuses to generate `apps.json` if it changes.

## Workflow inputs

| Input | Default | Meaning |
| --- | --- | --- |
| `openship-ref` | `v0` | OpenShip version; keep it equal to the `@` in `uses:` |
| `flutter-version` | empty (latest stable) | Pin Flutter, e.g. `3.44.4` |
| `site-url` | empty | Custom domain for the download page |
| `app-dir` | `.` | Folder containing `openship.yaml` |
| `publish` | `true` | `false` builds without publishing |
