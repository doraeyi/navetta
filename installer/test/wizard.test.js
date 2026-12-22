import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  STEPS,
  canContinue,
  describeDevice,
  pickDevice,
  developerModeNeeded,
  installStepStates,
  installStepTitle,
  INSTALL_STEPS,
  smsOptions,
  cleanCode,
  updateText,
  updateProgressText,
  expiryState,
  expiryText,
  sizeText,
  daysLeft,
  lifePercent,
  appsVerdict,
  stationVerdict,
  cleanTeam,
} from '../src/wizard.js';
import { t, setLang, pickLang, keysOf } from '../src/i18n.js';

const phone = (udid, trusted, extra = {}) => ({ udid, trusted, connection: 'USB', name: '', ios_version: '', ...extra });

test('步驟順序與文件一致', () => {
  assert.deepEqual(STEPS.map((s) => s.id), ['env', 'device', 'account', 'app', 'install', 'phone']);
});

test('每一步的放行條件', () => {
  assert.equal(canContinue('env', { serviceOk: false }), false);
  assert.equal(canContinue('env', { serviceOk: true }), true);
  const devices = [phone('A', false), phone('B', true)];
  assert.equal(canContinue('device', { devices, selected: 'A' }), false);
  assert.equal(canContinue('device', { devices, selected: 'B' }), true);
  assert.equal(canContinue('device', { devices, selected: null }), false);
  assert.equal(canContinue('account', { account: null }), false);
  assert.equal(canContinue('account', { account: 'a@b.c' }), true);
  assert.equal(canContinue('app', { choice: null }), false);
  assert.equal(canContinue('app', { choice: { bundle_id: 'a' } }), true);
  assert.equal(canContinue('install', { installed: false }), false);
  assert.equal(canContinue('install', { installed: true }), true);
  assert.equal(canContinue('phone', {}), true);
});

test('本機 IPA 的第一步不是下載', () => {
  setLang('zh-TW');
  assert.equal(installStepTitle(INSTALL_STEPS[0], false), '下載最新版');
  assert.equal(installStepTitle(INSTALL_STEPS[0], true), '讀取 IPA 檔案');
  assert.equal(installStepTitle(INSTALL_STEPS[1], true), INSTALL_STEPS[1].title);
});

test('自動選裝置', () => {
  assert.equal(pickDevice([], null), null);
  assert.equal(pickDevice([phone('A', false), phone('B', true)], null), 'B');
  assert.equal(pickDevice([phone('A', false)], null), 'A');
  assert.equal(pickDevice([phone('A', false), phone('B', true)], 'A'), 'A');
  assert.equal(pickDevice([phone('B', true)], 'A'), 'B');
});

test('裝置描述', () => {
  assert.equal(describeDevice(phone('A', true, { name: 'Liam 的 iPhone', ios_version: '18.1' })), 'Liam 的 iPhone · iOS 18.1 · USB');
  assert.equal(describeDevice(phone('A', true, { connection: 'Network' })), 'iPhone · Wi‑Fi');
});

test('開發者模式只在 iOS 16 以上需要', () => {
  assert.equal(developerModeNeeded('15.7'), false);
  assert.equal(developerModeNeeded('16.0'), true);
  assert.equal(developerModeNeeded(''), true);
});

test('安裝進度', () => {
  assert.deepEqual(installStepStates(null), ['todo', 'todo', 'todo']);
  assert.deepEqual(installStepStates('connect'), ['done', 'current', 'todo']);
  assert.deepEqual(installStepStates('install'), ['done', 'done', 'current']);
  assert.deepEqual(installStepStates('done'), ['done', 'done', 'done']);
});

test('簡訊驗證選項', () => {
  assert.deepEqual(smsOptions({ numbers: [{ id: 1, lastTwoDigits: '12' }] }), [{ id: 1, label: '改傳簡訊到 ••12' }]);
  assert.deepEqual(smsOptions(null), []);
});

test('驗證碼只留 6 位數字', () => {
  assert.equal(cleanCode(' 123 456 '), '123456');
  assert.equal(cleanCode('12345678'), '123456');
  assert.equal(cleanCode(undefined), '');
});

test('更新狀態文字', () => {
  assert.equal(updateText({ current: '0.1.5', latest: null }, '12:00'), '已是最新版本 0.1.5（12:00 檢查）');
  assert.equal(updateText({ current: '0.1.5', latest: '0.1.6' }), '有新版本 0.1.6，目前是 0.1.5');
  assert.equal(updateText(null), '');
});

test('更新下載進度', () => {
  assert.equal(updateProgressText(50, 200), '下載中 25%');
  assert.equal(updateProgressText(300, 200), '下載中 100%');
  assert.equal(updateProgressText(2097152, null), '下載中 2.0 MB');
});

test('到期狀態與文字', () => {
  const DAY = 86400;
  const exp = 10 * DAY;
  assert.equal(expiryState(exp, 0), 'ok');
  assert.equal(expiryState(exp, 8 * DAY), 'soon');
  assert.equal(expiryState(exp, exp), 'expired');
  assert.match(expiryText(exp, 5 * DAY), /^還有 5 天到期（\d+\/\d+）$/);
  assert.match(expiryText(exp, exp - 3600), /^剩不到 1 天/);
  assert.match(expiryText(exp, exp + 1), /過期/);
});

test('剩餘天數無條件進位，剛裝好是 7 天', () => {
  const DAY = 86400;
  assert.equal(daysLeft(7 * DAY, 0), 7);
  assert.equal(daysLeft(7 * DAY, 60), 7);
  assert.equal(daysLeft(7 * DAY, 0.8 * DAY), 7);
  assert.equal(daysLeft(7 * DAY, 1.2 * DAY), 6);
  assert.equal(daysLeft(7 * DAY, 8 * DAY), 0);
  assert.match(expiryText(7 * DAY, 60), /^還有 7 天到期/);
  assert.equal(lifePercent(7 * DAY, 0), 100);
  assert.equal(lifePercent(7 * DAY, 3.5 * DAY), 50);
  assert.equal(lifePercent(7 * DAY, 9 * DAY), 0);
});

test('檔案大小', () => {
  assert.equal(sizeText(31352832), '29.9 MB');
  assert.equal(sizeText(null), '');
});

test('中英文字串的 key 完全對齊', () => {
  assert.deepEqual([...keysOf('en')].sort(), [...keysOf('zh-TW')].sort());
});

test('系統語言對應', () => {
  assert.equal(pickLang('zh-TW'), 'zh-TW');
  assert.equal(pickLang('zh-Hant-TW'), 'zh-TW');
  assert.equal(pickLang('en-US'), 'en');
  assert.equal(pickLang('ja-JP'), 'en');
  assert.equal(pickLang(undefined), 'en');
});

test('英文介面', () => {
  const DAY = 86400;
  setLang('en');
  try {
    assert.equal(STEPS[0].title, 'Check this PC');
    assert.match(expiryText(7 * DAY, 60), /^Expires in 7 days \(\d+\/\d+\)$/);
    assert.match(expiryText(10 * DAY, 10 * DAY + 1), /^Expired on /);
    assert.equal(updateText({ current: '0.2.1', latest: null }, '12:00'), 'Up to date (0.2.1), checked at 12:00');
    assert.equal(updateProgressText(50, 200), 'Downloading 25%');
    assert.deepEqual(smsOptions({ numbers: [{ id: 1, lastTwoDigits: '12' }] }), [{ id: 1, label: 'Text a code to ••12' }]);
    assert.equal(t('app.refreshed', { name: 'YiWallet' }), 'YiWallet re-signed');
  } finally {
    setLang('zh-TW');
  }
  assert.equal(STEPS[0].title, '檢查電腦');
});

test('我的 App 狀態列：先挑最需要處理的事', () => {
  const DAY = 86400;
  const now = 100 * DAY;
  const app = (name, left, extra = {}) => ({ name, expires_at: now + left * DAY, last_error: null, ...extra });
  const on = { autostart: true, saved: 'a@b.c' };
  assert.deepEqual(appsVerdict([], now, on), { kind: 'empty' });
  assert.equal(appsVerdict([app('A', 5), app('B', -1)], now, on).app.name, 'B');
  assert.equal(appsVerdict([app('A', 5), app('B', 1)], now, on).kind, 'soon');
  assert.equal(appsVerdict([app('A', 1), app('B', 5, { last_error: 'x' })], now, on).kind, 'failed');
  assert.deepEqual(appsVerdict([app('A', 5)], now, { autostart: false, saved: 'a' }), { kind: 'paused', reason: 'autostart' });
  assert.deepEqual(appsVerdict([app('A', 5)], now, { autostart: true, saved: null }), { kind: 'paused', reason: 'account' });
  assert.deepEqual(appsVerdict([app('A', 5), app('B', 6)], now, on), { kind: 'ok', count: 2 });
});

test('簽名狀態列', () => {
  const DAY = 86400;
  const now = 100 * DAY;
  const base = { configured: true, info: { version: '0.2.6' }, signed_at: 1, signed_version: '0.2.6', expires_at: now + 5 * DAY, last_error: null, team_id: 'RWD4KVDJ24' };
  assert.equal(stationVerdict(null, false, now), 'none');
  assert.equal(stationVerdict({ configured: false }, false, now), 'none');
  assert.equal(stationVerdict(base, true, now), 'busy');
  assert.equal(stationVerdict({ ...base, info: null }, false, now), 'team');
  assert.equal(stationVerdict({ ...base, last_error: 'boom' }, false, now), 'error');
  assert.equal(stationVerdict({ ...base, signed_at: null }, false, now), 'never');
  assert.equal(stationVerdict({ ...base, info: { version: '0.2.7' } }, false, now), 'new');
  assert.equal(stationVerdict({ ...base, expires_at: now + DAY }, false, now), 'expiring');
  assert.equal(stationVerdict(base, false, now), 'ok');
  assert.equal(cleanTeam(' RWD4-KVDJ24 '), 'RWD4KVDJ24');
});
