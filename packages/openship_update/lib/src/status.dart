// 判斷要不要提醒的純邏輯，不碰檔案和網路，方便測試。

import 'dart:convert';

/// 現在該提醒使用者什麼。
enum OpenShipUpdateKind {
  /// 不用提醒：不是用 OpenShip 開發者簽名裝的、讀不到資料，或一切正常。
  none,

  /// 簽名站已經簽好新版，可以直接更新。
  newVersion,

  /// 版本一樣，但簽名站已經重簽，更新後簽名再延長 7 天。
  renew,

  /// 簽名快到期，但簽名站還沒重簽（通常是簽名站的電腦沒開）。使用者這時按更新也沒用。
  expiring,
}

/// 下載頁 `signing.json` 裡套件用得到的欄位。
class SigningInfo {
  const SigningInfo({
    required this.version,
    required this.signedBundleId,
    required this.repo,
    required this.releaseTag,
    required this.installUrl,
  });

  final String version;
  final String signedBundleId;

  /// GitHub repo，`owner/name`
  final String repo;
  final String releaseTag;

  /// `itms-services://` 安裝連結
  final String installUrl;

  static SigningInfo? fromJson(Object? json) {
    if (json is! Map) return null;
    final fields = [
      json['version'],
      json['signed_bundle_id'],
      json['repo'],
      json['release_tag'],
      json['install_url'],
    ];
    if (fields.any((f) => f is! String || f.isEmpty)) return null;
    return SigningInfo(
      version: fields[0] as String,
      signedBundleId: fields[1] as String,
      repo: fields[2] as String,
      releaseTag: fields[3] as String,
      installUrl: fields[4] as String,
    );
  }

  /// 簽名站跟簽好的 IPA 一起上傳的 `signed.json`。
  Uri get signedStatusUrl => Uri.parse('https://github.com/$repo/releases/download/$releaseTag/signed.json');
}

/// 簽名站上傳的 `signed.json`：release 裡那份簽名版是哪一版、什麼時候到期。
class SignedStatus {
  const SignedStatus({required this.version, required this.expiresAt});

  final String version;
  final DateTime expiresAt;

  static SignedStatus? fromJson(Object? json) {
    if (json is! Map) return null;
    final version = json['version'];
    final expires = json['expires_at'];
    if (version is! String || expires is! int) return null;
    return SignedStatus(
      version: version,
      expiresAt: DateTime.fromMillisecondsSinceEpoch(expires * 1000, isUtc: true),
    );
  }
}

/// [OpenShipUpdate.check] 的結果。
class OpenShipUpdateStatus {
  const OpenShipUpdateStatus({
    required this.kind,
    this.currentVersion,
    this.newVersion,
    this.expiresAt,
    this.installUrl,
  });

  static const none = OpenShipUpdateStatus(kind: OpenShipUpdateKind.none);

  final OpenShipUpdateKind kind;

  /// 手機上這份 App 的版本
  final String? currentVersion;

  /// 可以更新到的版本（[OpenShipUpdateKind.newVersion] 時才有）
  final String? newVersion;

  /// 手機上這份 App 的簽名什麼時候到期；不是開發者簽名裝的就是 null
  final DateTime? expiresAt;

  /// 按「更新」時打開的 `itms-services://` 連結
  final String? installUrl;

  /// 有東西可以裝，按「更新」會有用。
  bool get canInstall =>
      installUrl != null && (kind == OpenShipUpdateKind.newVersion || kind == OpenShipUpdateKind.renew);

  /// 建議排本機通知的時間：簽名到期前一天。簽名站在第 5 天重簽，這時新簽名已經在了。
  DateTime? get remindAt => expiresAt?.subtract(const Duration(days: 1));

  /// 簽名還剩幾天，無條件進位；已過期是 0。
  int? daysLeft(DateTime now) {
    final at = expiresAt;
    if (at == null) return null;
    final left = at.difference(now);
    if (left <= Duration.zero) return 0;
    return (left.inMinutes / Duration.minutesPerDay).ceil();
  }

  @override
  String toString() => 'OpenShipUpdateStatus($kind, current: $currentVersion, new: $newVersion, expires: $expiresAt)';
}

/// 簽名快到期的門檻：簽名站在剩 2 天時重簽。
const expiringWithin = Duration(days: 2);

/// 新的簽名至少要比手機上的晚這麼久才算「有新簽名」，避開同一次簽名的時間誤差。
const _newerBy = Duration(hours: 6);

/// 依手機上的 App 和下載頁的資料決定要提醒什麼。
OpenShipUpdateStatus decide({
  required String currentVersion,
  required String bundleId,
  required DateTime? profileExpiry,
  required SigningInfo? signing,
  required SignedStatus? signed,
  required DateTime now,
}) {
  // 沒有描述檔（App Store、模擬器）或讀不到下載頁：不做事
  if (profileExpiry == null || signing == null) return OpenShipUpdateStatus.none;
  // 不是簽名站簽的那一份（例如使用者用自己的 Apple ID 裝的）：裝下去會變成另一個 App，不提醒
  if (bundleId != signing.signedBundleId) return OpenShipUpdateStatus.none;

  OpenShipUpdateStatus result(OpenShipUpdateKind kind, {String? newVersion}) => OpenShipUpdateStatus(
        kind: kind,
        currentVersion: currentVersion,
        newVersion: newVersion,
        expiresAt: profileExpiry,
        installUrl: signing.installUrl,
      );

  final expiringSoon = profileExpiry.difference(now) <= expiringWithin;

  if (signed != null) {
    if (compareVersions(signed.version, currentVersion) > 0) {
      return result(OpenShipUpdateKind.newVersion, newVersion: signed.version);
    }
    if (signed.expiresAt.isAfter(profileExpiry.add(_newerBy))) {
      return result(OpenShipUpdateKind.renew);
    }
    return result(expiringSoon ? OpenShipUpdateKind.expiring : OpenShipUpdateKind.none);
  }

  // 舊版簽名站沒有 signed.json：新版在 15 分鐘內會簽好；快到期時簽名站已經重簽過
  if (compareVersions(signing.version, currentVersion) > 0) {
    return result(OpenShipUpdateKind.newVersion, newVersion: signing.version);
  }
  return result(expiringSoon ? OpenShipUpdateKind.renew : OpenShipUpdateKind.none);
}

/// 比較版本號：a 比 b 新回傳正數。`1.2.0-beta.1` 比 `1.2.0` 舊；`+build` 不比。
int compareVersions(String a, String b) {
  (List<int>, bool) parse(String v) {
    final core = v.trim().split('+').first;
    final dash = core.indexOf('-');
    final main = dash < 0 ? core : core.substring(0, dash);
    final nums = main.split('.').map((p) => int.tryParse(p) ?? 0).toList();
    return (nums, dash >= 0);
  }

  final (an, aPre) = parse(a);
  final (bn, bPre) = parse(b);
  for (var i = 0; i < 3 || i < an.length || i < bn.length; i++) {
    final x = i < an.length ? an[i] : 0;
    final y = i < bn.length ? bn[i] : 0;
    if (x != y) return x.compareTo(y);
  }
  if (aPre == bPre) return 0;
  return aPre ? -1 : 1;
}

/// 從 `embedded.mobileprovision` 讀出描述檔的到期時間。
/// 檔案是 CMS 簽章包著一份 XML plist，只取 plist 那段來找。
DateTime? profileExpiry(List<int> provision) {
  final text = latin1.decode(provision, allowInvalid: true);
  final start = text.indexOf('<?xml');
  final end = text.indexOf('</plist>');
  if (start < 0 || end < start) return null;
  final plist = text.substring(start, end);
  final match = RegExp(r'<key>ExpirationDate</key>\s*<date>([^<]+)</date>').firstMatch(plist);
  if (match == null) return null;
  return DateTime.tryParse(match.group(1)!.trim())?.toUtc();
}
