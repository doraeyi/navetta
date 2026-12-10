---
layout: ../../../layouts/Doc.astro
title: App 內更新提醒（Flutter）
description: '用 navetta_update Flutter 套件在 App 裡提醒更新：簽名快到期或有新版時顯示卡片，使用者按一下就直接安裝 iOS 更新。'
---

用[開發者簽名模式](../developer-signing/)發佈時，用戶每 7 天要回下載頁按一次「直接安裝／更新」。很容易忘記，忘了 app 就打不開。

`navetta_update` 是一個 Flutter 套件，接進你的 app 後：

- 簽名站重簽好或發布新版時，app 裡會跳出一張卡片，用戶按 **「更新」** 就會直接跳出 iOS 的安裝視窗，不用再開下載頁，資料會保留。
- 可以排一則本機通知，在簽名到期前一天提醒用戶打開 app。

這是選用的。不接套件，下載頁和簽名站照常運作。

## 它怎麼知道要提醒

不需要你另外架伺服器：

- **手機上這份 app 什麼時候到期**：app 裡本來就有描述檔（`embedded.mobileprovision`），套件直接讀它的到期日。
- **有沒有新的簽名**：簽名站每次簽好，會在放 IPA 的 GitHub release 裡多傳一個 `signed.json`（版本和到期時間）。套件讀下載頁的 `signing.json` 找到這個檔案再比較。

在 Android、App Store 版、模擬器，以及不是簽名站簽的那一份（例如用戶用自己的 Apple ID 裝的）上，套件什麼都不做，也不會連網。所以 Android 和 iOS 可以共用同一份程式碼，不用另外判斷。

## 1. 加入套件

```sh
flutter pub add navetta_update
```

套件在 [pub.dev](https://pub.dev/packages/navetta_update)。想跟著 Navetta 的最新程式碼，也可以直接從 GitHub 取：

```yaml
dependencies:
  navetta_update:
    git:
      url: https://github.com/doraeyi/navetta.git
      path: packages/navetta_update
```

用 Navetta 發版時，如果有開開發者簽名、app 卻還沒接這個套件，發布紀錄會出現一則提示，接上之後就不會再出現。

## 2. 放上提示卡片

把 `NavettaUpdateBanner` 放在會一直顯示的畫面上，例如主框架。它會在 app 打開時和從背景回來時各檢查一次，沒有更新就不佔空間：

```dart
import 'package:navetta_update/navetta_update.dart';

Stack(
  children: [
    page,
    Positioned(
      left: 16, right: 16, bottom: 100,
      child: NavettaUpdateBanner(
        pageUrl: 'https://you.github.io/your-app/',  // Navetta 產生的下載頁
      ),
    ),
  ],
)
```

卡片的文字在中文介面是繁體中文，其他語言是英文。想用自己的樣式，傳入 `builder`：

```dart
NavettaUpdateBanner(
  pageUrl: '...',
  builder: (context, status, install, dismiss) => MyBanner(
    text: status.kind == NavettaUpdateKind.newVersion ? '有新版 ${status.newVersion}' : '更新簽名',
    onTap: install,
  ),
)
```

## 3. 選用：到期前一天的通知

免費簽名不能用 Apple 的推播，但本機通知可以。`onStatus` 每次檢查完都會呼叫，`status.expiresAt` 是這支手機上簽名的到期時間。可以用 [flutter_local_notifications](https://pub.dev/packages/flutter_local_notifications) 排一則通知：

```dart
NavettaUpdateBanner(
  pageUrl: '...',
  onStatus: (status) {
    final at = status.remindAt;  // 到期前一天，這時簽名站已經重簽好
    if (at != null && at.isAfter(DateTime.now())) {
      notifications.zonedSchedule(
        900001,
        '簽名明天到期',
        '打開 app 按「更新」，就能再用 7 天。',
        tz.TZDateTime.from(at, tz.local),
        details,
        androidScheduleMode: AndroidScheduleMode.inexactAllowWhileIdle,
        uiLocalNotificationDateInterpretation: UILocalNotificationDateInterpretation.absoluteTime,
      );
    }
  },
)
```

用固定的通知 id 重排，更新之後新的到期日會自動取代舊的。`expiresAt` 是 `null`（Android、或這次沒讀到）時不要取消通知，免得沒網路時把提醒弄掉。

## 不用卡片，自己處理

```dart
final status = await NavettaUpdate.check(pageUrl: 'https://you.github.io/your-app/');
if (status.canInstall) {
  await NavettaUpdate.install(status);  // 跳出 iOS 的「要安裝嗎？」
}
```

`status.kind` 的值：

| 值 | 意思 | 能不能按更新 |
| --- | --- | --- |
| `none` | 不用提醒，或不適用 | 不能 |
| `newVersion` | 簽名站已經簽好新版（`status.newVersion`） | 能 |
| `renew` | 同一版，但簽名站重簽了，更新後再用 7 天 | 能 |
| `expiring` | 快到期，但簽名站還沒重簽（簽名站的電腦可能沒開） | 不能 |

## 注意

- 簽名站要是 Navetta **0.3.4 以後**才會上傳 `signed.json`。舊版簽名站時，套件改用 `signing.json` 的版本號和到期日推斷，一樣能用，只是比較不精準。
- 按「更新」會覆蓋安裝，資料保留。用戶要是把 app 刪掉，就得再接線裝一次。
