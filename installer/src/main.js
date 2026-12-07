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
} from './wizard.js';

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
  installStep: null,
  installPercent: null,
  managed: [],
  refreshing: null,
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
  const id = STEPS[state.step].id;
  $('#steps').hidden = home;
  $('#home-side').hidden = !home;
  $('#steps').replaceChildren(
    ...STEPS.map((s, i) => el('li', i === state.step ? 'current' : i < state.step ? 'done' : '', s.title)),
  );
  document.querySelectorAll('main section').forEach((sec) => {
    sec.hidden = home ? sec.dataset.view !== 'home' : sec.dataset.step !== id;
  });
  $('#wizard-nav').hidden = home;
  // 安裝進行中不能離開這一步
  $('#back').disabled = state.installing || (state.step === 0 && state.managed.length === 0);
  $('#back').textContent = state.step === 0 ? '回到我的 app' : '上一步';
  $('#back').hidden = state.step === 0 && state.managed.length === 0;
  const last = state.step === STEPS.length - 1;
  $('#next').textContent = last ? '完成' : '下一步';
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
      meta.append(el('span', `dot ${a.connected ? 'on' : ''}`), document.createTextNode(`${a.device_name} · ${a.connected ? '已連線' : '目前沒連上'}`));
      const life = el('div', 'life');
      const bar = el('span');
      bar.style.width = `${lifePercent(a.expires_at, now)}%`;
      life.append(bar);
      info.append(title, meta, el('span', 'expiry', expiryText(a.expires_at, now)), life);
      if (a.last_error) info.append(el('span', 'warn', `上次續簽失敗：${a.last_error}`));
      const busy = state.refreshing === `${a.udid}/${a.bundle_id}`;
      const actions = el('div', 'actions');
      const refresh = el('button', '', busy ? '續簽中…' : '立即續簽');
      refresh.type = 'button';
      refresh.disabled = Boolean(state.refreshing);
      refresh.addEventListener('click', () => refreshApp(a));
      const forget = el('button', 'ghost', '不再續簽');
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
  $('#side-title').textContent = on ? '自動續簽運作中' : '自動續簽已暫停';
  $('#side-text').textContent = on
    ? '電腦開著、iPhone 連同一個 Wi‑Fi 就會自動續簽。'
    : saved
      ? '開機自動執行已關閉，記得在到期前打開精靈按「立即續簽」。'
      : '沒有記住 Apple ID，到期前要自己登入續簽。';
}

async function refreshApp(a) {
  state.refreshing = `${a.udid}/${a.bundle_id}`;
  setStatus($('#home-status'), `正在續簽 ${a.name}，請保持 iPhone 解鎖…`);
  renderManaged();
  try {
    await invoke('refresh_app', { udid: a.udid, bundleId: a.bundle_id });
    setStatus($('#home-status'), `✓ ${a.name} 已續簽`, 'ok');
  } catch (e) {
    setStatus($('#home-status'), `✗ ${errorText(e)}`, 'bad');
  } finally {
    state.refreshing = null;
    await loadManaged();
  }
}

async function forgetApp(a) {
  if (!confirm(`不再自動續簽 ${a.name}？手機上的 app 不會被刪掉，但 ${expiryText(a.expires_at, nowSec())}，過期後就打不開。`)) return;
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
    ? `續簽用的 Apple ID：${saved}`
    : '沒有記住 Apple ID。按「安裝其他 app」重新登入並勾選「記住帳號」，才能自動續簽。';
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
  setStatus($('#env-status'), '檢查中…');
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
      const badge = el('span', `badge ${d.trusted ? 'ok' : 'bad'}`, d.trusted ? '已信任' : '請在手機上按「信任」');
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
  $('#device-hint').textContent = state.devices.length ? '' : '還沒偵測到 iPhone。請確認 USB 線有接好、手機已解鎖。';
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
  err.textContent = params?.lastError ? `驗證碼不正確或已過期：${params.lastError}` : '';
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
  setStatus(status, '登入中，第一次可能需要 10–30 秒…');
  try {
    state.account = await call();
    setStatus(status, `✓ 已登入 ${state.account}`, 'ok');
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
  setStatus(status, '讀取中…');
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
  $('#install-steps').replaceChildren(
    ...INSTALL_STEPS.map((s, i) => {
      const pct = s.id === 'install' && states[i] === 'current' && state.installPercent != null ? `（${state.installPercent}%）` : '';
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
      label.append(box, el('span', '', [c.machine_name || '不明電腦', c.name].filter(Boolean).join(' · ')));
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
    setStatus(status, `✓ ${state.choice.name} 已經裝進 iPhone 了，接著到手機上做最後的設定。`, 'ok');
  } catch (e) {
    setStatus(status, `✗ ${errorText(e)}`, 'bad');
    if (e?.kind === 'auth') state.account = null;
  } finally {
    state.installing = false;
    $('#certs').hidden = true;
    $('#install-start').disabled = false;
    $('#install-start').textContent = state.installed ? '重新安裝' : '再試一次';
    renderInstallSteps();
    render();
  }
}

// ───── 手機上的設定 ─────

async function checkDeveloperMode() {
  const d = selectedDevice();
  const status = $('#devmode-status');
  if (d && !developerModeNeeded(d.ios_version)) {
    setStatus(status, `你的 iPhone 是 iOS ${d.ios_version}，不需要開發者模式，這一項可以跳過。`, 'ok');
    $('#devmode-actions').hidden = true;
    return;
  }
  try {
    const r = await invoke('developer_mode', { udid: state.selected });
    if (r.enabled === true) {
      setStatus(status, '✓ 開發者模式已開啟', 'ok');
      $('#devmode-actions').hidden = true;
    } else if (r.enabled === false) {
      setStatus(status, '尚未開啟，開好並重新開機後這裡會自動更新。', 'bad');
      $('#devmode-actions').hidden = false;
    } else {
      setStatus(status, '');
    }
  } catch {
    // 手機重新開機中連不上是正常的，下一輪再試
    setStatus(status, '正在等 iPhone 重新連線…');
  }
}

// ───── 精靈自己的更新 ─────

async function checkUpdate() {
  const status = $('#update-status');
  status.textContent = '正在檢查更新…';
  $('#update-check').disabled = true;
  try {
    const info = await invoke('check_update');
    const now = new Date().toLocaleTimeString('zh-TW', { hour: '2-digit', minute: '2-digit' });
    status.textContent = updateText(info, now);
    $('#update-install').hidden = !info.latest;
    if (info.latest) $('#update-install').textContent = `更新到 ${info.latest}`;
  } catch (e) {
    status.textContent = errorText(e);
  } finally {
    $('#update-check').disabled = false;
  }
}

async function installUpdate() {
  if (state.installing || state.refreshing) {
    alert('正在安裝 app，請等完成後再更新精靈。');
    return;
  }
  $('#update-install').disabled = true;
  $('#update-check').disabled = true;
  $('#update-status').textContent = '準備下載更新…';
  try {
    // 成功的話精靈會關閉並重新開啟，不會回到這裡
    await invoke('install_update');
  } catch (e) {
    $('#update-status').textContent = errorText(e);
    $('#update-install').disabled = false;
    $('#update-check').disabled = false;
  }
}

// ───── 換頁 ─────

let polling = null;
function onEnter(id) {
  clearInterval(polling);
  polling = null;
  if (id === 'env') checkEnvironment();
  if (id === 'device') {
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
    setStatus($('#devmode-status'), '已讓選項出現，請到「設定」→「隱私權與安全性」最下面找「開發者模式」。');
  } catch (e) {
    setStatus($('#devmode-status'), `✗ ${errorText(e)}`, 'bad');
  }
});
$('#home-add').addEventListener('click', showWizard);
$('#home-logout').addEventListener('click', async () => {
  if (!confirm('登出後精靈會刪掉記住的 Apple ID，app 到期前不會再自動續簽。確定要登出嗎？')) return;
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
listen('openship://apps-changed', () => {
  if (state.view === 'home') loadManaged();
});

(async () => {
  const source = await invoke('initial_source');
  if (source) $('#source-url').value = source;
  await loadManaged();
  // 有在管理的 app、也不是從下載頁帶來源開啟的，就直接顯示「我的 app」
  if (state.managed.length && !source) await showHome();
  else showWizard();
  checkUpdate();
  // 到期天數會隨時間變，每分鐘更新一次畫面
  setInterval(() => state.view === 'home' && renderManaged(), 60_000);
})();
