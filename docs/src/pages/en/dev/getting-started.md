---
layout: ../../../layouts/Doc.astro
title: "Developers: first release"
description: 'From a Flutter project to your first release: add the workflow, fill in navetta.yaml, enable GitHub Pages, and push one tag to ship an Android APK, an iOS IPA and a web app.'
---

Goal: an app that Android and iOS users can download, in about 30 minutes.

## Requirements

- Windows with [Flutter](https://docs.flutter.dev/get-started/install/windows) and Git
- A **public** GitHub repository. macOS runners are free for public repos, which is what builds the iOS app.

## 1. Create the project

Click **Use this template** on the Navetta template repo, clone it, and set your own bundle id:

```bash
flutter create --org com.yourname --project-name myapp .
```

Already have a Flutter project? Copy `navetta.yaml` and `.github/workflows/` from the template.

## 2. Fill in navetta.yaml

Open `navetta.yaml` and change at least these fields (see [navetta.yaml configuration](../configuration/) for all of them):

```yaml
app:
  name: My Budget
  bundle_id: com.yourname.myapp        # must match the iOS project
  android_package: com.yourname.myapp  # must match applicationId
  developer: Your Name
  description: |
    What the app does.
  icon: web/icons/Icon-512.png
```

Then check it with the [navetta CLI](https://github.com/doraeyi/navetta/releases):

```bash
navetta validate
```

It checks the format, that the icon exists, and that the bundle ids match the native projects. If they differ, SideStore treats each release as a different app and users never get updates.

## 3. Enable GitHub Pages

1. **Settings → Pages → Build and deployment → Source: GitHub Actions**.
2. **Settings → Environments → github-pages → Deployment branches and tags**: click **Add deployment branch or tag rule**, choose **Tag**, and enter `v*`.

By default GitHub only lets the default branch (main or master) deploy to Pages. Navetta deploys when you push a tag, so without step 2 the final "deploy download page" job fails because the tag is not allowed to deploy to `github-pages`. With the GitHub CLI:

```bash
gh api -X POST repos/<owner>/<repo>/environments/github-pages/deployment-branch-policies -f name='v*' -f type=tag
```

## 4. Android signing (recommended)

Follow [Android signing](../android-signing/) to create a keystore and add it to the repo secrets. Without it, releases are signed with a debug key.

## 5. Release

```bash
git add .
git commit -m "first release"
git tag v1.0.0
git push origin main v1.0.0
```

Watch the progress in the repo's **Actions** tab. About 15 minutes later:

| Output | Location |
| --- | --- |
| APK, IPA | GitHub Release `v1.0.0` |
| Download page | `https://<user>.github.io/<repo>/` |
| SideStore source | `https://<user>.github.io/<repo>/apps.json` |
| Web app | `https://<user>.github.io/<repo>/app/` |

Share the download page link and you're done.

## Later releases

Push a new tag such as `v1.1.0`. The version is written into pubspec, Info.plist and build.gradle; the build number is derived from it (`1.2.3` → `1002003`), so every new version must be higher. Tags with a `-`, like `v2.0.0-beta.1`, become GitHub pre-releases.

## iPhone users without their own PC

Switch to [developer signing](../developer-signing/): your PC signs the app every week, and users update with one tap on the download page. Add the [`navetta_update` package](../in-app-update/) to your app and it reminds users itself, so they don't even have to remember the download page.

## Pull request checks

Every pull request runs `check.yml`: tests plus a full build of all platforms without publishing. The download page preview is attached as the `site-preview` artifact.

## Test on your own iPhone before publishing

If the repo is private or you don't want a public download page yet, download the `ios` artifact from the Actions run and extract it to get the `.ipa`. Then open the Navetta installer and click "Choose an IPA file on this PC…" on the "Choose an app" step. The app is still re-signed automatically, but it won't update by itself; choose the new file for each new version.
