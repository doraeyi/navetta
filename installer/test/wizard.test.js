import { test } from 'node:test';
import assert from 'node:assert/strict';
import { STEPS, canContinue, describeDevice, pickDevice, developerModeNeeded } from '../src/wizard.js';

const phone = (udid, trusted, extra = {}) => ({ udid, trusted, connection: 'USB', name: '', ios_version: '', ...extra });

test('步驟順序與文件一致', () => {
  assert.deepEqual(STEPS.map((s) => s.id), ['env', 'device', 'pair', 'sidestore', 'developer', 'source']);
});

test('每一步的放行條件', () => {
  assert.equal(canContinue('env', { serviceOk: false }), false);
  assert.equal(canContinue('env', { serviceOk: true }), true);
  const devices = [phone('A', false), phone('B', true)];
  assert.equal(canContinue('device', { devices, selected: 'A' }), false);
  assert.equal(canContinue('device', { devices, selected: 'B' }), true);
  assert.equal(canContinue('device', { devices, selected: null }), false);
  assert.equal(canContinue('pair', { pairingPath: null }), false);
  assert.equal(canContinue('pair', { pairingPath: 'C:/x' }), true);
  assert.equal(canContinue('sidestore', {}), true);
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
