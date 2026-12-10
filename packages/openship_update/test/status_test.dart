import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:openship_update/src/status.dart';

void main() {
  final now = DateTime.utc(2026, 12, 10, 12);
  const signing = SigningInfo(
    version: '0.2.6',
    signedBundleId: 'com.campuslife.app.RWD4KVDJ24',
    repo: 'doraeyi/campuslife',
    releaseTag: 'signed',
    installUrl: 'itms-services://?action=download-manifest&url=x',
  );

  OpenShipUpdateStatus run({
    String current = '0.2.6',
    String bundle = 'com.campuslife.app.RWD4KVDJ24',
    DateTime? expiry,
    SigningInfo? info = signing,
    SignedStatus? signed,
  }) =>
      decide(
        currentVersion: current,
        bundleId: bundle,
        profileExpiry: expiry,
        signing: info,
        signed: signed,
        now: now,
      );

  final fresh = now.add(const Duration(days: 6));
  final soon = now.add(const Duration(days: 1, hours: 20));

  group('decide', () {
    test('沒有描述檔、讀不到下載頁、bundle id 不同都不提醒', () {
      expect(run(expiry: null).kind, OpenShipUpdateKind.none);
      expect(run(expiry: fresh, info: null).kind, OpenShipUpdateKind.none);
      expect(run(expiry: soon, bundle: 'com.campuslife.app.OTHERTEAM1').kind, OpenShipUpdateKind.none);
    });

    test('簽名站簽好新版就提醒更新', () {
      final s = run(expiry: fresh, signed: SignedStatus(version: '0.2.7', expiresAt: fresh));
      expect(s.kind, OpenShipUpdateKind.newVersion);
      expect(s.newVersion, '0.2.7');
      expect(s.canInstall, isTrue);
      expect(s.installUrl, signing.installUrl);
    });

    test('同一版但簽名站重簽過就提醒續期', () {
      final s = run(
        expiry: soon,
        signed: SignedStatus(version: '0.2.6', expiresAt: soon.add(const Duration(days: 5))),
      );
      expect(s.kind, OpenShipUpdateKind.renew);
      expect(s.canInstall, isTrue);
    });

    test('手機上已經是最新的簽名就不提醒', () {
      final s = run(
        expiry: fresh,
        signed: SignedStatus(version: '0.2.6', expiresAt: fresh.add(const Duration(minutes: 5))),
      );
      expect(s.kind, OpenShipUpdateKind.none);
      expect(s.expiresAt, fresh);
    });

    test('快到期但簽名站還沒重簽：告知但不能按更新', () {
      final s = run(expiry: soon, signed: SignedStatus(version: '0.2.6', expiresAt: soon));
      expect(s.kind, OpenShipUpdateKind.expiring);
      expect(s.canInstall, isFalse);
    });

    test('舊版簽名站沒有 signed.json 時，用版本號和到期日推斷', () {
      expect(run(expiry: fresh, info: _withVersion('0.2.7')).kind, OpenShipUpdateKind.newVersion);
      expect(run(expiry: soon).kind, OpenShipUpdateKind.renew);
      expect(run(expiry: fresh).kind, OpenShipUpdateKind.none);
    });
  });

  test('剩幾天無條件進位，提醒時間是到期前一天', () {
    final s = run(expiry: soon, signed: SignedStatus(version: '0.2.6', expiresAt: soon));
    expect(s.daysLeft(now), 2);
    expect(s.daysLeft(soon.add(const Duration(hours: 1))), 0);
    expect(s.remindAt, soon.subtract(const Duration(days: 1)));
  });

  test('版本比較', () {
    expect(compareVersions('0.2.7', '0.2.6'), greaterThan(0));
    expect(compareVersions('0.10.0', '0.9.9'), greaterThan(0));
    expect(compareVersions('1.0', '1.0.0'), 0);
    expect(compareVersions('1.0.0+5', '1.0.0+4'), 0);
    expect(compareVersions('1.2.0-beta.1', '1.2.0'), lessThan(0));
    expect(compareVersions('1.2.0', '1.1.9-beta.1'), greaterThan(0));
  });

  test('讀描述檔的到期日', () {
    final bytes = [
      0x30,
      0x82,
      0xff,
      ...utf8.encode('<?xml version="1.0"?><plist><dict>'
          '<key>CreationDate</key><date>2026-12-03T02:00:00Z</date>'
          '<key>ExpirationDate</key>\n\t<date>2026-12-10T02:00:00Z</date>'
          '</dict></plist>'),
      0xa0,
      0x82,
    ];
    expect(profileExpiry(bytes), DateTime.utc(2026, 12, 10, 2));
    expect(profileExpiry(utf8.encode('nothing')), isNull);
  });

  test('解析下載頁的 JSON', () {
    final info = SigningInfo.fromJson(jsonDecode('''{
      "app_name": "YiWallet", "bundle_id": "com.campuslife.app",
      "signed_bundle_id": "com.campuslife.app.RWD4KVDJ24", "team_id": "RWD4KVDJ24",
      "version": "0.2.6", "repo": "doraeyi/campuslife", "release_tag": "signed",
      "install_url": "itms-services://x", "udid_service": null
    }'''))!;
    expect(
        info.signedStatusUrl.toString(), 'https://github.com/doraeyi/campuslife/releases/download/signed/signed.json');
    expect(SigningInfo.fromJson({'version': '1'}), isNull);

    final signed = SignedStatus.fromJson(jsonDecode('{"version":"0.2.6","signed_at":1,"expires_at":1796868000}'))!;
    expect(signed.expiresAt, DateTime.utc(2026, 12, 10, 2));
    expect(SignedStatus.fromJson('oops'), isNull);
  });
}

SigningInfo _withVersion(String version) => SigningInfo(
      version: version,
      signedBundleId: 'com.campuslife.app.RWD4KVDJ24',
      repo: 'doraeyi/campuslife',
      releaseTag: 'signed',
      installUrl: 'itms-services://?action=download-manifest&url=x',
    );
