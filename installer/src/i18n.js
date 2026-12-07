// 安裝精靈的中英文字串。畫面上的字都從這裡拿，不碰 Tauri，方便用 node --test 測試。
// 值裡的 {name} 會換成 t() 傳進來的參數；有 HTML 標籤的只用在固定的畫面文字。

export const LANGS = ['zh-TW', 'en'];

const MESSAGES = {
  'zh-TW': {
    // 側邊欄
    'brand.tagline': '把 app 裝進 iPhone<br />到期前自動續簽',
    'side.on.title': '自動續簽運作中',
    'side.on.text': '電腦開著、iPhone 連同一個 Wi‑Fi 就會自動續簽。',
    'side.off.title': '自動續簽已暫停',
    'side.off.autostart': '開機自動執行已關閉，記得在到期前打開精靈按「立即續簽」。',
    'side.off.account': '沒有記住 Apple ID，到期前要自己登入續簽。',
    'side.privacy': 'Apple ID 只會送到 Apple 的登入伺服器。勾選「記住」時密碼存在 Windows 的認證管理員，只用來自動續簽。',
    'side.language': '語言',
    'update.checking': '正在檢查更新…',
    'update.install': '立即更新',
    'update.installTo': '更新到 {version}',
    'update.check': '立即檢查',
    'update.latest': '已是最新版本 {current}',
    'update.checkedAt': '（{time} 檢查）',
    'update.available': '有新版本 {latest}，目前是 {current}',
    'update.percent': '下載中 {percent}%',
    'update.mb': '下載中 {mb} MB',
    'update.preparing': '準備下載更新…',
    'update.busy': '正在安裝 app，請等完成後再更新精靈。',

    // 我的 app
    'home.title': '我的 app',
    'home.intro': '關掉視窗後精靈會留在右下角。iPhone 跟電腦連同一個 Wi‑Fi（或接著 USB）時，app 到期前會自動重新簽名。',
    'home.add': '＋ 安裝其他 app',
    'home.autostart': '開機時自動在背景執行<br /><span class="hint">關掉的話，app 就不會自動續簽</span>',
    'home.logout': '登出',
    'home.account': '續簽用的 Apple ID：{email}',
    'home.noAccount': '沒有記住 Apple ID。按「安裝其他 app」重新登入並勾選「記住帳號」，才能自動續簽。',
    'home.logoutConfirm': '登出後精靈會刪掉記住的 Apple ID，app 到期前不會再自動續簽。確定要登出嗎？',
    'app.connected': '已連線',
    'app.disconnected': '目前沒連上',
    'app.lastError': '上次續簽失敗：{error}',
    'app.refresh': '立即續簽',
    'app.refreshing': '續簽中…',
    'app.forget': '不再續簽',
    'app.refreshStatus': '正在續簽 {name}，請保持 iPhone 解鎖…',
    'app.refreshed': '✓ {name} 已續簽',
    'app.forgetConfirm': '不再自動續簽 {name}？手機上的 app 不會被刪掉，但{expiry}，過期後就打不開。',
    'expiry.expired': '已在 {date} 過期，接上 iPhone 按「立即續簽」就能恢復',
    'expiry.lastDay': '剩不到 1 天（{date} 到期）',
    'expiry.days': '還有 {days} 天到期（{date}）',

    // 步驟
    'step.env': '檢查電腦環境',
    'step.device': '連接 iPhone',
    'step.account': '登入 Apple ID',
    'step.app': '選擇 app',
    'step.install': '安裝',
    'step.phone': '手機上的設定',
    'nav.back': '上一步',
    'nav.home': '回到我的 app',
    'nav.next': '下一步',
    'nav.finish': '完成',

    // 檢查環境
    'env.intro': 'Windows 需要 Apple 的裝置驅動程式，才能跟 iPhone 溝通。安裝 Microsoft Store 的「Apple 裝置」app 或 iTunes 其中一個即可。',
    'env.checking': '檢查中…',
    'env.appleDevices': '安裝「Apple 裝置」',
    'env.itunes': '改裝 iTunes',
    'env.retry': '重新檢查',

    // 連接 iPhone
    'device.howto1': '用 USB 線把 iPhone 接到電腦，並解鎖手機。',
    'device.howto2': '手機跳出「要信任這部電腦嗎？」時按<strong>信任</strong>，再輸入手機密碼。',
    'device.howto3': '下面出現「已信任」就可以繼續。',
    'device.wifiHint': '第一次一定要接線。裝好之後，手機跟電腦連同一個 Wi‑Fi 就能自動續簽，不必再接線。',
    'device.searching': '正在尋找裝置…',
    'device.none': '還沒偵測到 iPhone。請確認 USB 線有接好、手機已解鎖。',
    'device.trusted': '已信任',
    'device.untrusted': '請在手機上按「信任」',

    // 登入
    'account.intro': 'Apple 規定 iPhone 上的 app 一定要簽名。免費簽名要用你自己的 Apple ID 向 Apple 申請，所以需要登入。',
    'account.saved': '已記住',
    'account.useSaved': '用這個帳號繼續',
    'account.other': '換別的帳號',
    'account.password': '密碼',
    'account.remember': '記住帳號，讓精靈在 app 到期前自動續簽（密碼存在 Windows 的認證管理員）',
    'account.submit': '登入',
    'account.signingIn': '登入中，第一次可能需要 10–30 秒…',
    'account.signedIn': '✓ 已登入 {email}',
    'account.faq': '用主要的 Apple ID 安全嗎？',
    'account.faq1': '密碼只會送到 Apple。簽名只用到帳號的免費開發者身分，不影響 iCloud、照片或購買紀錄。',
    'account.faq2': '如果想更保險，可以另外申請一個 Apple ID 專門拿來簽名，這個帳號不需要登入在手機上。',

    // 雙重驗證與憑證
    'tfa.prompt': '<strong>輸入雙重驗證碼</strong>：Apple 已傳送 6 位數驗證碼到你的其他 Apple 裝置。',
    'tfa.submit': '送出',
    'tfa.cancel': '取消登入',
    'tfa.wrong': '驗證碼不正確或已過期：{error}',
    'tfa.sms': '改傳簡訊到 ••{digits}',
    'certs.prompt': '<strong>簽名憑證已達上限</strong>：免費 Apple ID 最多只能有 2 張簽名憑證，需要撤銷舊的才能建立新的。用舊憑證簽的 app 會失效，之後重新安裝即可。',
    'certs.revoke': '撤銷勾選的憑證並繼續',
    'certs.cancel': '取消',
    'certs.unknown': '不明電腦',

    // 選擇 app
    'source.intro': '打開開發者給你的 app 下載頁，複製網址列的網址貼到這裡。',
    'source.load': '讀取',
    'source.loading': '讀取中…',

    // 安裝
    'install.title': '安裝',
    'install.intro': '按下安裝後，精靈會自動完成下面幾件事，過程中請保持 iPhone 連接並解鎖。',
    'install.start': '安裝',
    'install.again': '重新安裝',
    'install.retry': '再試一次',
    'install.done': '✓ {name} 已經裝進 iPhone 了，接著到手機上做最後的設定。',
    'install.download': '下載最新版',
    'install.connect': '連線到 iPhone，開啟 Wi‑Fi 自動續簽',
    'install.sign': '用你的 Apple ID 簽名並安裝',

    // 手機上的設定
    'phone.intro': '這幾項 Apple 規定只能在手機上自己按，只要做一次。',
    'phone.devmode': '<strong>開啟開發者模式</strong>：打開「設定」→「隱私權與安全性」→「開發者模式」，開啟後依指示重新開機。',
    'phone.reveal': '設定裡找不到這個選項',
    'phone.trust': '<strong>信任開發者</strong>：打開「設定」→「一般」→「VPN 與裝置管理」，點你的 Apple ID，按「信任」。',
    'phone.open': '<strong>打開 app</strong>：回到主畫面點 app 圖示，就可以開始用了。',
    'phone.done': '完成後按「完成」。之後精靈會在右下角幫你自動續簽。',
    'phone.notNeeded': '你的 iPhone 是 iOS {version}，不需要開發者模式，這一項可以跳過。',
    'phone.devmodeOn': '✓ 開發者模式已開啟',
    'phone.devmodeOff': '尚未開啟，開好並重新開機後這裡會自動更新。',
    'phone.waiting': '正在等 iPhone 重新連線…',
    'phone.revealed': '已讓選項出現，請到「設定」→「隱私權與安全性」最下面找「開發者模式」。',
  },

  en: {
    'brand.tagline': 'Put apps on your iPhone<br />and keep them signed',
    'side.on.title': 'Auto re-signing is on',
    'side.on.text': 'While this PC is on and your iPhone is on the same Wi‑Fi, apps are re-signed automatically.',
    'side.off.title': 'Auto re-signing is paused',
    'side.off.autostart': 'Run at startup is off. Open OpenShip and click "Re-sign now" before your apps expire.',
    'side.off.account': 'No Apple ID is remembered, so you need to sign in and re-sign before apps expire.',
    'side.privacy': 'Your Apple ID is only sent to Apple\'s sign-in servers. If you choose "Remember", the password is kept in Windows Credential Manager and used only for re-signing.',
    'side.language': 'Language',
    'update.checking': 'Checking for updates…',
    'update.install': 'Update now',
    'update.installTo': 'Update to {version}',
    'update.check': 'Check now',
    'update.latest': 'Up to date ({current})',
    'update.checkedAt': ', checked at {time}',
    'update.available': 'Version {latest} is available (you have {current})',
    'update.percent': 'Downloading {percent}%',
    'update.mb': 'Downloading {mb} MB',
    'update.preparing': 'Preparing the update…',
    'update.busy': 'An app is being installed. Update OpenShip after it finishes.',

    'home.title': 'My apps',
    'home.intro': 'When you close this window, OpenShip keeps running in the system tray. While your iPhone is on the same Wi‑Fi as this PC (or plugged in), apps are re-signed before they expire.',
    'home.add': '+ Install another app',
    'home.autostart': 'Run in the background at startup<br /><span class="hint">If this is off, apps won\'t be re-signed automatically</span>',
    'home.logout': 'Sign out',
    'home.account': 'Apple ID used for re-signing: {email}',
    'home.noAccount': 'No Apple ID is remembered. Click "Install another app", sign in again and tick "Remember" to turn on auto re-signing.',
    'home.logoutConfirm': 'Signing out removes the remembered Apple ID, so apps won\'t be re-signed automatically anymore. Sign out?',
    'app.connected': 'Connected',
    'app.disconnected': 'Not connected',
    'app.lastError': 'Last re-sign failed: {error}',
    'app.refresh': 'Re-sign now',
    'app.refreshing': 'Re-signing…',
    'app.forget': 'Stop re-signing',
    'app.refreshStatus': 'Re-signing {name}. Keep your iPhone unlocked…',
    'app.refreshed': '✓ {name} re-signed',
    'app.forgetConfirm': 'Stop re-signing {name}? The app stays on your phone but won\'t open once it expires. {expiry}.',
    'expiry.expired': 'Expired on {date}. Connect your iPhone and click "Re-sign now" to restore it',
    'expiry.lastDay': 'Less than 1 day left (expires {date})',
    'expiry.days': 'Expires in {days} days ({date})',

    'step.env': 'Check this PC',
    'step.device': 'Connect iPhone',
    'step.account': 'Sign in to Apple ID',
    'step.app': 'Choose an app',
    'step.install': 'Install',
    'step.phone': 'Set up the iPhone',
    'nav.back': 'Back',
    'nav.home': 'Back to My apps',
    'nav.next': 'Next',
    'nav.finish': 'Done',

    'env.intro': 'Windows needs Apple\'s device drivers to talk to an iPhone. Install either the Apple Devices app from the Microsoft Store or iTunes.',
    'env.checking': 'Checking…',
    'env.appleDevices': 'Install Apple Devices',
    'env.itunes': 'Install iTunes instead',
    'env.retry': 'Check again',

    'device.howto1': 'Connect your iPhone to this PC with a USB cable and unlock it.',
    'device.howto2': 'When the phone asks "Trust This Computer?", tap <strong>Trust</strong> and enter your passcode.',
    'device.howto3': 'Continue once it shows "Trusted" below.',
    'device.wifiHint': 'The first install needs a cable. After that, the app is re-signed over Wi‑Fi whenever your phone and this PC share a network.',
    'device.searching': 'Looking for devices…',
    'device.none': 'No iPhone found yet. Check that the USB cable is connected and the phone is unlocked.',
    'device.trusted': 'Trusted',
    'device.untrusted': 'Tap "Trust" on your iPhone',

    'account.intro': 'Apple requires every app on an iPhone to be signed. Free signing is requested from Apple with your own Apple ID, so you need to sign in.',
    'account.saved': 'Remembered:',
    'account.useSaved': 'Continue with this account',
    'account.other': 'Use another account',
    'account.password': 'Password',
    'account.remember': 'Remember this account so OpenShip can re-sign apps before they expire (the password is kept in Windows Credential Manager)',
    'account.submit': 'Sign in',
    'account.signingIn': 'Signing in. The first time can take 10–30 seconds…',
    'account.signedIn': '✓ Signed in as {email}',
    'account.faq': 'Is it safe to use my main Apple ID?',
    'account.faq1': 'Your password is only sent to Apple. Signing only uses the account\'s free developer identity and doesn\'t touch iCloud, Photos or purchases.',
    'account.faq2': 'To be extra careful, create a separate Apple ID just for signing. It doesn\'t need to be signed in on the phone.',

    'tfa.prompt': '<strong>Enter the verification code</strong>: Apple sent a 6-digit code to your other Apple devices.',
    'tfa.submit': 'Submit',
    'tfa.cancel': 'Cancel sign-in',
    'tfa.wrong': 'The code is wrong or expired: {error}',
    'tfa.sms': 'Text a code to ••{digits}',
    'certs.prompt': '<strong>Certificate limit reached</strong>: a free Apple ID can have at most 2 signing certificates, so an old one must be revoked first. Apps signed with it will stop working until you reinstall them.',
    'certs.revoke': 'Revoke selected and continue',
    'certs.cancel': 'Cancel',
    'certs.unknown': 'Unknown computer',

    'source.intro': 'Open the download page the developer gave you, copy the address from the address bar and paste it here.',
    'source.load': 'Load',
    'source.loading': 'Loading…',

    'install.title': 'Install',
    'install.intro': 'When you click Install, OpenShip does the steps below. Keep your iPhone connected and unlocked.',
    'install.start': 'Install',
    'install.again': 'Install again',
    'install.retry': 'Try again',
    'install.done': '✓ {name} is on your iPhone. Finish the last steps on the phone.',
    'install.download': 'Download the latest version',
    'install.connect': 'Connect to the iPhone and turn on Wi‑Fi re-signing',
    'install.sign': 'Sign with your Apple ID and install',

    'phone.intro': 'Apple only lets you do these on the phone itself. You only need to do them once.',
    'phone.devmode': '<strong>Turn on Developer Mode</strong>: open Settings → Privacy & Security → Developer Mode, turn it on and restart when asked.',
    'phone.reveal': 'I can\'t find this setting',
    'phone.trust': '<strong>Trust the developer</strong>: open Settings → General → VPN & Device Management, tap your Apple ID and tap Trust.',
    'phone.open': '<strong>Open the app</strong>: tap its icon on the Home Screen and you\'re ready to go.',
    'phone.done': 'Click "Done" when you\'re finished. OpenShip will keep re-signing from the system tray.',
    'phone.notNeeded': 'Your iPhone runs iOS {version}, which doesn\'t need Developer Mode. You can skip this one.',
    'phone.devmodeOn': '✓ Developer Mode is on',
    'phone.devmodeOff': 'Not on yet. This updates by itself after you turn it on and restart.',
    'phone.waiting': 'Waiting for the iPhone to reconnect…',
    'phone.revealed': 'The option is now visible. Look for Developer Mode at the bottom of Settings → Privacy & Security.',
  },
};

let current = 'zh-TW';

/** 系統語言是中文就用繁體中文，其他一律英文。 */
export function pickLang(tag) {
  return String(tag ?? '').toLowerCase().startsWith('zh') ? 'zh-TW' : 'en';
}

export function setLang(lang) {
  current = LANGS.includes(lang) ? lang : pickLang(lang);
}

export function getLang() {
  return current;
}

/** 取出目前語言的字串並代入參數；英文缺字時退回中文，再沒有就顯示 key。 */
export function t(key, vars = {}) {
  const text = MESSAGES[current][key] ?? MESSAGES['zh-TW'][key] ?? key;
  return text.replace(/\{(\w+)\}/g, (m, name) => (name in vars ? String(vars[name]) : m));
}

/** 給測試檢查兩種語言的 key 有沒有對齊。 */
export function keysOf(lang) {
  return Object.keys(MESSAGES[lang]);
}
