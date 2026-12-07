// 安裝精靈的畫面邏輯（不碰 Tauri，方便用 node --test 測試）。

export const STEPS = [
  { id: 'env', title: '檢查電腦環境' },
  { id: 'device', title: '連接 iPhone' },
  { id: 'account', title: '登入 Apple ID' },
  { id: 'app', title: '選擇 app' },
  { id: 'install', title: '安裝' },
  { id: 'phone', title: '手機上的設定' },
];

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

/** 安裝的進度步驟，順序跟 Rust 端送出的 step 一致。 */
export const INSTALL_STEPS = [
  { id: 'download', title: '下載最新版' },
  { id: 'connect', title: '連線到 iPhone，開啟 Wi‑Fi 自動續簽' },
  { id: 'install', title: '用你的 Apple ID 簽名並安裝' },
];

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
    label: `改傳簡訊到 ••${n.lastTwoDigits ?? ''}`,
  }));
}

/** 更新狀態的文字。info 是 Rust 端 check_update 的結果。 */
export function updateText(info, checkedAt) {
  const time = checkedAt ? `（${checkedAt} 檢查）` : '';
  if (!info) return '';
  return info.latest
    ? `有新版本 ${info.latest}，目前是 ${info.current}`
    : `已是最新版本 ${info.current}${time}`;
}

/** 下載更新的進度文字；不知道總大小時只顯示已下載多少。 */
export function updateProgressText(downloaded, total) {
  if (total) return `下載中 ${Math.min(100, Math.floor((downloaded / total) * 100))}%`;
  return `下載中 ${(downloaded / 1048576).toFixed(1)} MB`;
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
  if (left <= 0) return `已在 ${shortDate(expiresAt)} 過期，接上 iPhone 按「立即續簽」就能恢復`;
  if (left < DAY) return `剩不到 1 天（${shortDate(expiresAt)} 到期）`;
  return `還有 ${daysLeft(expiresAt, now)} 天到期（${shortDate(expiresAt)}）`;
}

/** 剩幾天，無條件進位：剛簽好是 7 天，剩 6.2 天也算 7 天。 */
export function daysLeft(expiresAt, now) {
  return Math.max(0, Math.ceil((expiresAt - now) / DAY));
}

/** 簽名效期還剩幾成（0–100），給進度條用。 */
export function lifePercent(expiresAt, now) {
  return Math.round(Math.min(1, Math.max(0, (expiresAt - now) / (7 * DAY))) * 100);
}

/** 檔案大小顯示成 MB。 */
export function sizeText(bytes) {
  return bytes ? `${(bytes / 1048576).toFixed(1)} MB` : '';
}
