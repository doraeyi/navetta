---
layout: ../../../layouts/Doc.astro
title: In-app update prompts (Flutter)
description: 'Use the navetta_update Flutter package to prompt for updates inside your app: a card appears when the signature is about to expire or a new version is ready, and one tap installs it.'
---

With [developer signing](../developer-signing/), users have to go back to the download page every 7 days and tap "Install or update directly". It's easy to forget, and then the app won't open.

`navetta_update` is a Flutter package. Once it's in your app:

- When the signing station re-signs or you publish a new version, a card appears in the app. Users tap **Update** and get the iOS install prompt right away, without opening the download page. Their data stays.
- You can schedule a local notification that reminds users to open the app the day before the signature expires.

It's optional. Without it, the download page and signing station work as before.

## How it knows when to prompt

No server of your own is needed:

- **When this copy of the app expires**: every sideloaded app carries its provisioning profile (`embedded.mobileprovision`). The package reads its expiry date.
- **Whether a newer signature exists**: each time the signing station signs, it uploads a `signed.json` (version and expiry) to the same GitHub release as the IPA. The package finds it through the download page's `signing.json` and compares.

On Android, App Store builds, the simulator, and copies not signed by the station (for example, a user installed it with their own Apple ID), the package does nothing and makes no network requests. Android and iOS can share the same code with no platform checks.

## 1. Add the package

```sh
flutter pub add navetta_update
```

The package is on [pub.dev](https://pub.dev/packages/navetta_update). To follow Navetta's latest code instead, take it from GitHub:

```yaml
dependencies:
  navetta_update:
    git:
      url: https://github.com/doraeyi/navetta.git
      path: packages/navetta_update
```

When you release with developer signing on and the app doesn't use the package yet, the release log shows a notice. It goes away once the package is added.

## 2. Show the card

Put `NavettaUpdateBanner` on a screen that's always visible, such as your app shell. It checks when the app opens and when it comes back from the background, and takes no space when there's nothing to update:

```dart
import 'package:navetta_update/navetta_update.dart';

Stack(
  children: [
    page,
    Positioned(
      left: 16, right: 16, bottom: 100,
      child: NavettaUpdateBanner(
        pageUrl: 'https://you.github.io/your-app/',  // the download page Navetta generates
      ),
    ),
  ],
)
```

The card is in Traditional Chinese when the app's language is Chinese and in English otherwise. For your own design, pass `builder`:

```dart
NavettaUpdateBanner(
  pageUrl: '...',
  builder: (context, status, install, dismiss) => MyBanner(
    text: status.kind == NavettaUpdateKind.newVersion ? 'Version ${status.newVersion}' : 'Renew signature',
    onTap: install,
  ),
)
```

## 3. Optional: a notification the day before expiry

Free signing can't use Apple push notifications, but local notifications work. `onStatus` is called after every check, and `status.expiresAt` is when the signature on this phone expires. Schedule a notification with [flutter_local_notifications](https://pub.dev/packages/flutter_local_notifications):

```dart
NavettaUpdateBanner(
  pageUrl: '...',
  onStatus: (status) {
    final at = status.remindAt;  // the day before expiry; the station has re-signed by then
    if (at != null && at.isAfter(DateTime.now())) {
      notifications.zonedSchedule(
        900001,
        'Signature expires tomorrow',
        'Open the app and tap Update to keep using it for 7 more days.',
        tz.TZDateTime.from(at, tz.local),
        details,
        androidScheduleMode: AndroidScheduleMode.inexactAllowWhileIdle,
        uiLocalNotificationDateInterpretation: UILocalNotificationDateInterpretation.absoluteTime,
      );
    }
  },
)
```

Reuse a fixed notification id so the new expiry replaces the old one after an update. When `expiresAt` is `null` (Android, or the check failed), don't cancel the notification, so a check without network doesn't remove the reminder.

## Without the card

```dart
final status = await NavettaUpdate.check(pageUrl: 'https://you.github.io/your-app/');
if (status.canInstall) {
  await NavettaUpdate.install(status);  // shows the iOS install prompt
}
```

Values of `status.kind`:

| Value | Meaning | Can update |
| --- | --- | --- |
| `none` | Nothing to do, or not applicable | No |
| `newVersion` | The station has signed a new version (`status.newVersion`) | Yes |
| `renew` | Same version, re-signed; updating adds 7 more days | Yes |
| `expiring` | Expires soon, but the station hasn't re-signed (its PC may be off) | No |

## Notes

- The signing station uploads `signed.json` from Navetta **0.3.4**. With an older station, the package falls back to the version number in `signing.json` and the expiry date. It still works, just less precisely.
- Tapping Update installs over the existing app and keeps its data. If a user deletes the app, it has to be installed over USB again.
