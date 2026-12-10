# navetta_update

In-app update prompts for iOS apps shipped with [Navetta](https://github.com/doraeyi/navetta) **developer signing**.

Apps signed with a free Apple ID stop opening after 7 days. With developer signing, the Navetta signing station on your PC re-signs the app every few days, but users still have to come back to the download page to install the new signature. This package does that for them:

- When the signing station has re-signed the app or you've published a new version, a card appears in the app. Users tap **Update** and get the iOS install prompt right away. Their data stays.
- You can schedule a local notification the day before the signature expires.

On Android, App Store builds, the simulator, and copies not signed by your station, it does nothing and makes no network requests, so you can call it from shared code.

> Formerly `openship_update`. Replace `OpenShip` with `Navetta` in the import and class names to migrate.

[中文說明](https://doraeyi.github.io/navetta/zh-TW/dev/in-app-update/)

## Requirements

- The app is released with Navetta and `ios.developer_signing` is set in `navetta.yaml`.
- The signing station runs Navetta 0.3.4 or later (older stations work too, with less precise timing).

## Install

```sh
flutter pub add navetta_update
```

## Show the card

Put `NavettaUpdateBanner` on a screen that's always visible, such as your app shell. It checks when the app opens and when it comes back from the background, and takes no space when there's nothing to update.

```dart
import 'package:navetta_update/navetta_update.dart';

Stack(
  children: [
    page,
    Positioned(
      left: 16,
      right: 16,
      bottom: 100,
      child: NavettaUpdateBanner(
        pageUrl: 'https://you.github.io/your-app/', // the download page Navetta generates
      ),
    ),
  ],
)
```

The card is in Traditional Chinese when the app's language is Chinese and in English otherwise. Pass `builder` to draw your own:

```dart
NavettaUpdateBanner(
  pageUrl: 'https://you.github.io/your-app/',
  builder: (context, status, install, dismiss) => MyBanner(
    text: status.kind == NavettaUpdateKind.newVersion
        ? 'Version ${status.newVersion} is available'
        : 'Renew the signature',
    onTap: install,
  ),
)
```

## Remind before expiry

Free signing can't use push notifications, but local notifications work. `onStatus` runs after every check, and `status.remindAt` is the day before the signature on this phone expires (the station has re-signed by then):

```dart
NavettaUpdateBanner(
  pageUrl: 'https://you.github.io/your-app/',
  onStatus: (status) {
    final at = status.remindAt;
    if (at != null && at.isAfter(DateTime.now())) {
      // Schedule with flutter_local_notifications, reusing a fixed id so the
      // next expiry replaces this one after an update.
    }
  },
)
```

Don't cancel the notification when `remindAt` is `null`: that also happens when the phone is offline.

## Without the card

```dart
final status = await NavettaUpdate.check(pageUrl: 'https://you.github.io/your-app/');
if (status.canInstall) {
  await NavettaUpdate.install(status); // shows the iOS install prompt
}
```

| `status.kind` | Meaning | `canInstall` |
| --- | --- | --- |
| `none` | Nothing to do, or not applicable | false |
| `newVersion` | The station has signed a new version (`status.newVersion`) | true |
| `renew` | Same version, re-signed; updating adds 7 more days | true |
| `expiring` | Expires soon, but the station hasn't re-signed (its PC may be off) | false |

## How it works

- The app reads the expiry date from its own provisioning profile (`embedded.mobileprovision`).
- It reads `signing.json` from your download page, then `signed.json`, which the signing station uploads next to the signed IPA, and compares versions and expiry dates.
- Tapping Update opens the `itms-services://` install link from `signing.json`. iOS installs over the existing app and keeps its data. If a user deletes the app, it has to be installed over USB again.
