import { STEPS, canContinue, describeDevice, pickDevice, developerModeNeeded } from './wizard.js';

const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);
const $ = (sel) => document.querySelector(sel);

const state = {
  step: 0,
  serviceOk: null,
  devices: [],
  selected: null,
  pairingPath: null,
};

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
  $('#back').disabled = state.step === 0;
  const last = state.step === STEPS.length - 1;
  $('#next').textContent = last ? '完成' : '下一步';
  $('#next').disabled = !canContinue(id, state);
}

async function checkEnvironment() {
  setStatus($('#env-status'), '檢查中…');
  const env = await invoke('environment');
  state.serviceOk = env.service_ok;
  setStatus($('#env-status'), env.service_ok ? '✓ ' + env.message : '✗ ' + env.message, env.service_ok ? 'ok' : 'bad');
  render();
}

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
        state.selected = d.udid;
        state.pairingPath = null;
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

let polling = null;
async function pollDevices() {
  try {
    state.devices = await invoke('devices');
  } catch (e) {
    state.devices = [];
    $('#device-hint').textContent = String(e);
  }
  state.selected = pickDevice(state.devices, state.selected);
  renderDevices();
  render();
}

function onEnter(id) {
  clearInterval(polling);
  if (id === 'device') {
    pollDevices();
    polling = setInterval(pollDevices, 2000);
  }
  if (id === 'developer') {
    const d = state.devices.find((x) => x.udid === state.selected);
    if (d && !developerModeNeeded(d.ios_version)) {
      $('#devmode-step').textContent = `你的 iPhone 是 iOS ${d.ios_version}，不需要開啟開發者模式，這一項可以跳過。`;
    }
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

document.querySelectorAll('[data-link]').forEach((btn) => {
  btn.addEventListener('click', () => invoke('open_link', { key: btn.dataset.link }).catch(alert));
});

$('#pair-create').addEventListener('click', async () => {
  const status = $('#pair-status');
  setStatus(status, '產生中…');
  try {
    const r = await invoke('create_pairing_file', { udid: state.selected });
    state.pairingPath = r.path;
    setStatus(status, `✓ 已存到 ${r.path}`, 'ok');
    $('#pair-reveal').hidden = false;
  } catch (e) {
    setStatus(status, `✗ ${e}`, 'bad');
  }
  render();
});
$('#pair-reveal').addEventListener('click', () =>
  invoke('reveal_pairing_file', { path: state.pairingPath }).catch(alert),
);

async function makeQr() {
  const status = $('#source-status');
  try {
    const r = await invoke('source_qr', { url: $('#source-url').value });
    // svg 由 Rust 端的 qrcode crate 產生，內容只有圖形，不含使用者輸入的文字
    $('#source-qr-svg').innerHTML = r.svg;
    $('#source-qr').hidden = false;
    setStatus(status, '');
  } catch (e) {
    $('#source-qr').hidden = true;
    setStatus(status, `✗ ${e}`, 'bad');
  }
}
$('#source-make').addEventListener('click', makeQr);

(async () => {
  render();
  const source = await invoke('initial_source');
  if (source) {
    $('#source-url').value = source;
    makeQr();
  }
  checkEnvironment();
})();
