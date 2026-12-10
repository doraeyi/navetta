// Navetta UDID 小服務（Cloudflare Workers）。
//
// 開發者簽名模式要先知道每支 iPhone 的 UDID。iPhone 不讓網頁直接讀 UDID，
// 只能用 Apple 的「描述檔服務」：使用者安裝一個描述檔，系統把 UDID 回傳到這裡。
//
// 流程：
//   GET  /                     說明頁，按鈕下載描述檔
//   GET  /profile.mobileconfig 描述檔，裝好後 iPhone 會 POST 到 /callback
//   POST /callback             讀出 UDID，轉到 /done（一定要 301，Safari 才會打開）
//   GET  /done                 顯示 UDID，填名字後送出申請
//   POST /request              用開發者的 token 開 GitHub issue，簽名站會讀取並登記
//
// 設定（wrangler.toml 的 [vars] 與 secret）：
//   REPO          GitHub repo，owner/name
//   APP_NAME      app 名稱，顯示在頁面上
//   PAGE_URL      下載頁網址，申請送出後帶使用者回去
//   LANGUAGE      zh-TW 或 en（預設 zh-TW）
//   GITHUB_TOKEN  secret：只需要這個 repo 的 Issues 讀寫權限
//
// 這個服務不存任何資料：UDID 只放在網址與 GitHub issue 裡。

// 沿用改名前的標記，簽名站靠它找出登記申請。
export const ISSUE_MARKER = '<!-- openship-udid-request -->';

const TEXT = {
  'zh-TW': {
    title: (app) => `登記 iPhone 以安裝 ${app}`,
    intro: (app) => `開發者要先把你的 iPhone 加進簽名名單，你才能直接安裝 ${app}。請用 iPhone 的 Safari 照著做：`,
    step1: '按下面的按鈕，iPhone 會說「已下載描述檔」。',
    step2: '打開「設定」，最上面會出現「已下載描述檔」，點進去按「安裝」。這個描述檔只會讀取裝置識別碼，安裝完會自動移除。',
    step3: 'Safari 會自動打開下一頁，確認後送出申請。',
    download: '下載描述檔',
    notSafari: '請用 iPhone 的 Safari 開啟這個網頁。',
    found: '已讀到你的 iPhone',
    device: '裝置',
    udid: 'UDID',
    who: '你的名字（讓開發者知道是誰）',
    send: '送出申請',
    sent: '已送出申請',
    sentHelp: '開發者核准後，回到下載頁按「直接安裝」就可以了。',
    back: '回到下載頁',
    bad: '資料不正確，請從頭再試一次。',
    failed: '送出失敗，請稍後再試，或直接把 UDID 傳給開發者。',
  },
  en: {
    title: (app) => `Register your iPhone for ${app}`,
    intro: (app) => `The developer has to add your iPhone to the signing list before you can install ${app} directly. On your iPhone, in Safari:`,
    step1: 'Tap the button below. Your iPhone will say the profile was downloaded.',
    step2: 'Open Settings, tap "Profile Downloaded" at the top and tap Install. The profile only reads your device identifier and removes itself afterwards.',
    step3: 'Safari opens the next page automatically. Check it and send the request.',
    download: 'Download profile',
    notSafari: 'Please open this page in Safari on your iPhone.',
    found: 'Found your iPhone',
    device: 'Device',
    udid: 'UDID',
    who: 'Your name (so the developer knows who you are)',
    send: 'Send request',
    sent: 'Request sent',
    sentHelp: 'Once the developer approves it, go back to the download page and tap "Install directly".',
    back: 'Back to the download page',
    bad: 'Something is wrong with the request. Please start over.',
    failed: 'Could not send the request. Try again later, or send your UDID to the developer directly.',
  },
};

export function text(env) {
  return TEXT[env.LANGUAGE] ?? TEXT['zh-TW'];
}

export function escapeHtml(s) {
  return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
}

/** iPhone 的 UDID：舊款 40 碼十六進位，新款 8-16 碼加一個 -。 */
export function validUdid(udid) {
  return /^[0-9A-F]{40}$/i.test(udid) || /^[0-9A-F]{8}-[0-9A-F]{16}$/i.test(udid);
}

/** 從 iPhone 回傳的資料（PKCS#7 簽章包著 plist）取出裝置資訊。plist 是明文，直接找出來就好。 */
export function parseDeviceAttributes(bytes) {
  // 逐 byte 轉成字元（latin1），不依賴 TextDecoder 支援哪些編碼
  let raw = '';
  for (let i = 0; i < bytes.length; i += 8192) {
    raw += String.fromCharCode(...bytes.subarray(i, i + 8192));
  }
  const start = raw.indexOf('<?xml');
  const end = raw.indexOf('</plist>');
  if (start < 0 || end < 0) return null;
  const xml = raw.slice(start, end + 8);
  const value = (key) => {
    const m = xml.match(new RegExp(`<key>${key}</key>\\s*<string>([^<]*)</string>`));
    return m ? m[1].trim() : '';
  };
  const udid = value('UDID');
  if (!validUdid(udid)) return null;
  return { udid, product: value('PRODUCT'), version: value('VERSION') };
}

export function mobileconfig(origin, appName) {
  const id = crypto.randomUUID().toUpperCase();
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>PayloadContent</key>
  <dict>
    <key>URL</key>
    <string>${escapeHtml(origin)}/callback</string>
    <key>DeviceAttributes</key>
    <array>
      <string>UDID</string>
      <string>PRODUCT</string>
      <string>VERSION</string>
    </array>
  </dict>
  <key>PayloadOrganization</key>
  <string>Navetta</string>
  <key>PayloadDisplayName</key>
  <string>${escapeHtml(appName)} – UDID</string>
  <key>PayloadIdentifier</key>
  <string>dev.navetta.udid.${id}</string>
  <key>PayloadUUID</key>
  <string>${id}</string>
  <key>PayloadType</key>
  <string>Profile Service</string>
  <key>PayloadVersion</key>
  <integer>1</integer>
</dict>
</plist>
`;
}

/** 用 token 當金鑰簽 UDID，/request 只接受從 /callback 轉過來的資料，避免被亂送。 */
async function sign(secret, value) {
  const key = await crypto.subtle.importKey('raw', new TextEncoder().encode(secret), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']);
  const mac = await crypto.subtle.sign('HMAC', key, new TextEncoder().encode(value));
  return [...new Uint8Array(mac)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

export function issueBody({ udid, product, version, who }) {
  return [
    ISSUE_MARKER,
    '有人申請登記 iPhone，簽名站核准後會自動登記並重簽。',
    '',
    `- udid: ${udid}`,
    `- product: ${product || '-'}`,
    `- ios: ${version || '-'}`,
    `- name: ${(who || '-').replace(/[\r\n]/g, ' ').slice(0, 60)}`,
  ].join('\n');
}

function page(env, title, body) {
  const lang = env.LANGUAGE === 'en' ? 'en' : 'zh-TW';
  return new Response(
    `<!doctype html><html lang="${lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${escapeHtml(title)}</title>
<style>
body{font-family:-apple-system,system-ui,sans-serif;max-width:520px;margin:0 auto;padding:32px 20px;line-height:1.6;color:#141821;background:#f3f5fa}
.card{background:#fff;border-radius:16px;padding:20px;box-shadow:0 4px 16px rgb(16 24 40/.06)}
h1{font-size:1.4rem;margin:0 0 12px}
ol{padding-left:1.2em}li{margin:6px 0}
.btn{display:block;width:100%;box-sizing:border-box;text-align:center;background:#3b7bff;color:#fff;border:0;padding:14px;border-radius:12px;font-size:1.05rem;text-decoration:none;margin:18px 0 0}
input{width:100%;box-sizing:border-box;padding:10px;border:1px solid #d5dae3;border-radius:10px;font-size:1rem}
code{word-break:break-all;background:#eef1f7;padding:2px 6px;border-radius:6px}
.muted{color:#5e6678;font-size:.9rem}
@media (prefers-color-scheme:dark){body{background:#0e1015;color:#e9ecf3}.card{background:#1a1e27}code{background:#272c37}input{background:#14171e;color:#e9ecf3;border-color:#272c37}.muted{color:#9aa2b4}}
</style></head><body><div class="card">${body}</div></body></html>`,
    { headers: { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store' } },
  );
}

async function createIssue(env, data) {
  const res = await fetch(`https://api.github.com/repos/${env.REPO}/issues`, {
    method: 'POST',
    headers: {
      authorization: `Bearer ${env.GITHUB_TOKEN}`,
      accept: 'application/vnd.github+json',
      'user-agent': 'navetta-udid-service',
      'content-type': 'application/json',
    },
    body: JSON.stringify({
      title: `[Navetta] 登記 iPhone：${data.who || data.product || data.udid.slice(-6)}`,
      body: issueBody(data),
    }),
  });
  return res.ok;
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const t = text(env);
    const app = env.APP_NAME || 'app';
    // token 沒設定（或設成空字串）時，簽章與開 issue 都會失敗，先講清楚原因
    if (!env.GITHUB_TOKEN?.trim()) {
      return new Response('GITHUB_TOKEN is not set. Run: npx wrangler secret put GITHUB_TOKEN', { status: 500 });
    }

    if (request.method === 'GET' && url.pathname === '/') {
      return page(
        env,
        t.title(app),
        `<h1>${escapeHtml(t.title(app))}</h1><p>${escapeHtml(t.intro(app))}</p>
<ol><li>${escapeHtml(t.step1)}</li><li>${escapeHtml(t.step2)}</li><li>${escapeHtml(t.step3)}</li></ol>
<a class="btn" href="/profile.mobileconfig">${escapeHtml(t.download)}</a>
<p class="muted">${escapeHtml(t.notSafari)}</p>`,
      );
    }

    if (request.method === 'GET' && url.pathname === '/profile.mobileconfig') {
      return new Response(mobileconfig(url.origin, app), {
        headers: {
          'content-type': 'application/x-apple-aspen-config',
          'content-disposition': 'attachment; filename="udid.mobileconfig"',
          'cache-control': 'no-store',
        },
      });
    }

    if (request.method === 'POST' && url.pathname === '/callback') {
      const info = parseDeviceAttributes(new Uint8Array(await request.arrayBuffer()));
      if (!info) return new Response(t.bad, { status: 400 });
      const q = new URLSearchParams({ ...info, sig: await sign(env.GITHUB_TOKEN, info.udid) });
      // 描述檔服務只認 301，其他狀態碼 iPhone 會說安裝失敗
      return Response.redirect(`${url.origin}/done?${q}`, 301);
    }

    if (request.method === 'GET' && url.pathname === '/done') {
      const p = url.searchParams;
      const udid = p.get('udid') ?? '';
      if (!validUdid(udid) || p.get('sig') !== (await sign(env.GITHUB_TOKEN, udid))) {
        return page(env, t.bad, `<p>${escapeHtml(t.bad)}</p>`);
      }
      const hidden = ['udid', 'product', 'version', 'sig']
        .map((k) => `<input type="hidden" name="${k}" value="${escapeHtml(p.get(k))}">`)
        .join('');
      return page(
        env,
        t.found,
        `<h1>✓ ${escapeHtml(t.found)}</h1>
<p>${escapeHtml(t.device)}：${escapeHtml(p.get('product'))} · iOS ${escapeHtml(p.get('version'))}<br>${escapeHtml(t.udid)}：<code>${escapeHtml(udid)}</code></p>
<form method="post" action="/request">${hidden}
<label>${escapeHtml(t.who)}<br><input name="who" maxlength="60" autocomplete="name"></label>
<button class="btn" type="submit">${escapeHtml(t.send)}</button></form>`,
      );
    }

    if (request.method === 'POST' && url.pathname === '/request') {
      const f = await request.formData();
      const data = {
        udid: String(f.get('udid') ?? ''),
        product: String(f.get('product') ?? '').slice(0, 40),
        version: String(f.get('version') ?? '').slice(0, 20),
        who: String(f.get('who') ?? '').trim().slice(0, 60),
      };
      if (!validUdid(data.udid) || String(f.get('sig')) !== (await sign(env.GITHUB_TOKEN, data.udid))) {
        return page(env, t.bad, `<p>${escapeHtml(t.bad)}</p>`);
      }
      const ok = await createIssue(env, data);
      const back = env.PAGE_URL ? `<a class="btn" href="${escapeHtml(env.PAGE_URL)}">${escapeHtml(t.back)}</a>` : '';
      return ok
        ? page(env, t.sent, `<h1>✓ ${escapeHtml(t.sent)}</h1><p>${escapeHtml(t.sentHelp)}</p>${back}`)
        : page(env, t.failed, `<p>${escapeHtml(t.failed)}</p><p><code>${escapeHtml(data.udid)}</code></p>${back}`);
    }

    return new Response('Not found', { status: 404 });
  },
};
