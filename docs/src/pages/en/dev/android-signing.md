---
layout: ../../../layouts/Doc.astro
title: Android signing
description: 'Create an Android keystore and store it as GitHub Secrets so Navetta signs your APK with your release key. The key stays in your own repo.'
---

Android only lets an update replace an installed app if both are signed with the same key. **Once you publish with a key you cannot change it**, so back it up.

## 1. Create a keystore

```powershell
keytool -genkeypair -v -keystore release.jks -keyalg RSA -keysize 4096 -validity 36500 -alias release
```

Keep `release.jks` somewhere safe and **never commit it**.

## 2. Encode it

```powershell
[Convert]::ToBase64String([IO.File]::ReadAllBytes("release.jks")) | Set-Clipboard
```

## 3. Add repository secrets

**Settings → Secrets and variables → Actions → New repository secret**:

| Name | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | the base64 text |
| `ANDROID_KEYSTORE_PASSWORD` | keystore password |
| `ANDROID_KEY_ALIAS` | `release` (or your alias) |
| `ANDROID_KEY_PASSWORD` | key password; omit if the same |

The workflow re-signs the APK with `apksigner`, so you don't need to edit `build.gradle`.

## Android developer verification

From September 2026 Google requires apps in Brazil, Indonesia, Singapore and Thailand to come from verified developers, expanding worldwide in 2027. Register early in the Android Developer Console (a free limited-distribution account is available) and register your package name and signing certificate:

```powershell
keytool -list -v -keystore release.jks -alias release
```

Unverified apps can still be installed through the advanced flow or ADB.
