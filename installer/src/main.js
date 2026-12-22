import {
  STEPS,
  INSTALL_STEPS,
  canContinue,
  describeDevice,
  pickDevice,
  developerModeNeeded,
  installStepStates,
  installStepTitle,
  smsOptions,
  cleanCode,
  updateText,
  updateProgressText,
  expiryState,
  expiryText,
  sizeText,
  lifePercent,
  shortDate,
  appsVerdict,
  stationVerdict,
  cleanTeam,
} from './wizard.js';
import { t, setLang, getLang } from './i18n.js';

const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);
const listen = (event, cb) => window.__TAURI__.event.listen(event, (e) => cb(e.payload));
const $ = (sel) => document.querySelector(sel);
const nowSec = () => Math.floor(Date.now() / 1000);

const state = {
  page: null,
  // 安裝精靈
  step: 0,
  serviceOk: null,
  devices: [],
  selected: null,
  account: null,
  sourceUrl: null,
  // 選的是電腦裡的 IPA，不是下載頁上的 app
  localIpa: false,
  choice: null,
  installing: false,
  installed: false,
  installFailed: false,
  loggingIn: false,
  installStep: null,
  installPercent: null,
  // 我的 App 與設定
  managed: [],
  refreshing: null,
  autostart: false,
  saved: null,
  update: null,
  // 簽名站
  station: null,
  stationBusy: false,
  stationUsb: false,
  stationStep: null,
  usbPercent: null,
  usbTarget: null,
  stationDevices: [],
  requests: [],
};

/** Rust 端的錯誤是 { kind, message }，其他地方可能直接丟字串。 */
const errorText = (e) => (e && typeof e === 'object' && 'message' in e ? e.message : String(e));

// ───── 小工具 ─────

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text != null) node.textContent = text;
  return node;
}

const SVG = 'http://www.w3.org/2000/svg';
function icon(name) {
  const svg = document.createElementNS(SVG, 'svg');
  const use = document.createElementNS(SVG, 'use');
  use.setAttribute('href', `#i-${name}`);
  svg.append(use);
  return svg;
}

function tile(color, name, big = false) {
  const span = el('span', `tile ${color}${big ? ' big' : ''}`);
  span.append(icon(name));
  return span;
}

function button(label, kind, onClick, { disabled = false, busy = false } = {}) {
  const b = el('button', `btn ${kind}${busy ? ' busy' : ''}`.trim(), label);
  b.type = 'button';
  b.disabled = disabled;
  if (onClick) b.addEventListener('click', onClick);
  return b;
}

const STATUS_ICON = { ok: 'check', bad: 'alert', busy: 'refresh' };

/** 頁面上的提示列：kind 是 ''、ok、bad、busy。 */
function setStatus(node, text, kind = '') {
  node.className = `banner ${kind}`.trim();
  node.replaceChildren();
  if (!text) return;
  if (STATUS_ICON[kind]) node.append(icon(STATUS_ICON[kind]));
  node.append(el('span', '', text));
}

/** 行內的小狀態（手機設定那一步）。 */
function setInline(node, text, kind = '') {
  node.className = `inline-status ${kind}`.trim();
  node.textContent = text;
}

/**
 * 每頁開頭的狀態列：狀態色方塊、一句結論、一句原因、右邊最多一顆主要按鈕。
 * tone：ok / warn / bad / idle / busy，對應方塊顏色。
 */
function renderHero(node, { tone, iconName, title, text, actions = [] }) {
  const color = tone === 'busy' ? 'blue' : tone;
  const body = el('div', 'hero-text');
  body.append(el('h2', '', title));
  if (text) body.append(el('p', '', text));
  const row = el('div', 'hero-actions');
  row.append(...actions);
  node.replaceChildren(tile(color, iconName, true), body, row);
}

/** app 圖示：有網址就用圖片，載入失敗或沒有就顯示名字第一個字。 */
function appIcon(name, url) {
  const letter = el('span', 'tile big letter blue', (name || '?').slice(0, 1).toUpperCase());
  if (!url) return letter;
  const img = el('img', 'tile big');
  img.alt = '';
  img.src = url;
  img.addEventListener('error', () => img.replaceWith(letter));
  return img;
}

function lifeLine(expiresAt, now) {
  const wrap = el('div', 'life');
  const bar = el('span', 'life-bar');
  const fill = el('span');
  fill.style.width = `${lifePercent(expiresAt, now)}%`;
  bar.append(fill);
  wrap.append(bar, el('span', 'life-text', expiryText(expiresAt, now)));
  return wrap;
}

// ───── 頁面切換 ─────

// localStorage 的鍵沿用改名前的 openship. 前綴，升級後原本的設定才會保留。
const devToolsOn = () => {
  const pref = localStorage.getItem('openship.devtools');
  return pref === null ? Boolean(state.station?.configured) : pref === '1';
};

let polling = null;
function stopPolling() {
  clearInterval(polling);
  polling = null;
}

async function go(page) {
  if (state.page === 'install' && page !== 'install' && state.installing) return;
  stopPolling();
  state.page = page;
  document.body.classList.toggle('no-sidebar', page === 'welcome');
  document.querySelectorAll('main > section').forEach((sec) => {
    sec.hidden = sec.dataset.page !== page;
  });
  document.querySelectorAll('.nav-item').forEach((item) => {
    const current = item.dataset.page === page;
    item.classList.toggle('current', current);
    if (current) item.setAttribute('aria-current', 'page');
    else item.removeAttribute('aria-current');
  });
  $('#content').scrollTop = 0;
  await enterPage(page);
}

async function enterPage(page) {
  if (page === 'apps') await showApps();
  if (page === 'install') enterStep(STEPS[state.step].id);
  if (page === 'station') await loadStation();
  if (page === 'usb') {
    await loadStation();
    await loadStationDevices();
    polling = setInterval(() => !state.stationBusy && loadStationDevices(), 3000);
  }
  if (page === 'requests') await loadRequests();
  if (page === 'station-settings') renderStationSettings();
  if (page === 'settings') await showSettings();
}

/** 側邊欄：開發者區要不要顯示，以及各項的數字標記。 */
function renderNav() {
  const dev = devToolsOn();
  $('#nav-dev').hidden = !dev;
  const v = state.station;
  const configured = Boolean(v?.configured);
  document.querySelectorAll('[data-needs-station]').forEach((n) => (n.hidden = !configured));
  $('#nav-requests').hidden = !(configured && v.info);

  const now = nowSec();
  const urgent = state.managed.filter((a) => expiryState(a.expires_at, now) !== 'ok' || a.last_error).length;
  const appsBadge = $('#nav-apps-badge');
  appsBadge.hidden = urgent === 0;
  appsBadge.textContent = urgent;
  // 只有快到期是橙色；已過期或續簽失敗是紅色
  appsBadge.classList.toggle('warn', !state.managed.some((a) => expiryState(a.expires_at, now) === 'expired' || a.last_error));

  const verdict = stationVerdict(v, state.stationBusy, now);
  const stationBadge = $('#nav-station-badge');
  const needs = configured && ['team', 'error', 'never', 'new', 'expiring'].includes(verdict);
  stationBadge.hidden = !needs;
  stationBadge.textContent = '!';
  stationBadge.classList.toggle('warn', verdict !== 'error');

  const reqBadge = $('#nav-requests-badge');
  reqBadge.hidden = state.requests.length === 0;
  reqBadge.textContent = state.requests.length;

  $('#nav-settings-badge').hidden = !state.update?.latest;
}

// ───── 第一次開啟 ─────

$('#welcome-user').addEventListener('click', () => {
  localStorage.setItem('openship.welcomed', '1');
  localStorage.setItem('openship.devtools', '0');
  renderNav();
  startWizard();
});
$('#welcome-dev').addEventListener('click', () => {
  localStorage.setItem('openship.welcomed', '1');
  localStorage.setItem('openship.devtools', '1');
  renderNav();
  go(state.station?.configured ? 'station' : 'station-settings');
});

// ───── 我的 App ─────

async function loadManaged() {
  try {
    state.managed = await invoke('managed_apps');
  } catch {
    state.managed = [];
  }
}

async function loadAccountState() {
  state.autostart = await invoke('autostart_enabled').catch(() => false);
  state.saved = await invoke('saved_apple_id').catch(() => null);
}

async function showApps() {
  await Promise.all([loadManaged(), loadAccountState()]);
  renderApps();
  renderNav();
}

function renderApps() {
  const now = nowSec();
  const v = appsVerdict(state.managed, now, { autostart: state.autostart, saved: state.saved });
  const busy = Boolean(state.refreshing);
  const refresh = (a) => button(busy ? t('app.refreshing') : t('app.refresh'), 'primary', () => refreshApp(a), { disabled: busy, busy });
  const install = (kind) => {
    const b = button('', kind, startWizard);
    b.append(icon('plus'), el('span', '', t('apps.install')));
    return b;
  };
  const hero = {
    empty: { tone: 'idle', iconName: 'apps', title: t('apps.empty.title'), text: t('apps.empty.text'), actions: [button(t('apps.empty.action'), 'primary', startWizard)] },
    expired: () => ({ tone: 'bad', iconName: 'alert', title: t('apps.expired.title', { name: v.app.name }), text: t('apps.expired.text'), actions: [refresh(v.app)] }),
    failed: () => ({ tone: 'bad', iconName: 'alert', title: t('apps.failed.title', { name: v.app.name }), text: v.app.last_error, actions: [refresh(v.app)] }),
    soon: () => ({ tone: 'warn', iconName: 'refresh', title: t('apps.soon.title', { name: v.app.name }), text: t('apps.soon.text', { expiry: expiryText(v.app.expires_at, now) }), actions: [refresh(v.app)] }),
    paused: () => ({ tone: 'warn', iconName: 'pause', title: t('apps.paused.title'), text: t(`apps.paused.${v.reason}`), actions: [button(t('apps.paused.action'), 'primary', () => go('settings'))] }),
    ok: () => ({ tone: 'ok', iconName: 'check', title: t('apps.ok.title'), text: t('apps.ok.text', { count: v.count }), actions: [install('')] }),
  }[v.kind];
  renderHero($('#apps-hero'), typeof hero === 'function' ? hero() : hero);

  const empty = state.managed.length === 0;
  $('#apps-list-title').hidden = empty;
  $('#apps-foot').hidden = empty;
  $('#app-list').replaceChildren(
    ...state.managed.map((a) => {
      const li = el('li', `row app-row has-tile ${expiryState(a.expires_at, now)}`);
      const main = el('div', 'row-main');
      const name = el('div', 'app-name');
      name.append(el('strong', '', a.name), el('span', 'pill', a.version));
      const meta = el('span', 'meta');
      meta.append(el('span', `status-dot ${a.connected ? 'on' : ''}`), document.createTextNode(`${a.device_name} · ${a.connected ? t('app.connected') : t('app.disconnected')}`));
      main.append(name, meta, lifeLine(a.expires_at, now));
      if (a.last_error) main.append(el('span', 'row-error', t('app.lastError', { error: a.last_error })));
      const mine = state.refreshing === `${a.udid}/${a.bundle_id}`;
      const actions = el('div', 'actions');
      actions.append(
        button(mine ? t('app.refreshing') : t('app.refresh'), 'small', () => refreshApp(a), { disabled: busy, busy: mine }),
        button(t('app.forget'), 'destructive plain small', () => forgetApp(a), { disabled: busy }),
      );
      li.append(appIcon(a.name, a.icon_url), main, actions);
      return li;
    }),
  );
}

async function refreshApp(a) {
  state.refreshing = `${a.udid}/${a.bundle_id}`;
  setStatus($('#home-status'), t('app.refreshStatus', { name: a.name }), 'busy');
  renderApps();
  try {
    await invoke('refresh_app', { udid: a.udid, bundleId: a.bundle_id });
    setStatus($('#home-status'), t('app.refreshed', { name: a.name }), 'ok');
  } catch (e) {
    setStatus($('#home-status'), errorText(e), 'bad');
  } finally {
    state.refreshing = null;
    await showApps();
  }
}

async function forgetApp(a) {
  if (!confirm(t('app.forgetConfirm', { name: a.name, expiry: expiryText(a.expires_at, nowSec()) }))) return;
  await invoke('forget_app', { udid: a.udid, bundleId: a.bundle_id });
  await showApps();
}

// ───── 設定 ─────

async function showSettings() {
  await loadAccountState();
  $('#autostart').checked = state.autostart;
  $('#home-account').textContent = state.saved ?? t('settings.noAccount');
  $('#home-logout').hidden = !state.saved;
  $('#dev-tools').checked = devToolsOn();
  $('#language').value = getLang();
  renderUpdate();
}

$('#autostart').addEventListener('change', async (e) => {
  try {
    await invoke('set_autostart', { enabled: e.target.checked });
    state.autostart = e.target.checked;
    setStatus($('#settings-status'), '');
  } catch (err) {
    e.target.checked = !e.target.checked;
    setStatus($('#settings-status'), errorText(err), 'bad');
  }
});
$('#home-logout').addEventListener('click', async () => {
  if (!confirm(t('home.logoutConfirm'))) return;
  await invoke('apple_logout', { forget: true });
  state.account = null;
  showSettings();
});
$('#dev-tools').addEventListener('change', (e) => {
  localStorage.setItem('openship.devtools', e.target.checked ? '1' : '0');
  renderNav();
});

// ───── 安裝精靈 ─────

function startWizard() {
  state.step = 0;
  state.installed = false;
  state.installFailed = false;
  state.installStep = null;
  go('install');
}

function renderWizard() {
  const id = STEPS[state.step].id;
  $('#wizard-title').textContent = t('wizard.title');
  $('#wizard-count').textContent = t('wizard.count', { n: state.step + 1, total: STEPS.length, step: STEPS[state.step].title });
  $('#steps').replaceChildren(
    ...STEPS.map((_, i) => el('li', i === state.step ? 'current' : i < state.step ? 'done' : '')),
  );
  document.querySelectorAll('.wizard-body > [data-step]').forEach((div) => {
    div.hidden = div.dataset.step !== id;
  });

  const back = $('#back');
  const first = state.step === 0;
  back.textContent = first ? t('nav.cancel') : t('nav.back');
  back.hidden = first && state.managed.length === 0;
  back.disabled = state.installing;

  const next = $('#next');
  const last = state.step === STEPS.length - 1;
  let why = '';
  next.classList.remove('busy');
  if (id === 'account' && !state.account) {
    // 登入這一步，底部的主要按鈕就是登入；成功後自動到下一步
    next.textContent = $('#login-form').hidden ? t('account.useSaved') : t('account.submit');
    next.disabled = state.loggingIn;
    next.classList.toggle('busy', Boolean(state.loggingIn));
  } else if (id === 'install' && !state.installed) {
    // 安裝這一步，底部的主要按鈕就是「開始安裝」
    next.textContent = state.installing ? t('install.start') : state.installFailed ? t('install.retry') : t('install.start');
    next.disabled = state.installing || !state.choice;
    next.classList.toggle('busy', state.installing);
  } else {
    next.textContent = last ? t('nav.finish') : t('nav.next');
    next.disabled = state.installing || !canContinue(id, state);
    if (next.disabled && !state.installing) why = t(`wizard.why.${id}`);
  }
  $('#next-why').textContent = why;
}

function enterStep(id) {
  stopPolling();
  if (id === 'env') checkEnvironment();
  if (id === 'device') {
    $('#device-hint').textContent = t('device.searching');
    pollDevices();
    polling = setInterval(pollDevices, 2000);
  }
  if (id === 'account') prepareAccount();
  if (id === 'app' && !$('#source-url').value) {
    $('#source-url').value = localStorage.getItem('openship.source') ?? '';
  }
  if (id === 'install') renderInstall();
  if (id === 'phone') {
    checkDeveloperMode();
    polling = setInterval(checkDeveloperMode, 3000);
  }
  renderWizard();
}

function step(delta) {
  state.step = Math.min(Math.max(state.step + delta, 0), STEPS.length - 1);
  enterStep(STEPS[state.step].id);
}

$('#next').addEventListener('click', () => {
  const id = STEPS[state.step].id;
  if (id === 'account' && !state.account) {
    loginNow();
    return;
  }
  if (id === 'install' && !state.installed) {
    installApp();
    return;
  }
  if (state.step === STEPS.length - 1) {
    go('apps');
    return;
  }
  step(1);
});
$('#back').addEventListener('click', () => {
  if (state.step === 0) go('apps');
  else step(-1);
});

// 檢查環境

async function checkEnvironment() {
  renderHero($('#env-hero'), { tone: 'idle', iconName: 'computer', title: t('env.checking') });
  const env = await invoke('environment').catch((e) => ({ service_ok: false, message: errorText(e) }));
  state.serviceOk = env.service_ok;
  renderHero($('#env-hero'), {
    tone: env.service_ok ? 'ok' : 'bad',
    iconName: env.service_ok ? 'check' : 'computer',
    title: env.service_ok ? t('env.ok.title') : t('env.bad.title'),
    text: env.message,
  });
  $('#env-actions').hidden = env.service_ok;
  renderWizard();
}
$('#env-retry').addEventListener('click', checkEnvironment);

// 裝置

function deviceRow(d, selected) {
  const li = el('li', `row has-tile${selected ? ' selected' : ''}`);
  li.tabIndex = 0;
  li.setAttribute('role', 'radio');
  li.setAttribute('aria-checked', String(selected));
  const main = el('div', 'row-main');
  main.append(el('span', '', describeDevice(d)));
  const badge = el('span', `badge ${d.trusted ? 'ok' : 'warn'}`, d.trusted ? t('device.trusted') : t('device.untrusted'));
  li.append(tile(d.trusted ? 'blue' : 'gray', 'phone'), main, badge, el('span', 'radio'));
  return li;
}

function renderDevices() {
  $('#device-list').replaceChildren(
    ...state.devices.map((d) => {
      const li = deviceRow(d, d.udid === state.selected);
      const pick = () => {
        if (state.selected !== d.udid) {
          state.selected = d.udid;
          state.installed = false;
        }
        renderDevices();
        renderWizard();
      };
      li.addEventListener('click', pick);
      li.addEventListener('keydown', (e) => (e.key === 'Enter' || e.key === ' ') && (e.preventDefault(), pick()));
      return li;
    }),
  );
  if (state.devices.length) $('#device-hint').textContent = '';
}

async function pollDevices() {
  try {
    state.devices = await invoke('devices');
    if (!state.devices.length) $('#device-hint').textContent = t('device.none');
  } catch (e) {
    state.devices = [];
    $('#device-hint').textContent = errorText(e);
  }
  state.selected = pickDevice(state.devices, state.selected);
  renderDevices();
  renderWizard();
}

const selectedDevice = () => state.devices.find((x) => x.udid === state.selected);

// 登入 Apple ID

function showTwoFactor(params) {
  $('#tfa').hidden = false;
  $('#tfa-code').value = '';
  const err = $('#tfa-error');
  err.hidden = !params?.lastError;
  err.textContent = params?.lastError ? t('tfa.wrong', { error: params.lastError }) : '';
  $('#tfa-sms').replaceChildren(
    ...smsOptions(params).map((opt) => button(opt.label, 'plain small', () => answerTwoFactor({ kind: 'sms', id: opt.id }))),
  );
  $('#tfa-code').focus();
}

async function answerTwoFactor(answer) {
  $('#tfa').hidden = true;
  try {
    await invoke('answer_two_factor', { answer });
  } catch (e) {
    setStatus($('#login-status'), errorText(e), 'bad');
  }
}

async function runLogin(call) {
  const status = $('#login-status');
  state.loggingIn = true;
  renderWizard();
  setStatus(status, t('account.signingIn'), 'busy');
  try {
    state.account = await call();
    setStatus(status, t('account.signedIn', { email: state.account }), 'ok');
    // 登入成功就直接到下一步，少按一次
    setTimeout(() => state.page === 'install' && STEPS[state.step].id === 'account' && step(1), 700);
  } catch (e) {
    state.account = null;
    setStatus(status, errorText(e), 'bad');
  } finally {
    // 密碼不留在畫面上
    $('#apple-password').value = '';
    $('#tfa').hidden = true;
    state.loggingIn = false;
    renderWizard();
  }
}

/** 有記住的帳號就用它登入，否則用表單填的帳號密碼。 */
function loginNow() {
  if (state.loggingIn) return;
  if ($('#login-form').hidden) {
    runLogin(() => invoke('apple_login_saved'));
    return;
  }
  const form = $('#login-form');
  if (!form.reportValidity()) return;
  const email = $('#apple-id').value.trim();
  const password = $('#apple-password').value;
  const remember = $('#remember').checked;
  runLogin(() => invoke('apple_login', { email, password, remember }));
}

$('#login-form').addEventListener('submit', (event) => {
  event.preventDefault();
  loginNow();
});
$('#login-form').addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && e.target.matches('input:not([type="checkbox"])')) {
    e.preventDefault();
    loginNow();
  }
});

async function prepareAccount() {
  if (state.account) {
    $('#saved-login').hidden = true;
    $('#login-form').hidden = true;
    setStatus($('#login-status'), t('account.signedIn', { email: state.account }), 'ok');
    return;
  }
  const saved = await invoke('saved_apple_id').catch(() => null);
  $('#saved-login').hidden = !saved;
  $('#login-form').hidden = Boolean(saved);
  if (saved) $('#saved-email').textContent = saved;
  renderWizard();
}

$('#saved-other').addEventListener('click', () => {
  $('#saved-login').hidden = true;
  $('#login-form').hidden = false;
  $('#apple-id').focus();
  renderWizard();
});
$('#tfa-submit').addEventListener('click', () => answerTwoFactor({ kind: 'code', code: cleanCode($('#tfa-code').value) }));
$('#tfa-code').addEventListener('keydown', (e) => {
  if (e.key === 'Enter') $('#tfa-submit').click();
});
$('#tfa-cancel').addEventListener('click', () => answerTwoFactor({ kind: 'abort' }));

// 選擇 app

async function loadSource() {
  const status = $('#source-status');
  const input = $('#source-url');
  state.choice = null;
  state.localIpa = false;
  $('#source-apps').replaceChildren();
  setStatus(status, t('source.loading'), 'busy');
  $('#source-load').disabled = true;
  $('#ipa-pick').disabled = true;
  renderWizard();
  try {
    const r = await invoke('source_apps', { url: input.value });
    input.value = r.url;
    state.sourceUrl = r.url;
    localStorage.setItem('openship.source', r.url);
    setStatus(status, '');
    renderSourceApps(r.apps);
    if (r.apps.length === 1) chooseApp(r.apps[0]);
  } catch (e) {
    setStatus(status, errorText(e), 'bad');
  } finally {
    $('#source-load').disabled = false;
    $('#ipa-pick').disabled = false;
  }
}

/** 選電腦裡的 IPA；路徑留在 Rust 端，這裡只拿到 app 的名稱與版本。按取消就維持原本的選擇。 */
async function pickIpa() {
  const status = $('#source-status');
  $('#source-load').disabled = true;
  $('#ipa-pick').disabled = true;
  try {
    const a = await invoke('pick_ipa');
    if (!a) return;
    state.localIpa = true;
    setStatus(status, '');
    renderSourceApps([a]);
    chooseApp(a);
  } catch (e) {
    setStatus(status, errorText(e), 'bad');
  } finally {
    $('#source-load').disabled = false;
    $('#ipa-pick').disabled = false;
  }
}

function renderSourceApps(apps) {
  $('#source-apps').replaceChildren(
    ...apps.map((a) => {
      const li = el('li', 'row has-tile');
      li.dataset.bundle = a.bundle_id;
      li.tabIndex = 0;
      li.setAttribute('role', 'radio');
      const main = el('div', 'row-main');
      const name = el('div', 'app-name');
      name.append(el('strong', '', a.name), el('span', 'pill', a.version));
      main.append(name, el('span', 'row-sub', sizeText(a.size)));
      li.append(appIcon(a.name, a.icon_url), main, el('span', 'radio'));
      li.addEventListener('click', () => chooseApp(a));
      li.addEventListener('keydown', (e) => (e.key === 'Enter' || e.key === ' ') && (e.preventDefault(), chooseApp(a)));
      return li;
    }),
  );
}

function chooseApp(a) {
  state.choice = a;
  state.installed = false;
  document.querySelectorAll('#source-apps li').forEach((li) => {
    const on = li.dataset.bundle === a.bundle_id;
    li.classList.toggle('selected', on);
    li.setAttribute('aria-checked', String(on));
  });
  renderWizard();
}

$('#source-load').addEventListener('click', loadSource);
$('#ipa-pick').addEventListener('click', pickIpa);
$('#source-url').addEventListener('keydown', (e) => {
  if (e.key === 'Enter') loadSource();
});

// 安裝

function renderInstall() {
  const a = state.choice;
  const summary = $('#install-summary');
  summary.replaceChildren();
  if (a) {
    const row = el('div', 'row has-tile');
    const main = el('div', 'row-main');
    const name = el('div', 'app-name');
    name.append(el('strong', '', a.name), el('span', 'pill', a.version));
    const d = selectedDevice();
    main.append(name, el('span', 'row-sub', t('install.to', { device: d ? describeDevice(d) : 'iPhone' })));
    row.append(appIcon(a.name, a.icon_url), main);
    summary.append(row);
  }
  const states = installStepStates(state.installStep);
  $('#install-steps').replaceChildren(
    ...INSTALL_STEPS.map((s, i) => {
      const li = el('li', states[i], installStepTitle(s, state.localIpa));
      if (s.id === 'install' && states[i] === 'current' && state.installPercent != null) li.append(el('span', 'pct', `${state.installPercent}%`));
      return li;
    }),
  );
}

function showCerts(certs) {
  $('#certs').hidden = false;
  $('#certs-list').replaceChildren(
    ...certs.map((c) => {
      const label = el('label');
      const box = el('input');
      box.type = 'checkbox';
      box.checked = true;
      box.value = c.serial_number;
      label.append(box, el('span', '', [c.machine_name || t('certs.unknown'), c.name].filter(Boolean).join(' · ')));
      const li = el('li');
      li.append(label);
      return li;
    }),
  );
}

async function answerCerts(revoke) {
  const serials = revoke ? [...document.querySelectorAll('#certs-list input:checked')].map((b) => b.value) : null;
  $('#certs').hidden = true;
  await invoke('answer_max_certs', { serials }).catch(() => {});
}
$('#certs-revoke').addEventListener('click', () => answerCerts(true));
$('#certs-cancel').addEventListener('click', () => answerCerts(false));

async function installApp() {
  const status = $('#install-status');
  state.installing = true;
  state.installed = false;
  state.installStep = null;
  state.installPercent = null;
  setStatus(status, '');
  renderInstall();
  renderWizard();
  try {
    if (state.localIpa) {
      await invoke('install_local', { udid: state.selected });
    } else {
      await invoke('install_from_source', {
        udid: state.selected,
        sourceUrl: state.sourceUrl,
        bundleId: state.choice.bundle_id,
      });
    }
    state.installed = true;
    state.installStep = 'done';
    setStatus(status, t('install.done', { name: state.choice.name }), 'ok');
  } catch (e) {
    setStatus(status, errorText(e), 'bad');
    if (e?.kind === 'auth') state.account = null;
  } finally {
    state.installing = false;
    $('#certs').hidden = true;
    state.installFailed = !state.installed;
    renderInstall();
    renderWizard();
  }
}

// 手機上的設定

async function checkDeveloperMode() {
  const d = selectedDevice();
  const status = $('#devmode-status');
  if (d && !developerModeNeeded(d.ios_version)) {
    setInline(status, t('phone.notNeeded', { version: d.ios_version }), 'ok');
    $('#devmode-actions').hidden = true;
    return;
  }
  try {
    const r = await invoke('developer_mode', { udid: state.selected });
    if (r.enabled === true) {
      setInline(status, t('phone.devmodeOn'), 'ok');
      $('#devmode-actions').hidden = true;
    } else if (r.enabled === false) {
      setInline(status, t('phone.devmodeOff'), 'bad');
      $('#devmode-actions').hidden = false;
    } else {
      setInline(status, '');
    }
  } catch {
    // 手機重新開機中連不上是正常的，下一輪再試
    setInline(status, t('phone.waiting'));
  }
}

$('#devmode-reveal').addEventListener('click', async () => {
  try {
    await invoke('reveal_developer_mode', { udid: state.selected });
    setInline($('#devmode-status'), t('phone.revealed'));
  } catch (e) {
    setInline($('#devmode-status'), errorText(e), 'bad');
  }
});

// ───── Navetta 自己的更新 ─────

function renderUpdate() {
  const info = state.update;
  $('#update-install').hidden = !info?.latest;
  if (info?.latest) $('#update-install').textContent = t('update.installTo', { version: info.latest });
  if (info) $('#update-status').textContent = updateText(info, state.updateCheckedAt);
}

async function checkUpdate() {
  $('#update-status').textContent = t('update.checking');
  $('#update-check').disabled = true;
  try {
    state.update = await invoke('check_update');
    state.updateCheckedAt = new Date().toLocaleTimeString(getLang(), { hour: '2-digit', minute: '2-digit' });
    renderUpdate();
  } catch (e) {
    $('#update-status').textContent = errorText(e);
  } finally {
    $('#update-check').disabled = false;
    renderNav();
  }
}

async function installUpdate() {
  if (state.installing || state.refreshing || state.stationBusy) {
    alert(t('update.busy'));
    return;
  }
  $('#update-install').disabled = true;
  $('#update-check').disabled = true;
  $('#update-status').textContent = t('update.preparing');
  try {
    // 成功的話 Navetta 會關閉並重新開啟，不會回到這裡
    await invoke('install_update');
  } catch (e) {
    $('#update-status').textContent = errorText(e);
    $('#update-install').disabled = false;
    $('#update-check').disabled = false;
  }
}
$('#update-check').addEventListener('click', checkUpdate);
$('#update-install').addEventListener('click', installUpdate);

// ───── 簽名站（開發者） ─────

const STATION_STEPS = ['download', 'sign', 'upload'];
// 接線安裝多一步：簽好上傳後用 USB 裝進 iPhone
const STATION_USB_STEPS = [...STATION_STEPS, 'install'];

async function loadStation() {
  state.station = await invoke('station_status').catch(() => null);
  if (state.station?.configured && state.station.info) {
    state.requests = await invoke('station_requests').catch(() => state.requests);
  }
  renderNav();
  renderStationPage();
}

/** 目前在哪個簽名站的頁面，就重畫哪一頁。 */
function renderStationPage() {
  if (state.page === 'station') renderStation();
  if (state.page === 'usb') renderUsb();
  if (state.page === 'requests') renderRequests();
  if (state.page === 'station-settings') renderStationSettings();
}

/** 缺 Team ID 時，主要動作是把要貼進 navetta.yaml 的設定複製起來。 */
function copyTeam(team) {
  const b = button(t('station.copy'), 'primary', async () => {
    try {
      await navigator.clipboard.writeText(`ios:\n  developer_signing:\n    team_id: ${team}\n`);
      setStatus($('#station-status'), t('station.copied'), 'ok');
    } catch (e) {
      setStatus($('#station-status'), errorText(e), 'bad');
    }
  });
  return b;
}

const signNow = () => stationTask($('#station-status'), null, () => invoke('station_sign_now'), () => t('station.done'));

function renderStation() {
  const v = state.station;
  const now = nowSec();
  const verdict = stationVerdict(v, state.stationBusy && !state.stationUsb, now);
  const team = cleanTeam(v?.team_id);
  const sign = (label, kind = 'primary') => button(label, kind, signNow, { disabled: state.stationBusy });
  const appName = v?.info ? v.info.app_name : '';
  const hero = {
    none: { tone: 'idle', iconName: 'seal', title: t('station.none.title'), text: t('station.none.text'), actions: [button(t('station.none.action'), 'primary', () => go('station-settings'))] },
    busy: { tone: 'busy', iconName: 'seal', title: t('station.busy.title'), text: t('station.busy.text') },
    team: { tone: 'warn', iconName: 'key', title: t('station.team.title'), text: t('station.team.text'), actions: [copyTeam(team)] },
    error: { tone: 'bad', iconName: 'alert', title: t('station.error.title'), text: v?.last_error, actions: [sign(t('station.retry'))] },
    never: { tone: 'warn', iconName: 'seal', title: t('station.never.title'), text: t('station.never.text'), actions: [sign(t('station.sign'))] },
    new: { tone: 'warn', iconName: 'download', title: t('station.new.title', { version: v?.info?.version }), text: t('station.new.text'), actions: [sign(t('station.sign'))] },
    expiring: { tone: 'warn', iconName: 'refresh', title: t('station.expiring.title'), text: t('station.expiring.text', { expiry: v?.expires_at ? expiryText(v.expires_at, now) : '' }), actions: [sign(t('station.resign'))] },
    ok: { tone: 'ok', iconName: 'check', title: t('station.ok.title'), text: t('station.ok.text', { app: appName, version: v?.signed_version, date: v?.expires_at ? shortDate(v.expires_at) : '' }), actions: [sign(t('station.resign'), '')] },
  }[verdict];
  renderHero($('#station-hero'), hero);

  const showTeam = verdict === 'team';
  $('#station-team').hidden = !showTeam;
  $('#station-team').innerHTML = showTeam ? t('station.needTeam', { team }) : '';
  renderStationProgress();

  const configured = Boolean(v?.configured);
  const rows = [];
  if (configured) {
    const row = (label, value) => {
      const li = el('li', 'row');
      li.append(el('span', 'row-main', label));
      if (value instanceof Node) li.append(value);
      else li.append(el('span', 'row-value', value));
      return li;
    };
    rows.push(row(t('station.row.app'), v.info ? `${v.info.app_name} ${v.info.version}` : '—'));
    rows.push(row(t('station.row.signed'), v.signed_version ?? t('station.never')));
    if (v.expires_at) {
      const wrap = el('div', `row-value ${expiryState(v.expires_at, now)}`);
      wrap.append(lifeLine(v.expires_at, now));
      rows.push(row(t('station.row.valid'), wrap));
    }
    rows.push(row(t('station.row.page'), v.page_url ?? '—'));
    rows.push(row(t('station.row.account'), v.email ?? '—'));
  }
  $('#station-details').replaceChildren(...rows);
  $('#station-details').previousElementSibling.hidden = !configured;
  $('#station-details').nextElementSibling.hidden = !configured;
}

function renderStationProgress() {
  const steps = state.stationUsb ? STATION_USB_STEPS : STATION_STEPS;
  const at = steps.indexOf(state.stationStep);
  const items = () =>
    steps.map((id, i) => {
      const li = el('li', i < at ? 'done' : i === at ? 'current' : 'todo', t(`station.step.${id}`));
      if (id === 'install' && i === at && state.usbPercent != null) li.append(el('span', 'pct', `${state.usbPercent}%`));
      return li;
    });
  const show = state.stationBusy && at >= 0;
  const station = $('#station-progress');
  station.hidden = !show || state.stationUsb;
  station.replaceChildren(...items());
  const usb = $('#usb-progress');
  usb.hidden = !show || !state.stationUsb;
  usb.replaceChildren(...items());
}

// 接線安裝

async function loadStationDevices() {
  state.stationDevices = await invoke('devices').catch(() => []);
  if (state.page === 'usb') renderUsb();
}

function renderUsb() {
  const v = state.station;
  const list = state.stationDevices ?? [];
  if (!v?.configured) {
    renderHero($('#usb-hero'), { tone: 'idle', iconName: 'seal', title: t('station.none.title'), text: t('station.none.text'), actions: [button(t('station.none.action'), 'primary', () => go('station-settings'))] });
  } else if (state.stationBusy && state.stationUsb) {
    renderHero($('#usb-hero'), { tone: 'busy', iconName: 'cable', title: t('usb.busy.title', { name: state.usbTarget }), text: t('usb.busy.text') });
  } else if (!list.length) {
    renderHero($('#usb-hero'), { tone: 'idle', iconName: 'cable', title: t('usb.none.title'), text: t('usb.none.text') });
  } else if (!list.some((d) => d.trusted)) {
    renderHero($('#usb-hero'), { tone: 'warn', iconName: 'hand', title: t('usb.untrusted.title'), text: t('usb.untrusted.text') });
  } else {
    const d = list.find((x) => x.trusted);
    renderHero($('#usb-hero'), { tone: 'ok', iconName: 'cable', title: t('usb.ready.title', { name: d.name || 'iPhone' }), text: t('usb.ready.text') });
  }
  renderStationProgress();

  $('#station-devices').replaceChildren(
    ...list.map((d) => {
      const li = el('li', 'row has-tile');
      const main = el('div', 'row-main');
      main.append(el('span', '', describeDevice(d)), el('span', 'udid', d.udid));
      const actions = el('div', 'actions');
      if (!d.trusted) actions.append(el('span', 'badge warn', t('device.untrusted')));
      const mine = state.stationBusy && state.stationUsb && state.usbTarget === (d.name || 'iPhone');
      actions.append(button(t('station.usbInstall'), d.trusted ? 'primary small' : 'small', () => usbInstall(d), { disabled: !v?.configured || state.stationBusy || !d.trusted, busy: mine }));
      li.append(tile(d.trusted ? 'orange' : 'gray', 'phone'), main, actions);
      return li;
    }),
  );
}

function usbInstall(d) {
  const name = d.name || 'iPhone';
  state.stationUsb = true;
  state.usbTarget = name;
  state.usbPercent = null;
  stationTask($('#usb-status'), null, () => invoke('station_usb_install', { udid: d.udid }), () => t('station.usbDone', { name }));
}

$('#station-devices-refresh').addEventListener('click', loadStationDevices);

// iPhone 申請

async function loadRequests() {
  try {
    state.requests = await invoke('station_requests');
  } catch (e) {
    state.requests = [];
    setStatus($('#requests-status'), errorText(e), 'bad');
  }
  renderNav();
  renderRequests();
}

function renderRequests() {
  const n = state.requests.length;
  renderHero(
    $('#requests-hero'),
    n
      ? { tone: 'warn', iconName: 'inbox', title: t('requests.some.title', { count: n }), text: t('requests.some.text') }
      : { tone: 'ok', iconName: 'inbox', title: t('requests.none.title'), text: t('requests.none.text') },
  );
  $('#station-requests').replaceChildren(
    ...state.requests.map((r) => {
      const who = r.name || t('station.unnamed');
      const li = el('li', 'row has-tile');
      const main = el('div', 'row-main');
      const name = el('div', 'app-name');
      name.append(el('strong', '', who));
      if (r.product) name.append(el('span', 'pill', r.product));
      main.append(name, el('span', 'udid', r.udid));
      const actions = el('div', 'actions');
      actions.append(
        button(t('station.reject'), 'destructive plain small', () => rejectRequest(r), { disabled: state.stationBusy }),
        button(t('station.approve'), 'primary small', () => approveRequest(r), { disabled: state.stationBusy }),
      );
      li.append(tile('teal', 'phone'), main, actions);
      return li;
    }),
  );
}

function approveRequest(r) {
  const name = r.name || r.product || r.udid;
  stationTask($('#requests-status'), null, () => invoke('station_approve', { number: r.number }), () => t('station.approved', { name }));
}

async function rejectRequest(r) {
  if (!confirm(t('station.rejectConfirm', { name: r.name || r.udid }))) return;
  try {
    await invoke('station_reject', { number: r.number });
  } catch (e) {
    setStatus($('#requests-status'), errorText(e), 'bad');
  }
  loadRequests();
}

/** 簽名站的操作同時只做一件，期間按鈕都鎖住。status 是這次操作要顯示訊息的提示列。 */
async function stationTask(status, running, task, done) {
  if (state.stationBusy) return;
  state.stationBusy = true;
  state.stationStep = null;
  // 有進度清單的操作（簽名、接線安裝、核准）不另外顯示「進行中」的提示列，免得同一件事講三次
  setStatus(status, running ?? '', running ? 'busy' : '');
  renderNav();
  renderStationPage();
  try {
    await task();
    setStatus(status, done(), 'ok');
  } catch (e) {
    setStatus(status, errorText(e), 'bad');
  } finally {
    state.stationBusy = false;
    state.stationStep = null;
    state.stationUsb = false;
    state.usbPercent = null;
    await loadStation();
    if (state.page === 'usb') loadStationDevices();
  }
}

// 簽名站設定

function renderStationSettings() {
  const v = state.station;
  $('#station-reset-box').hidden = !v?.configured;
  if (v) {
    if (!$('#station-page').value) $('#station-page').value = v.page_url ?? '';
    if (!$('#station-email').value) $('#station-email').value = v.email ?? '';
  }
  $('#station-save').disabled = state.stationBusy;
}

$('#station-form').addEventListener('submit', (event) => {
  event.preventDefault();
  const args = {
    pageUrl: $('#station-page').value,
    token: $('#station-token').value,
    email: $('#station-email').value,
    password: $('#station-password').value,
  };
  let ok = false;
  stationTask(
    $('#station-settings-status'),
    t('station.saving'),
    async () => {
      try {
        await invoke('station_setup', args);
        ok = true;
      } finally {
        // token 與密碼不留在畫面上
        $('#station-token').value = '';
        $('#station-password').value = '';
      }
    },
    () => t('station.saved'),
  ).then(() => {
    if (ok) {
      localStorage.setItem('openship.devtools', '1');
      renderNav();
      go('station');
    }
  });
});

$('#station-reset').addEventListener('click', async () => {
  if (!confirm(t('station.resetConfirm'))) return;
  await invoke('station_reset').catch(() => {});
  $('#station-page').value = '';
  $('#station-email').value = '';
  await loadStation();
});

// ───── 側邊欄與連結 ─────

document.querySelectorAll('.nav-item').forEach((item) => {
  item.addEventListener('click', () => {
    if (item.dataset.page === 'install' && state.page !== 'install') startWizard();
    else go(item.dataset.page);
  });
});

document.querySelectorAll('[data-link]').forEach((btn) => {
  btn.addEventListener('click', () => invoke('open_link', { key: btn.dataset.link }).catch((e) => alert(errorText(e))));
});

// ───── Rust 端的事件 ─────

listen('navetta://two-factor', showTwoFactor);
listen('navetta://max-certs', showCerts);
listen('navetta://update-progress', (p) => {
  $('#update-status').textContent = updateProgressText(p.downloaded, p.total);
});
listen('navetta://install-progress', (p) => {
  state.installStep = p.step;
  state.installPercent = p.percent ?? null;
  renderInstall();
});
listen('navetta://station-progress', (s) => {
  state.stationStep = s;
  renderStationProgress();
});
listen('navetta://station-usb-progress', (p) => {
  state.usbPercent = p?.percent ?? null;
  renderStationProgress();
});
listen('navetta://station-changed', () => {
  if (!state.stationBusy) loadStation();
});
listen('navetta://apps-changed', async () => {
  await loadManaged();
  renderNav();
  if (state.page === 'apps') renderApps();
});

// ───── 語言 ─────

/** 把 HTML 裡固定的文字換成目前語言（字串都來自 i18n.js，不含使用者輸入）。 */
function applyStatic() {
  document.documentElement.lang = getLang();
  document.querySelectorAll('[data-i18n]').forEach((node) => {
    node.innerHTML = t(node.dataset.i18n);
  });
  // 窄視窗只剩圖示時，滑過去要看得到名稱
  document.querySelectorAll('.nav-item').forEach((item) => {
    item.title = item.querySelector('.label').textContent;
  });
}

$('#language').addEventListener('change', async (e) => {
  setLang(e.target.value);
  // Rust 端的右下角選單、通知與錯誤訊息也一起換
  await invoke('set_language', { lang: getLang() }).catch(() => {});
  applyStatic();
  renderUpdate();
  if (state.page === 'install') {
    if (!state.installing) enterStep(STEPS[state.step].id);
    renderInstall();
  } else {
    await enterPage(state.page);
  }
});

// ───── 啟動 ─────

(async () => {
  setLang(await invoke('get_language').catch(() => navigator.language));
  applyStatic();
  const source = await invoke('initial_source').catch(() => null);
  if (source) $('#source-url').value = source;
  await loadManaged();
  state.station = await invoke('station_status').catch(() => null);
  renderNav();
  checkUpdate();

  // 從下載頁帶來源開啟 → 直接安裝；有 app → 我的 App；開發者 → 簽名狀態；第一次 → 歡迎頁
  if (source) startWizard();
  else if (state.managed.length) go('apps');
  else if (state.station?.configured && devToolsOn()) go('station');
  else if (!localStorage.getItem('openship.welcomed')) go('welcome');
  else go('apps');

  // 到期天數會隨時間變，每分鐘更新一次畫面
  setInterval(() => {
    renderNav();
    if (state.page === 'apps' && !state.refreshing) renderApps();
  }, 60_000);
})();
