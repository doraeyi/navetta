import { test } from 'node:test';
import assert from 'node:assert/strict';
import { detectPlatform, daysUntilExpiry, shortDate } from '../src/lib/platform.js';
import { loadSiteData } from '../src/lib/data.js';
import { strings } from '../src/lib/i18n.js';

const UA = {
  android: 'Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36 Chrome/131.0 Mobile Safari/537.36',
  iphone: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 Version/18.1 Mobile/15E148 Safari/604.1',
  ipadDesktop: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/18.1 Safari/605.1.15',
  windows: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36',
};

test('判斷平台', () => {
  assert.equal(detectPlatform(UA.android), 'android');
  assert.equal(detectPlatform(UA.iphone), 'ios');
  assert.equal(detectPlatform(UA.ipadDesktop, 5), 'ios');
  assert.equal(detectPlatform(UA.ipadDesktop, 0), 'desktop');
  assert.equal(detectPlatform(UA.windows), 'desktop');
  assert.equal(detectPlatform(''), 'desktop');
});

test('簽名剩餘天數', () => {
  const now = new Date('2026-12-06T12:00:00Z');
  assert.equal(daysUntilExpiry(null, now), null);
  assert.equal(daysUntilExpiry('garbage', now), null);
  assert.equal(daysUntilExpiry('2026-12-06T12:00:00Z', now), 7);
  assert.equal(daysUntilExpiry('2026-12-01T00:00:00Z', now), 1);
  assert.equal(daysUntilExpiry('2026-11-29T11:00:00Z', now), -1);
});

test('日期縮短', () => {
  assert.equal(shortDate('2026-12-06T10:00:00Z'), '2026-12-06');
  assert.equal(shortDate(''), '');
});

test('範例資料讀得到，兩種語言字串鍵一致', () => {
  const data = loadSiteData();
  assert.ok(data.app.name);
  assert.deepEqual(Object.keys(strings['zh-TW']).sort(), Object.keys(strings.en).sort());
});
