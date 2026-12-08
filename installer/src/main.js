import {
  STEPS,
  INSTALL_STEPS,
  canContinue,
  describeDevice,
  pickDevice,
  developerModeNeeded,
  installStepStates,
  smsOptions,
  cleanCode,
  updateText,
  updateProgressText,
  expiryState,
  expiryText,
  sizeText,
  lifePercent,
  shortDate,
} from './wizard.js';
import { t, setLang, getLang } from './i18n.js';

const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);
const listen = (event, cb) => window.__TAURI__.event.listen(event, (e) => cb(e.payload));
const $ = (sel) => document.querySelector(sel);
const nowSec = () => Math.floor(Date.now() / 1000);

const state = {
  view: 'wizard',
  step: 0,
  serviceOk: null,
  devices: [],
  selected: null,
  account: null,
  sourceUrl: null,
  choice: null,
  installing: false,
  installed: false,
  installFailed: false,
  installStep: null,
  installPercent: null,
  managed: [],
  refreshing: null,
  station: null,
  stationBusy: false,
  stationUsb: false,
  stationDevices: [],
  stationStep: null,
  requests: [],
};

/** Rust 端的錯誤是 { kind, message }，其他地方可能直接丟字串。 */
const errorText = (e) => (e && typeof e === 'object' && 'message' in e ? e.message : String(e));

function setStatus(el, text, kind = '') {
  el.textContent = text;
  el.className = `status ${kind}`;
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text != null) node.textContent = text;
  return node;
}

function render() {
  const home = state.view === 'home';
  const wizard = state.view === 'wizard';
  const id = STEPS[state.step].id;
  $('#steps').hidden = !wizard;
  $('#home-side').hidden = !home;
  $('#open-station').hidden = state.view === 'station';
  $('#steps').replaceChildren(
    ...STEPS.map((s, i) => el('li', i === state.step ? 'current' : i < state.step ? 'done' : '', s.title)),
  );
  document.querySelectorAll('main section').forEach((sec) => {
    sec.hidden = wizard ? sec.dataset.step !== id : sec.dataset.view !== state.view;
  });
  $('#wizard-nav').hidden = !wizard;
  // 安裝進行中不能離開這一步
  $('#back').disabled = state.installing || (state.step === 0 && state.managed.length === 0);
  $('#back').textContent = state.step === 0 ? t('nav.home') : t('nav.back');
  $('#back').hidden = state.step === 0 && state.managed.length === 0;
  const last = state.step === STEPS.length - 1;
  $('#next').textContent = last ? t('nav.finish') : t('nav.next');
  $('#next').disabled = state.installing || !canContinue(id, state);
}

// ───── 我的 app ─────

async function loadManaged() {
  try {
    state.managed = await invoke('managed_apps');
  } catch {
    state.managed = [];
  }
  renderManaged();
}

/** app 圖示：有網址就用圖片，載入失敗或沒有就顯示名字第一個字。 */
function appIcon(name, url) {
  const letter = el('div', 'app-icon', (name || '?').slice(0, 1));
  if (!url) return letter;
  const img = el('img', 'app-icon');
  img.alt = '';
  img.src = url;
  img.addEventListener('error', () => img.replaceWith(letter));
  return img;
}

function renderManaged() {
  const now = nowSec();
  $('#app-list').replaceChildren(
    ...state.managed.map((a) => {
      const li = el('li', `app ${expiryState(a.expires_at, now)}`);
      const info = el('div', 'info');
      const title = el('div', 'title');
      title.append(el('strong', '', a.name), el('span', 'version', a.version));
      const meta = el('span', 'meta');
      meta.append(el('span', `dot ${a.connected ? 'on' : ''}`), document.createTextNode(`${a.device_name} · ${a.connected ? t('app.connected') : t('app.disconnected')}`));
      const life = el('div', 'life');
      const bar = el('span');
      bar.style.width = `${lifePercent(a.expires_at, now)}%`;
      life.append(bar);
      info.append(title, meta, el('span', 'expiry', expiryText(a.expires_at, now)), life);
      if (a.last_error) info.append(el('span', 'warn', t('app.lastError', { error: a.last_error })));
      const busy = state.refreshing === `${a.udid}/${a.bundle_id}`;
      const actions = el('div', 'actions');
      const refresh = el('button', '', busy ? t('app.refreshing') : t('app.refresh'));
      refresh.type = 'button';
      refresh.disabled = Boolean(state.refreshing);
      refresh.addEventListener('click', () => refreshApp(a));
      const forget = el('button', 'ghost', t('app.forget'));
      forget.type = 'button';
      forget.disabled = Boolean(state.refreshing);
      forget.addEventListener('click', () => forgetApp(a));
      actions.append(refresh, forget);
      li.append(appIcon(a.name, a.icon_url), info, actions);
      return li;
    }),
  );
}

/** 側邊欄的自動續簽狀態。 */
function renderSideStatus(autostart, saved) {
  const on = autostart && saved;
  $('#side-status').classList.toggle('off', !on);
  $('#side-status .dot').classList.toggle('on', on);
  $('#side-title').textContent = on ? t('side.on.title') : t('side.off.title');
  $('#side-text').textContent = on
    ? t('side.on.text')
    : saved
      ? t('side.off.autostart')
      : t('side.off.account');
}

async function refreshApp(a) {
  state.refreshing = `${a.udid}/${a.bundle_id}`;
  setStatus($('#home-status'), t('app.refreshStatus', { name: a.name }));
  renderManaged();
  try {
    await invoke('refresh_app', { udid: a.udid, bundleId: a.bundle_id });
    setStatus($('#home-status'), t('app.refreshed', { name: a.name }), 'ok');
  } catch (e) {
    setStatus($('#home-status'), `✗ ${errorText(e)}`, 'bad');
  } finally {
    state.refreshing = null;
    await loadManaged();
  }
}

async function forgetApp(a) {
  if (!confirm(t('app.forgetConfirm', { name: a.name, expiry: expiryText(a.expires_at, nowSec()) }))) return;
  await invoke('forget_app', { udid: a.udid, bundleId: a.bundle_id });
  await loadManaged();
  if (state.managed.length === 0) showWizard();
}

async function showHome() {
  state.view = 'home';
  await loadManaged();
  const autostart = await invoke('autostart_enabled').catch(() => false);
  $('#autostart').checked = autostart;
  const saved = await invoke('saved_apple_id').catch(() => null);
  $('#home-account').textContent = saved
    ? t('home.account', { email: saved })
    : t('home.noAccount');
  $('#home-logout').hidden = !saved;
  renderSideStatus(autostart, saved);
  render();
}

function showWizard() {
  state.view = 'wizard';
  state.step = 0;
  state.installed = false;
  state.installStep = null;
  onEnter(STEPS[0].id);
  render();
}

// ───── 檢查環境 ─────

async function checkEnvironment() {
  setStatus($('#env-status'), t('env.checking'));
  const env = await invoke('environment');
  state.serviceOk = env.service_ok;
  setStatus($('#env-status'), env.service_ok ? '✓ ' + env.message : '✗ ' + env.message, env.service_ok ? 'ok' : 'bad');
  render();
}

// ───── 裝置 ─────

function renderDevices() {
  $('#device-list').replaceChildren(
    ...state.devices.map((d) => {
      const li = el('li', d.udid === state.selected ? 'selected' : '');
      const badge = el('span', `badge ${d.trusted ? 'ok' : 'bad'}`, d.trusted ? t('device.trusted') : t('device.untrusted'));
      li.append(el('span', '', describeDevice(d)), badge);
      li.addEventListener('click', () => {
        if (state.selected !== d.udid) {
          state.selected = d.udid;
          state.installed = false;
        }
        renderDevices();
        render();
      });
      return li;
    }),
  );
  $('#device-hint').textContent = state.devices.length ? '' : t('device.none');
}

async function pollDevices() {
  try {
    state.devices = await invoke('devices');
  } catch (e) {
    state.devices = [];
    $('#device-hint').textContent = errorText(e);
  }
  state.selected = pickDevice(state.devices, state.selected);
  renderDevices();
  render();
}

const selectedDevice = () => state.devices.find((x) => x.udid === state.selected);

// ───── 登入 Apple ID ─────

function showTwoFactor(params) {
  $('#tfa').hidden = false;
  $('#tfa-code').value = '';
  const err = $('#tfa-error');
  err.hidden = !params?.lastError;
  err.textContent = params?.lastError ? t('tfa.wrong', { error: params.lastError }) : '';
  $('#tfa-sms').replaceChildren(
    ...smsOptions(params).map((opt) => {
      const b = el('button', 'secondary', opt.label);
      b.type = 'button';
      b.addEventListener('click', () => answerTwoFactor({ kind: 'sms', id: opt.id }));
      return b;
    }),
  );
  $('#tfa-code').focus();
}

async function answerTwoFactor(answer) {
  $('#tfa').hidden = true;
  try {
    await invoke('answer_two_factor', { answer });
  } catch (e) {
    setStatus($('#login-status'), `✗ ${errorText(e)}`, 'bad');
  }
}

async function runLogin(call) {
  const status = $('#login-status');
  $('#login-submit').disabled = true;
  $('#saved-use').disabled = true;
  setStatus(status, t('account.signingIn'));
  try {
    state.account = await call();
    setStatus(status, t('account.signedIn', { email: state.account }), 'ok');
  } catch (e) {
    state.account = null;
    setStatus(status, `✗ ${errorText(e)}`, 'bad');
  } finally {
    // 密碼不留在畫面上
    $('#apple-password').value = '';
    $('#tfa').hidden = true;
    $('#login-submit').disabled = false;
    $('#saved-use').disabled = false;
    render();
  }
}

function login(event) {
  event.preventDefault();
  const email = $('#apple-id').value.trim();
  const password = $('#apple-password').value;
  const remember = $('#remember').checked;
  runLogin(() => invoke('apple_login', { email, password, remember }));
}

async function prepareAccount() {
  if (state.account) return;
  const saved = await invoke('saved_apple_id').catch(() => null);
  $('#saved-login').hidden = !saved;
  $('#login-form').hidden = Boolean(saved);
  if (saved) $('#saved-email').textContent = saved;
}

// ───── 選擇 app ─────

async function loadSource() {
  const status = $('#source-status');
  const input = $('#source-url');
  state.choice = null;
  $('#source-apps').replaceChildren();
  setStatus(status, t('source.loading'));
  render();
  try {
    const r = await invoke('source_apps', { url: input.value });
    input.value = r.url;
    state.sourceUrl = r.url;
    localStorage.setItem('openship.source', r.url);
    setStatus(status, '');
    renderSourceApps(r.apps);
    if (r.apps.length === 1) chooseApp(r.apps[0]);
  } catch (e) {
    setStatus(status, `✗ ${errorText(e)}`, 'bad');
  }
}

function renderSourceApps(apps) {
  $('#source-apps').replaceChildren(
    ...apps.map((a) => {
      const li = el('li', 'app');
      li.dataset.bundle = a.bundle_id;
      const info = el('div', 'info');
      const title = el('div', 'title');
      title.append(el('strong', '', a.name), el('span', 'version', a.version));
      info.append(title, el('span', 'meta', [a.bundle_id, sizeText(a.size)].filter(Boolean).join(' · ')));
      li.append(appIcon(a.name, a.icon_url), info);
      li.addEventListener('click', () => chooseApp(a));
      return li;
    }),
  );
}

function chooseApp(a) {
  state.choice = a;
  state.installed = false;
  document.querySelectorAll('#source-apps li').forEach((li) => {
    li.classList.toggle('selected', li.dataset.bundle === a.bundle_id);
  });
  render();
}

// ───── 安裝 ─────

function renderInstallSteps() {
  const states = installStepStates(state.installStep);
  $('#install-name').textContent = state.choice?.name ?? 'app';
  $('#install-start').textContent = state.installed ? t('install.again') : state.installFailed ? t('install.retry') : t('install.start');
  $('#install-steps').replaceChildren(
    ...INSTALL_STEPS.map((s, i) => {
      const pct = s.id === 'install' && states[i] === 'current' && state.installPercent != null ? (getLang() === 'en' ? ` (${state.installPercent}%)` : `（${state.installPercent}%）`) : '';
      return el('li', states[i], s.title + pct);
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

async function installApp() {
  const status = $('#install-status');
  state.installing = true;
  state.installed = false;
  state.installStep = null;
  $('#install-start').disabled = true;
  setStatus(status, '');
  render();
  try {
    await invoke('install_from_source', {
      udid: state.selected,
      sourceUrl: state.sourceUrl,
      bundleId: state.choice.bundle_id,
    });
    state.installed = true;
    state.installStep = 'done';
    setStatus(status, t('install.done', { name: state.choice.name }), 'ok');
  } catch (e) {
    setStatus(status, `✗ ${errorText(e)}`, 'bad');
    if (e?.kind === 'auth') state.account = null;
  } finally {
    state.installing = false;
    $('#certs').hidden = true;
    $('#install-start').disabled = false;
    state.installFailed = !state.installed;
    renderInstallSteps();
    render();
  }
}

// ───── 手機上的設定 ─────

async function checkDeveloperMode() {
  const d = selectedDevice();
  const status = $('#devmode-status');
  if (d && !developerModeNeeded(d.ios_version)) {
    setStatus(status, t('phone.notNeeded', { version: d.ios_version }), 'ok');
    $('#devmode-actions').hidden = true;
    return;
  }
  try {
    const r = await invoke('developer_mode', { udid: state.selected });
    if (r.enabled === true) {
      setStatus(status, t('phone.devmodeOn'), 'ok');
      $('#devmode-actions').hidden = true;
    } else if (r.enabled === false) {
      setStatus(status, t('phone.devmodeOff'), 'bad');
      $('#devmode-actions').hidden = false;
    } else {
      setStatus(status, '');
    }
  } catch {
    // 手機重新開機中連不上是正常的，下一輪再試
    setStatus(status, t('phone.waiting'));
  }
}

// ───── 精靈自己的更新 ─────

async function checkUpdate() {
  const status = $('#update-status');
  status.textContent = t('update.checking');
  $('#update-check').disabled = true;
  try {
    const info = await invoke('check_update');
    const now = new Date().toLocaleTimeString(getLang(), { hour: '2-digit', minute: '2-digit' });
    status.textContent = updateText(info, now);
    $('#update-install').hidden = !info.latest;
    if (info.latest) $('#update-install').textContent = t('update.installTo', { version: info.latest });
  } catch (e) {
    status.textContent = errorText(e);
  } finally {
    $('#update-check').disabled = false;
  }
}

async function installUpdate() {
  if (state.installing || state.refreshing) {
    alert(t('update.busy'));
    return;
  }
  $('#update-install').disabled = true;
  $('#update-check').disabled = true;
  $('#update-status').textContent = t('update.preparing');
  try {
    // 成功的話精靈會關閉並重新開啟，不會回到這裡
    await invoke('install_update');
  } catch (e) {
    $('#update-status').textContent = errorText(e);
    $('#update-install').disabled = false;
    $('#update-check').disabled = false;
  }
}

// ───── 簽名站（開發者） ─────

const STATION_STEPS = ['download', 'sign', 'upload'];
// 接線安裝多一步：簽好上傳後用 USB 裝進 iPhone
const STATION_USB_STEPS = [...STATION_STEPS, 'install'];

async function showStation() {
  state.view = 'station';
  setStatus($('#station-status'), '');
  render();
  await loadStation();
}

async function loadStation() {
  state.station = await invoke('station_status').catch(() => null);
  renderStation();
  if (state.station?.configured && state.station.info) loadRequests();
  if (state.station?.configured) loadStationDevices();
}

async function loadStationDevices() {
  state.stationDevices = await invoke('devices').catch(() => []);
  renderStationDevices();
}

function renderStationDevices() {
  const list = state.stationDevices ?? [];
  $('#station-devices-empty').hidden = list.length > 0;
  $('#station-devices').replaceChildren(
    ...list.map((d) => {
      const li = el('li', 'app');
      const info = el('div', 'info');
      const title = el('div', 'title');
      title.append(el('strong', '', describeDevice(d)));
      title.append(el('span', `badge ${d.trusted ? 'ok' : 'bad'}`, d.trusted ? t('device.trusted') : t('device.untrusted')));
      info.append(title, el('span', 'udid', d.udid));
      const install = el('button', '', t('station.usbInstall'));
      install.type = 'button';
      install.disabled = state.stationBusy || !d.trusted;
      install.addEventListener('click', () => usbInstall(d));
      const actions = el('div', 'actions');
      actions.append(install);
      li.append(appIcon(d.name || 'iPhone', null), info, actions);
      return li;
    }),
  );
}

function usbInstall(d) {
  const name = d.name || 'iPhone';
  state.stationUsb = true;
  stationTask(t('station.usbInstalling', { name }), () => invoke('station_usb_install', { udid: d.udid }), () =>
    t('station.usbDone', { name }),
  );
}

function renderStation() {
  const v = state.station;
  const configured = Boolean(v?.configured);
  $('#station-card').hidden = !configured;
  $('#station-requests-box').hidden = !configured || !v.info;
  $('#station-usb-box').hidden = !configured || !(v.info || v.team_id);
  $('#station-reset').hidden = !configured;
  if (!configured) $('#station-settings').open = true;
  if (v) {
    if (!$('#station-page').value) $('#station-page').value = v.page_url ?? '';
    if (!$('#station-email').value) $('#station-email').value = v.email ?? '';
  }
  if (!configured) return;

  $('#station-app').textContent = v.info ? `${v.info.app_name} ${v.info.version}` : v.page_url;
  let signed = v.signed_at
    ? t('station.signedInfo', { version: v.signed_version, date: shortDate(v.expires_at) })
    : t('station.never');
  if (v.info && v.signed_version && v.info.version !== v.signed_version) {
    signed += ` · ${t('station.newVersion', { version: v.info.version })}`;
  }
  $('#station-signed').textContent = signed;
  $('#station-error').hidden = !v.last_error;
  $('#station-error').textContent = v.last_error ? t('station.lastError', { error: v.last_error }) : '';
  // 還沒設定 ios.developer_signing：告訴開發者要填的 Team ID（Team ID 只有英數字）
  const team = (v.team_id ?? '').replace(/[^A-Za-z0-9]/g, '');
  $('#station-team').hidden = !(team && !v.info);
  $('#station-team').innerHTML = team && !v.info ? t('station.needTeam', { team }) : '';
  $('#station-meta').textContent = t('station.meta', { page: v.page_url, email: v.email ?? '-' });
  // 還沒讀到 signing.json 也能按：簽名時會重新讀，讀不到會顯示原因
  $('#station-sign').disabled = state.stationBusy || !(v.info || team);
  $('#station-sign').textContent = state.stationBusy ? t('station.signing') : t('station.sign');
  renderStationProgress();
}

function renderStationProgress() {
  const step = state.stationStep;
  const list = $('#station-progress');
  const steps = state.stationUsb ? STATION_USB_STEPS : STATION_STEPS;
  list.hidden = !state.stationBusy || !steps.includes(step);
  const at = steps.indexOf(step);
  list.replaceChildren(
    ...steps.map((id, i) => el('li', i < at ? 'done' : i === at ? 'current' : 'todo', t(`station.step.${id}`))),
  );
}

async function loadRequests() {
  try {
    state.requests = await invoke('station_requests');
  } catch (e) {
    state.requests = [];
    setStatus($('#station-status'), `✗ ${errorText(e)}`, 'bad');
  }
  renderRequests();
}

function renderRequests() {
  $('#station-requests-empty').hidden = state.requests.length > 0;
  $('#station-requests').replaceChildren(
    ...state.requests.map((r) => {
      const who = r.name || t('station.unnamed');
      const li = el('li', 'app');
      const info = el('div', 'info');
      const title = el('div', 'title');
      title.append(el('strong', '', who));
      if (r.product) title.append(el('span', 'version', r.product));
      info.append(title, el('span', 'udid', r.udid));
      const actions = el('div', 'actions');
      const approve = el('button', '', t('station.approve'));
      approve.type = 'button';
      approve.disabled = state.stationBusy;
      approve.addEventListener('click', () => approveRequest(r));
      const reject = el('button', 'ghost', t('station.reject'));
      reject.type = 'button';
      reject.disabled = state.stationBusy;
      reject.addEventListener('click', () => rejectRequest(r));
      actions.append(approve, reject);
      li.append(appIcon(who, null), info, actions);
      return li;
    }),
  );
}

/** 簽名站的操作同時只做一件，期間按鈕都鎖住。 */
async function stationTask(running, task, done) {
  if (state.stationBusy) return;
  state.stationBusy = true;
  state.stationStep = null;
  setStatus($('#station-status'), running);
  renderStation();
  renderRequests();
  renderStationDevices();
  try {
    await task();
    setStatus($('#station-status'), done(), 'ok');
  } catch (e) {
    setStatus($('#station-status'), `✗ ${errorText(e)}`, 'bad');
  } finally {
    state.stationBusy = false;
    state.stationStep = null;
    state.stationUsb = false;
    await loadStation();
  }
}

function approveRequest(r) {
  const name = r.name || r.product || r.udid;
  stationTask(t('station.approving'), () => invoke('station_approve', { number: r.number }), () => t('station.approved', { name }));
}

async function rejectRequest(r) {
  if (!confirm(t('station.rejectConfirm', { name: r.name || r.udid }))) return;
  try {
    await invoke('station_reject', { number: r.number });
  } catch (e) {
    setStatus($('#station-status'), `✗ ${errorText(e)}`, 'bad');
  }
  loadRequests();
}

function saveStation(event) {
  event.preventDefault();
  const args = {
    pageUrl: $('#station-page').value,
    token: $('#station-token').value,
    email: $('#station-email').value,
    password: $('#station-password').value,
  };
  $('#station-save').disabled = true;
  stationTask(t('station.saving'), async () => {
    try {
      await invoke('station_setup', args);
    } finally {
      // token 與密碼不留在畫面上
      $('#station-token').value = '';
      $('#station-password').value = '';
      $('#station-save').disabled = false;
    }
    $('#station-settings').open = false;
  }, () => t('station.saved'));
}

// ───── 換頁 ─────

let polling = null;
function onEnter(id) {
  clearInterval(polling);
  polling = null;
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
  if (id === 'install') renderInstallSteps();
  if (id === 'phone') {
    checkDeveloperMode();
    polling = setInterval(checkDeveloperMode, 3000);
  }
}

function go(delta) {
  state.step = Math.min(Math.max(state.step + delta, 0), STEPS.length - 1);
  onEnter(STEPS[state.step].id);
  render();
}

$('#next').addEventListener('click', () => {
  if (state.step === STEPS.length - 1) {
    clearInterval(polling);
    showHome();
    return;
  }
  go(1);
});
$('#back').addEventListener('click', () => {
  if (state.step === 0) showHome();
  else go(-1);
});
$('#env-retry').addEventListener('click', checkEnvironment);
$('#login-form').addEventListener('submit', login);
$('#saved-use').addEventListener('click', () => runLogin(() => invoke('apple_login_saved')));
$('#saved-other').addEventListener('click', () => {
  $('#saved-login').hidden = true;
  $('#login-form').hidden = false;
});
$('#tfa-submit').addEventListener('click', () => answerTwoFactor({ kind: 'code', code: cleanCode($('#tfa-code').value) }));
$('#tfa-code').addEventListener('keydown', (e) => {
  if (e.key === 'Enter') $('#tfa-submit').click();
});
$('#tfa-cancel').addEventListener('click', () => answerTwoFactor({ kind: 'abort' }));
$('#source-load').addEventListener('click', loadSource);
$('#source-url').addEventListener('keydown', (e) => {
  if (e.key === 'Enter') loadSource();
});
$('#install-start').addEventListener('click', installApp);
$('#certs-revoke').addEventListener('click', () => answerCerts(true));
$('#certs-cancel').addEventListener('click', () => answerCerts(false));
$('#devmode-reveal').addEventListener('click', async () => {
  try {
    await invoke('reveal_developer_mode', { udid: state.selected });
    setStatus($('#devmode-status'), t('phone.revealed'));
  } catch (e) {
    setStatus($('#devmode-status'), `✗ ${errorText(e)}`, 'bad');
  }
});
$('#home-add').addEventListener('click', showWizard);
$('#home-logout').addEventListener('click', async () => {
  if (!confirm(t('home.logoutConfirm'))) return;
  await invoke('apple_logout', { forget: true });
  state.account = null;
  showHome();
});
$('#autostart').addEventListener('change', async (e) => {
  try {
    await invoke('set_autostart', { enabled: e.target.checked });
    renderSideStatus(e.target.checked, await invoke('saved_apple_id').catch(() => null));
  } catch (err) {
    e.target.checked = !e.target.checked;
    setStatus($('#home-status'), `✗ ${errorText(err)}`, 'bad');
  }
});
$('#update-check').addEventListener('click', checkUpdate);
$('#open-station').addEventListener('click', showStation);
$('#station-back').addEventListener('click', () => (state.managed.length ? showHome() : showWizard()));
$('#station-form').addEventListener('submit', saveStation);
$('#station-devices-refresh').addEventListener('click', loadStationDevices);
$('#station-sign').addEventListener('click', () =>
  stationTask(t('station.signing'), () => invoke('station_sign_now'), () => t('station.done')),
);
$('#station-reset').addEventListener('click', async () => {
  if (!confirm(t('station.resetConfirm'))) return;
  await invoke('station_reset').catch(() => {});
  $('#station-page').value = '';
  $('#station-email').value = '';
  await loadStation();
});
$('#update-install').addEventListener('click', installUpdate);

document.querySelectorAll('[data-link]').forEach((btn) => {
  btn.addEventListener('click', () => invoke('open_link', { key: btn.dataset.link }).catch((e) => alert(errorText(e))));
});

listen('openship://two-factor', showTwoFactor);
listen('openship://max-certs', showCerts);
listen('openship://update-progress', (p) => {
  $('#update-status').textContent = updateProgressText(p.downloaded, p.total);
});
listen('openship://install-progress', (p) => {
  state.installStep = p.step;
  state.installPercent = p.percent ?? null;
  renderInstallSteps();
});
listen('openship://station-progress', (step) => {
  state.stationStep = step;
  renderStationProgress();
});
listen('openship://station-changed', () => {
  if (state.view === 'station' && !state.stationBusy) loadStation();
});
listen('openship://apps-changed', () => {
  if (state.view === 'home') loadManaged();
});

// ───── 語言 ─────

/** 把 HTML 裡固定的文字換成目前語言（字串都來自 i18n.js，不含使用者輸入）。 */
function applyStatic() {
  document.documentElement.lang = getLang();
  document.querySelectorAll('[data-i18n]').forEach((node) => {
    node.innerHTML = t(node.dataset.i18n);
  });
  $('#language').value = getLang();
}

$('#language').addEventListener('change', async (e) => {
  setLang(e.target.value);
  // Rust 端的右下角選單、通知與錯誤訊息也一起換
  await invoke('set_language', { lang: getLang() }).catch(() => {});
  applyStatic();
  checkUpdate();
  if (state.view === 'home') {
    await showHome();
  } else if (state.view === 'station') {
    renderStation();
    renderRequests();
    renderStationDevices();
  } else {
    // 重新進入目前這一步，讓狀態文字換成新的語言
    if (!state.installing) onEnter(STEPS[state.step].id);
    renderInstallSteps();
    render();
  }
});

(async () => {
  setLang(await invoke('get_language').catch(() => navigator.language));
  applyStatic();
  const source = await invoke('initial_source');
  if (source) $('#source-url').value = source;
  await loadManaged();
  // 有在管理的 app、也不是從下載頁帶來源開啟的，就直接顯示「我的 app」
  if (state.managed.length && !source) await showHome();
  else if (!source && (await invoke('station_status').catch(() => null))?.configured) await showStation();
  else showWizard();
  checkUpdate();
  // 到期天數會隨時間變，每分鐘更新一次畫面
  setInterval(() => state.view === 'home' && renderManaged(), 60_000);
})();
