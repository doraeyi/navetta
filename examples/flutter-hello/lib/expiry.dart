// 側載的 iOS app 用免費 Apple ID 簽名，7 天後就打不開。
// 簽名資訊在 app 包裡的 embedded.mobileprovision，這裡讀出到期日，
// 讓 app 可以提醒用戶「還剩幾天簽名到期」，提醒他讓手機連上電腦的 Wi‑Fi 好自動續簽。
//
// 這個檔案不依賴任何套件，可以直接複製到自己的專案使用。

import 'dart:convert';
import 'dart:io';

/// 從 mobileprovision 的內容找出 ExpirationDate。
/// 檔案本身是簽過名的 CMS 資料，但中間的 plist 是純文字，直接用字串找即可。
DateTime? parseExpirationDate(List<int> bytes) {
  final text = latin1.decode(bytes, allowInvalid: true);
  final match = RegExp(
    r'<key>ExpirationDate</key>\s*<date>([^<]+)</date>',
  ).firstMatch(text);
  if (match == null) return null;
  return DateTime.tryParse(match.group(1)!.trim())?.toUtc();
}

/// 剩下幾天（無條件捨去）；已過期一律回傳負數，
/// 避免「過期 1 小時」被整數除法算成 0 天而誤報「今天到期」。
int daysLeft(DateTime expiry, DateTime now) {
  final diff = expiry.toUtc().difference(now.toUtc());
  if (diff.isNegative) return -1 - (-diff.inHours) ~/ 24;
  return diff.inHours ~/ 24;
}

/// 只有 iOS 上、而且是側載安裝（有 embedded.mobileprovision）才會有值。
/// App Store 版本沒有這個檔案，回傳 null。
Future<DateTime?> readSideloadExpiry() async {
  if (!Platform.isIOS) return null;
  try {
    final appDir = File(Platform.resolvedExecutable).parent;
    final file = File('${appDir.path}/embedded.mobileprovision');
    if (!await file.exists()) return null;
    return parseExpirationDate(await file.readAsBytes());
  } catch (_) {
    return null;
  }
}

/// 給畫面顯示的提醒文字；不需要提醒時回傳 null。
String? expiryMessage(DateTime? expiry, DateTime now, {int warnDays = 3}) {
  if (expiry == null) return null;
  final left = daysLeft(expiry, now);
  const hint = '請讓 iPhone 跟裝了 OpenShip 的電腦連同一個 Wi‑Fi，或用 USB 線接上，就會自動續簽';
  if (left < 0) return '簽名已過期。$hint';
  if (left <= warnDays) {
    return left == 0 ? '簽名今天到期。$hint' : '簽名還剩 $left 天到期。$hint';
  }
  return null;
}
