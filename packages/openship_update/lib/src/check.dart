// 讀手機上的描述檔和下載頁的資料，決定要不要提醒。

import 'dart:convert';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:http/http.dart' as http;
import 'package:package_info_plus/package_info_plus.dart';
import 'package:url_launcher/url_launcher.dart';

import 'status.dart';

class OpenShipUpdate {
  OpenShipUpdate._();

  /// 檢查要不要提醒使用者更新。[pageUrl] 是 OpenShip 產生的下載頁網址。
  ///
  /// 不是 iOS、不是用 OpenShip 開發者簽名裝的、沒有網路時都回傳
  /// [OpenShipUpdateStatus.none]，不會丟例外，開發者不用另外判斷。
  static Future<OpenShipUpdateStatus> check({
    required String pageUrl,
    http.Client? client,
    Duration timeout = const Duration(seconds: 10),
  }) async {
    if (kIsWeb || !Platform.isIOS) return OpenShipUpdateStatus.none;
    try {
      final expiry = await _ownProfileExpiry();
      // 沒有描述檔就是 App Store 或模擬器，不用連網
      if (expiry == null) return OpenShipUpdateStatus.none;
      final info = await PackageInfo.fromPlatform();
      final web = client ?? http.Client();
      try {
        final signing = SigningInfo.fromJson(
          await _getJson(web, Uri.parse(_withSlash(pageUrl)).resolve('signing.json'), timeout),
        );
        final signed =
            signing == null ? null : SignedStatus.fromJson(await _getJson(web, signing.signedStatusUrl, timeout));
        return decide(
          currentVersion: info.version,
          bundleId: info.packageName,
          profileExpiry: expiry,
          signing: signing,
          signed: signed,
          now: DateTime.now().toUtc(),
        );
      } finally {
        if (client == null) web.close();
      }
    } catch (e) {
      debugPrint('openship_update: $e');
      return OpenShipUpdateStatus.none;
    }
  }

  /// 打開安裝連結，iOS 會跳出「要安裝嗎？」。裝好後新版會取代舊的，資料保留。
  static Future<bool> install(OpenShipUpdateStatus status) async {
    final url = status.installUrl;
    if (url == null) return false;
    return launchUrl(Uri.parse(url), mode: LaunchMode.externalApplication);
  }

  /// App 裡自己的 `embedded.mobileprovision`，跟執行檔放在同一個 `.app` 資料夾。
  static Future<DateTime?> _ownProfileExpiry() async {
    final file = File('${File(Platform.resolvedExecutable).parent.path}/embedded.mobileprovision');
    if (!await file.exists()) return null;
    return profileExpiry(await file.readAsBytes());
  }

  static Future<Object?> _getJson(http.Client client, Uri url, Duration timeout) async {
    final resp = await client.get(url).timeout(timeout);
    if (resp.statusCode != 200) return null;
    return jsonDecode(utf8.decode(resp.bodyBytes));
  }

  static String _withSlash(String url) => url.endsWith('/') ? url : '$url/';
}
