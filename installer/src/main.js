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
} from './wizard.js';

const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);
const listen = (event, cb) => window.__TAURI__.event.listen(event, (e) => cb(e.payload));
const $ = (sel) => document.querySelector(sel);

const state = {
  step: 0,
  serviceOk: null,
  devices: [],
  selected: null,
  account: null,
  installing: false,
  installed: false,
  installStep: null,
  installPercent: null,
};

/** Rust 端的錯誤是 { kind, message }，其他地方可能直接丟字串。 */
const errorText = (e) => (e && typeof e === 'object' && 'message' in e ? e.message : String(e));

function setStatus(el, text, kind = '') {
  el.textContent = text;
  el.className = `status ${kind}`;
}

function render() {
  const id = STEPS[state.step].id;
  $('#steps').replaceChildren(
    ...STEPS.map((s, i) => {
      const li = document.createElement('li');
      li.textContent = s.title;
      if (i === state.step) li.className = 'current';
      else if (i < state.step) li.className = 'done';
      return li;
    }),
  );
  document.querySelectorAll('main section').forEach((sec) => {
    sec.hidden = sec.dataset.step !== id;
  });
  // 安裝進行中不能離開這一步
  $('#back').disabled = state.step === 0 || state.installing;
  const last = state.step === STEPS.length - 1;
  $('#next').textContent = last ? '完成' : '下一步';
  $('#next').disabled = !canContinue(id, state);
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
  const list = $('#device-list');
  list.replaceChildren(
    ...state.devices.map((d) => {
      const li = document.createElement('li');
      li.className = d.udid === state.selected ? 'selected' : '';
      const label = document.createElement('span');
      label.textContent = describeDevice(d);
      const badge = document.createElement('span');
      badge.className = `badge ${d.trusted ? 'ok' : 'bad'}`;
      badge.textContent = d.trusted ? '已信任' : '請在手機上按「信任」';
      li.append(label, badge);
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
  $('#device-hint').textContent = state.devices.length
    ? ''
    : '還沒偵測到 iPhone。請確認 USB 線有接好、手機已解鎖。';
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
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'secondary';
      b.textContent = opt.label;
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

async function login(event) {
  event.preventDefault();
  const email = $('#apple-id').value.trim();
  const password = $('#apple-password').value;
  const status = $('#login-status');
  $('#login-submit').disabled = true;
  setStatus(status, '登入中，第一次可能需要 10–30 秒…');
  try {
    state.account = await invoke('apple_login', { email, password });
    setStatus(status, `✓ 已登入 ${state.account}`, 'ok');
  } catch (e) {
    state.account = null;
    setStatus(status, `✗ ${errorText(e)}`, 'bad');
  } finally {
    // 密碼不留在畫面上
    $('#apple-password').value = '';
    $('#tfa').hidden = true;
    $('#login-submit').disabled = false;
    render();
  }
}

// ───── 安裝 SideStore ─────

function renderInstallSteps() {
  const states = installStepStates(state.installStep);
  $('#install-steps').replaceChildren(
    ...INSTALL_STEPS.map((s, i) => {
      const li = document.createElement('li');
      li.className = states[i];
      const pct = s.id === 'install' && states[i] === 'current' && state.installPercent != null ? `（${state.installPercent}%）` : '';
      li.textContent = s.title + pct;
      return li;
    }),
  );
}

function showCerts(certs) {
  $('#certs').hidden = false;
  $('#certs-list').replaceChildren(
    ...certs.map((c) => {
      const li = document.createElement('li');
      const label = document.createElement('label');
      const box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = true;
      box.value = c.serial_number;
      const text = document.createElement('span');
      text.textContent = [c.machine_name || '不明電腦', c.name].filter(Boolean).join(' · ');
      label.append(box, text);
      li.append(label);
      return li;
    }),
  );
}

async function answerCerts(revoke) {
  const serials = revoke
    ? [...document.querySelectorAll('#certs-list input:checked')].map((b) => b.value)
    : null;
  $('#certs').hidden = true;
  await invoke('answer_max_certs', { serials }).catch(() => {});
}

async function installSideStore() {
  const status = $('#install-status');
  state.installing = true;
  state.installed = false;
  state.installStep = null;
  $('#install-start').disabled = true;
  setStatus(status, '');
  render();
  try {
    await invoke('install_sidestore', { udid: state.selected });
    state.installed = true;
    state.installStep = 'done';
    setStatus(status, '✓ SideStore 已經裝進 iPhone 了，接著到手機上做最後的設定。', 'ok');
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

// ───── 加入來源 ─────

async function makeQr() {
  const status = $('#source-status');
  try {
    const r = await invoke('source_qr', { url: $('#source-url').value });
    // svg 由 Rust 端的 qrcode crate 產生，內容只有圖形，不含使用者輸入的文字
    $('#source-qr-svg').innerHTML = r.svg;
    $('#source-url').value = r.url;
    $('#source-qr').hidden = false;
    setStatus(status, '');
  } catch (e) {
    $('#source-qr').hidden = true;
    setStatus(status, `✗ ${errorText(e)}`, 'bad');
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
  if (state.installing) {
    alert('正在安裝 SideStore，請等安裝完成再更新。');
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
  if (id === 'device') {
    pollDevices();
    polling = setInterval(pollDevices, 2000);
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
    $('#done').hidden = false;
    return;
  }
  go(1);
});
$('#back').addEventListener('click', () => go(-1));
$('#env-retry').addEventListener('click', checkEnvironment);
$('#login-form').addEventListener('submit', login);
$('#tfa-submit').addEventListener('click', () => answerTwoFactor({ kind: 'code', code: cleanCode($('#tfa-code').value) }));
$('#tfa-code').addEventListener('keydown', (e) => {
  if (e.key === 'Enter') $('#tfa-submit').click();
});
$('#tfa-cancel').addEventListener('click', () => answerTwoFactor({ kind: 'abort' }));
$('#install-start').addEventListener('click', installSideStore);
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
$('#source-make').addEventListener('click', makeQr);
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

(async () => {
  render();
  const source = await invoke('initial_source');
  if (source) {
    $('#source-url').value = source;
    makeQr();
  }
  checkEnvironment();
  checkUpdate();
})();
