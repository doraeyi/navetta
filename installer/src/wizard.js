// 安裝精靈的畫面邏輯（不碰 Tauri，方便用 node --test 測試）。

export const STEPS = [
  { id: 'env', title: '檢查電腦環境' },
  { id: 'device', title: '連接 iPhone' },
  { id: 'pair', title: '產生配對檔' },
  { id: 'sidestore', title: '安裝 SideStore' },
  { id: 'developer', title: '開啟開發者模式' },
  { id: 'source', title: '加入 app 來源' },
];

/** 依目前狀態決定每一步能不能按「下一步」。 */
export function canContinue(stepId, state) {
  switch (stepId) {
    case 'env':
      return state.serviceOk === true;
    case 'device':
      return Boolean(state.selected && state.devices.some((d) => d.udid === state.selected && d.trusted));
    case 'pair':
      return Boolean(state.pairingPath);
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
