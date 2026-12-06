import 'dart:convert';

import 'package:flutter_hello/expiry.dart';
import 'package:flutter_test/flutter_test.dart';

List<int> fakeProvision(String date) {
  // 模擬 CMS 包住的 plist：前後夾一些非文字的 bytes。
  final plist = '<?xml version="1.0"?><plist><dict>'
      '<key>AppIDName</key><string>x</string>'
      '<key>ExpirationDate</key>\n\t<date>$date</date>'
      '</dict></plist>';
  return [0x30, 0x82, 0xff, 0x00, ...latin1.encode(plist), 0xa0, 0x00];
}

void main() {
  test('讀出到期日', () {
    final d = parseExpirationDate(fakeProvision('2026-12-13T08:00:00Z'));
    expect(d, DateTime.utc(2026, 12, 13, 8));
  });

  test('沒有到期日回傳 null', () {
    expect(parseExpirationDate(latin1.encode('<plist></plist>')), isNull);
    expect(parseExpirationDate(fakeProvision('not a date')), isNull);
  });

  test('剩餘天數無條件捨去', () {
    final expiry = DateTime.utc(2026, 12, 13, 8);
    expect(daysLeft(expiry, DateTime.utc(2026, 12, 6, 8)), 7);
    expect(daysLeft(expiry, DateTime.utc(2026, 12, 11, 9)), 1);
    expect(daysLeft(expiry, DateTime.utc(2026, 12, 13, 9)), lessThan(0));
  });

  test('提醒文字', () {
    final expiry = DateTime.utc(2026, 12, 13, 8);
    expect(expiryMessage(null, DateTime.utc(2026)), isNull);
    expect(expiryMessage(expiry, DateTime.utc(2026, 12, 6)), isNull);
    expect(expiryMessage(expiry, DateTime.utc(2026, 12, 11, 8)), contains('2 天'));
    expect(expiryMessage(expiry, DateTime.utc(2026, 12, 13, 1)), contains('今天'));
    expect(expiryMessage(expiry, DateTime.utc(2026, 12, 14)), contains('過期'));
  });
}
