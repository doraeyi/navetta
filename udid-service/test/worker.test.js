import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker, { parseDeviceAttributes, validUdid, mobileconfig, issueBody, ISSUE_MARKER, escapeHtml } from '../worker.js';

const env = { REPO: 'u/r', APP_NAME: 'YiWallet', PAGE_URL: 'https://u.github.io/r/', GITHUB_TOKEN: 'secret' };
const UDID = '00008130-0012318E1A10001C';

/** 模擬 iPhone 回傳的資料：前後夾著簽章的二進位，中間是明文 plist。 */
function deviceReply(udid = UDID) {
  const xml = `<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>
<key>PRODUCT</key><string>iPhone16,1</string>
<key>UDID</key><string>${udid}</string>
<key>VERSION</key><string>22C152</string></dict></plist>`;
  return new Uint8Array([0x30, 0x82, 0xff, 0x00, ...new TextEncoder().encode(xml), 0xa0, 0x00, 0xff]);
}

test('UDID 格式', () => {
  assert.ok(validUdid(UDID));
  assert.ok(validUdid('a'.repeat(40)));
  assert.ok(!validUdid('123'));
  assert.ok(!validUdid(`${UDID}<script>`));
});

test('從 iPhone 回傳的資料讀出 UDID', () => {
  assert.deepEqual(parseDeviceAttributes(deviceReply()), { udid: UDID, product: 'iPhone16,1', version: '22C152' });
  assert.equal(parseDeviceAttributes(new Uint8Array([1, 2, 3])), null);
  assert.equal(parseDeviceAttributes(deviceReply('bad')), null);
});

test('描述檔指向 /callback', () => {
  const xml = mobileconfig('https://x.workers.dev', 'A & B');
  assert.match(xml, /<string>https:\/\/x\.workers\.dev\/callback<\/string>/);
  assert.match(xml, /<string>Profile Service<\/string>/);
  assert.match(xml, /A &amp; B/);
});

test('issue 內容有標記，名字不會換行', () => {
  const body = issueBody({ udid: UDID, product: 'iPhone16,1', version: '18', who: 'Amy\n- udid: x' });
  assert.ok(body.startsWith(ISSUE_MARKER));
  assert.match(body, new RegExp(`^- udid: ${UDID}$`, 'm'));
  assert.equal(body.match(/^- udid:/gm).length, 1);
});

test('跳脫 HTML', () => {
  assert.equal(escapeHtml('<a href="x">'), '&lt;a href=&quot;x&quot;&gt;');
});

test('完整流程：描述檔 → callback 301 → done → 送出開 issue', async () => {
  const origin = 'https://udid.example.dev';
  const home = await worker.fetch(new Request(`${origin}/`), env);
  assert.match(await home.text(), /profile\.mobileconfig/);

  const profile = await worker.fetch(new Request(`${origin}/profile.mobileconfig`), env);
  assert.equal(profile.headers.get('content-type'), 'application/x-apple-aspen-config');

  const cb = await worker.fetch(new Request(`${origin}/callback`, { method: 'POST', body: deviceReply() }), env);
  assert.equal(cb.status, 301);
  const done = new URL(cb.headers.get('location'));
  assert.equal(done.searchParams.get('udid'), UDID);

  const page = await (await worker.fetch(new Request(done), env)).text();
  assert.match(page, new RegExp(UDID));
  assert.match(page, /action="\/request"/);

  // 竄改 UDID 會被擋下
  const forged = new URL(done);
  forged.searchParams.set('udid', 'a'.repeat(40));
  assert.match(await (await worker.fetch(new Request(forged), env)).text(), /資料不正確/);

  let sent = null;
  const realFetch = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    sent = { url, body: JSON.parse(init.body), auth: init.headers.authorization };
    return new Response('{}', { status: 201 });
  };
  try {
    const form = new FormData();
    for (const k of ['udid', 'product', 'version', 'sig']) form.set(k, done.searchParams.get(k));
    form.set('who', 'Amy');
    const res = await worker.fetch(new Request(`${origin}/request`, { method: 'POST', body: form }), env);
    assert.match(await res.text(), /已送出申請/);
  } finally {
    globalThis.fetch = realFetch;
  }
  assert.equal(sent.url, 'https://api.github.com/repos/u/r/issues');
  assert.equal(sent.auth, 'Bearer secret');
  assert.match(sent.body.title, /Amy/);
  assert.ok(sent.body.body.includes(`- udid: ${UDID}`));
});
