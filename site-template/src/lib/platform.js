// 依 User-Agent 判斷要先顯示哪個平台的下載方式。
// iPadOS 13 之後預設用桌機版 Safari 的 UA（看起來像 Mac），要靠觸控點數分辨。

/**
 * @param {string} ua navigator.userAgent
 * @param {number} [maxTouchPoints] navigator.maxTouchPoints
 * @returns {'android' | 'ios' | 'desktop'}
 */
export function detectPlatform(ua, maxTouchPoints = 0) {
  const s = ua || '';
  if (/android/i.test(s)) return 'android';
  if (/iphone|ipad|ipod/i.test(s)) return 'ios';
  if (/macintosh/i.test(s) && maxTouchPoints > 1) return 'ios';
  return 'desktop';
}

/**
 * 依「上次在 SideStore 重新整理」的日期算出剩幾天過期（免費 Apple ID 是 7 天）。
 * @param {string | null} lastRefreshISO
 * @param {Date} now
 * @returns {number | null} 剩餘天數；沒有紀錄回傳 null，已過期回傳負數
 */
export function daysUntilExpiry(lastRefreshISO, now, validDays = 7) {
  if (!lastRefreshISO) return null;
  const last = new Date(lastRefreshISO);
  if (Number.isNaN(last.getTime())) return null;
  const msLeft = last.getTime() + validDays * 86_400_000 - now.getTime();
  return msLeft < 0 ? -1 - Math.floor(-msLeft / 86_400_000) : Math.floor(msLeft / 86_400_000);
}

/** 把 ISO 時間轉成 YYYY-MM-DD，給版本紀錄顯示。 */
export function shortDate(iso) {
  if (!iso) return '';
  const m = /^(\d{4}-\d{2}-\d{2})/.exec(iso);
  return m ? m[1] : iso;
}
