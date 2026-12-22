// 安裝精靈的畫面邏輯（不碰 Tauri，方便用 node --test 測試）。

import { t } from './i18n.js';

/** 步驟標題用 getter，切換語言後重新讀就是新的語言。 */
const step = (id, key = id) => ({
  id,
  get title() {
    return t(`step.${key}`);
  },
});

export const STEPS = [step('env'), step('device'), step('account'), step('app'), step('install'), step('phone')];

/** 依目前狀態決定每一步能不能按「下一步」。 */
export function canContinue(stepId, state) {
  switch (stepId) {
    case 'env':
      return state.serviceOk === true;
    case 'device':
      return Boolean(state.selected && state.devices.some((d) => d.udid === state.selected && d.trusted));
    case 'account':
      return Boolean(state.account);
    case 'app':
      return Boolean(state.choice);
    case 'install':
      return state.installed === true;
    default:
      return true;
  }
}

/** 把裝置清單轉成給人看的文字。 */
export function describeDevice(d) {
  const name = d.name || 'iPhone';
  const ios = d.ios_version ? `iOS ${d.ios_version}` : '';
  const conn = d.connection === 'USB' ? 'USB' : 'Wi‑Fi';
  return [name, ios, conn].filter(Boolean).join(' · ');
}

/** 裝置清單有變時，自動選第一支已信任的手機；原本選的還在就不動。 */
export function pickDevice(devices, current) {
  if (current && devices.some((d) => d.udid === current)) return current;
  const trusted = devices.find((d) => d.trusted);
  return (trusted ?? devices[0])?.udid ?? null;
}

/** 依 iOS 版本給開發者模式的提示（iOS 16 之後才需要）。 */
export function developerModeNeeded(iosVersion) {
  const major = Number.parseInt(String(iosVersion || '').split('.')[0], 10);
  return Number.isNaN(major) ? true : major >= 16;
}

const installStep = (id, key) => ({
  id,
  get title() {
    return t(`install.${key}`);
  },
});

/** 安裝的進度步驟，順序跟 Rust 端送出的 step 一致。 */
export const INSTALL_STEPS = [installStep('download', 'download'), installStep('connect', 'connect'), installStep('install', 'sign')];

/** 裝本機 IPA 時不用下載，第一步改叫「讀取 IPA 檔案」。 */
export const installStepTitle = (s, local) => (local && s.id === 'download' ? t('install.readLocal') : s.title);

/** 依目前進行到哪一步，回傳每一步的狀態：done / current / todo。 */
export function installStepStates(current) {
  if (current === 'done') return INSTALL_STEPS.map(() => 'done');
  const at = INSTALL_STEPS.findIndex((s) => s.id === current);
  return INSTALL_STEPS.map((_, i) => (at < 0 ? 'todo' : i < at ? 'done' : i === at ? 'current' : 'todo'));
}

/** 雙重驗證時可以改傳簡訊的電話，顯示成「改傳簡訊到 ••12」。 */
export function smsOptions(params) {
  return (params?.numbers ?? []).map((n) => ({
    id: n.id,
    label: t('tfa.sms', { digits: n.lastTwoDigits ?? '' }),
  }));
}

/** 更新狀態的文字。info 是 Rust 端 check_update 的結果。 */
export function updateText(info, checkedAt) {
  if (!info) return '';
  if (info.latest) return t('update.available', { latest: info.latest, current: info.current });
  const time = checkedAt ? t('update.checkedAt', { time: checkedAt }) : '';
  return t('update.latest', { current: info.current }) + time;
}

/** 下載更新的進度文字；不知道總大小時只顯示已下載多少。 */
export function updateProgressText(downloaded, total) {
  if (total) return t('update.percent', { percent: Math.min(100, Math.floor((downloaded / total) * 100)) });
  return t('update.mb', { mb: (downloaded / 1048576).toFixed(1) });
}

/** 驗證碼只留數字，Apple 的驗證碼是 6 碼。 */
export function cleanCode(text) {
  return String(text ?? '').replace(/\D/g, '').slice(0, 6);
}

const DAY = 24 * 60 * 60;

/** Unix 秒數 → 「12/14」。 */
export function shortDate(ts) {
  const d = new Date(ts * 1000);
  return `${d.getMonth() + 1}/${d.getDate()}`;
}

/** 到期狀態：ok（還早）、soon（2 天內）、expired（已過期）。 */
export function expiryState(expiresAt, now) {
  if (now >= expiresAt) return 'expired';
  if (expiresAt - now <= 2 * DAY) return 'soon';
  return 'ok';
}

/** 我的 app 清單上的到期文字。 */
export function expiryText(expiresAt, now) {
  const left = expiresAt - now;
  const date = shortDate(expiresAt);
  if (left <= 0) return t('expiry.expired', { date });
  if (left < DAY) return t('expiry.lastDay', { date });
  return t('expiry.days', { days: daysLeft(expiresAt, now), date });
}

/** 剩幾天，無條件進位：剛簽好是 7 天，剩 6.2 天也算 7 天。 */
export function daysLeft(expiresAt, now) {
  return Math.max(0, Math.ceil((expiresAt - now) / DAY));
}

/** 簽名效期還剩幾成（0–100），給進度條用。 */
export function lifePercent(expiresAt, now) {
  return Math.round(Math.min(1, Math.max(0, (expiresAt - now) / (7 * DAY))) * 100);
}

/**
 * 「我的 App」頁開頭的狀態：先挑最需要處理的一件事。
 * 順序：沒有 app → 已過期 → 上次續簽失敗 → 快到期 → 自動續簽暫停 → 一切正常。
 */
export function appsVerdict(apps, now, { autostart, saved }) {
  if (!apps.length) return { kind: 'empty' };
  const expired = apps.find((a) => expiryState(a.expires_at, now) === 'expired');
  if (expired) return { kind: 'expired', app: expired };
  const failed = apps.find((a) => a.last_error);
  if (failed) return { kind: 'failed', app: failed };
  const soon = apps.find((a) => expiryState(a.expires_at, now) === 'soon');
  if (soon) return { kind: 'soon', app: soon };
  if (!autostart) return { kind: 'paused', reason: 'autostart' };
  if (!saved) return { kind: 'paused', reason: 'account' };
  return { kind: 'ok', count: apps.length };
}

/** Team ID 只有英數字。 */
export const cleanTeam = (team) => String(team ?? '').replace(/[^A-Za-z0-9]/g, '');

/**
 * 「簽名狀態」頁開頭的狀態。v 是 Rust 端 station_status 的結果。
 * 順序：沒設定 → 簽名中 → 缺 Team ID → 上次失敗 → 沒簽過 → 有新版 → 快到期 → 正常。
 */
export function stationVerdict(v, busy, now) {
  if (!v?.configured) return 'none';
  if (busy) return 'busy';
  if (cleanTeam(v.team_id) && !v.info) return 'team';
  if (v.last_error) return 'error';
  if (!v.signed_at) return 'never';
  if (v.info && v.signed_version && v.info.version !== v.signed_version) return 'new';
  if (v.expires_at && expiryState(v.expires_at, now) !== 'ok') return 'expiring';
  return 'ok';
}

/** 檔案大小顯示成 MB。 */
export function sizeText(bytes) {
  return bytes ? `${(bytes / 1048576).toFixed(1)} MB` : '';
}
