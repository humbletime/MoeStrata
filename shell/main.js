const { app, BrowserWindow, shell, ipcMain } = require('electron');
const path = require('path');
const fs = require('fs');
const { spawn } = require('child_process');
const http = require('http');

app.commandLine.appendSwitch('disable-http-cache');
app.setName('MoeStrata');
app.setDesktopName('moestrata.desktop');
const ICON = path.join(__dirname, 'icon.png');

const PORT = Number(process.env.MOESTRATA_PORT || 8788);
let backend = null;

function backendExe() {
  const dir = path.join(process.resourcesPath || __dirname, 'backend');
  const name = process.platform === 'win32' ? 'moestrata.exe' : 'moestrata';
  const p = path.join(dir, name);
  return fs.existsSync(p) ? p : null;
}

function waitHealth(ms) {
  return new Promise((resolve) => {
    const t0 = Date.now();
    const tick = () => {
      const req = http.get({ host: '127.0.0.1', port: PORT, path: '/api/health', timeout: 800 }, (res) => {
        res.resume();
        if (res.statusCode === 200) return resolve(true);
        retry();
      });
      req.on('error', retry);
      req.on('timeout', () => { req.destroy(); retry(); });
      function retry() { if (Date.now() - t0 > ms) resolve(false); else setTimeout(tick, 400); }
    };
    tick();
  });
}

async function ensureBackend() {
  if (process.env.LM_AGENT_URL) return; // dev: use an already running backend
  const exe = backendExe();
  if (!exe) return;
  if (await waitHealth(600)) return; // already running (e.g. system service)
  const home = app.getPath('userData');
  fs.mkdirSync(home, { recursive: true });
  const modelsDir = process.platform === 'win32'
    ? path.join(path.dirname(app.getPath('exe')), 'models')
    : path.join(home, 'models');
  backend = spawn(exe, [], {
    env: {
      ...process.env,
      MOESTRATA_HOME: home,
      MOESTRATA_MODELS_DIR: modelsDir,
      MOESTRATA_UI: path.join(process.resourcesPath, 'ui'),
      MOESTRATA_ADDR: `127.0.0.1:${PORT}`,
    },
    stdio: 'ignore',
    windowsHide: true,
  });
  backend.on('exit', () => { backend = null; });
  await waitHealth(20000);
}

function create() {
  const win = new BrowserWindow({
    width: 1440, height: 810, minWidth: 960, minHeight: 540,
    backgroundColor: '#0d0d0f',
    title: 'MoeStrata',
    icon: ICON,
    frame: false,
    titleBarStyle: process.platform === 'darwin' ? 'hiddenInset' : 'hidden',
    trafficLightPosition: process.platform === 'darwin' ? { x: 12, y: 12 } : undefined,
    autoHideMenuBar: true,
    webPreferences: {
      contextIsolation: true, nodeIntegration: false, spellcheck: false,
      preload: path.join(__dirname, 'preload.js'),
    },
  });
  win.setIcon(ICON);
  // 固定 16:9：支持 setAspectRatio 的平台直接锁比例，Linux 用 resize 兜底
  const RATIO = 16 / 9;
  try { win.setAspectRatio(RATIO); } catch (e) {}
  let _ratioGuard = false;
  win.on('resize', () => {
    if (_ratioGuard) return;
    if (win.isMaximized() || win.isFullScreen()) return;
    const [w, h] = win.getSize();
    const target = Math.round(w * 9 / 16);
    if (Math.abs(h - target) > 2) {
      _ratioGuard = true;
      try { win.setSize(w, target); } catch (e) {}
      setTimeout(() => { _ratioGuard = false; }, 60);
    }
  });
  const __ui = (process.env.LM_AGENT_URL || `http://127.0.0.1:${PORT}/`) + '?ui=' + Date.now();
  win.webContents.session.clearCache().catch(() => {}).finally(() => win.loadURL(__ui));
  win.webContents.on('did-finish-load', () => {
    try {
      const code = fs.readFileSync(path.join(__dirname, 'winctl-fallback.js'), 'utf8');
      win.webContents.executeJavaScript(code).catch(() => {});
    } catch (e) {}
  });
  win.webContents.setWindowOpenHandler(({ url }) => {
    if (url.startsWith(`http://127.0.0.1:${PORT}`)) return { action: 'allow' };
    shell.openExternal(url);
    return { action: 'deny' };
  });
  ipcMain.removeAllListeners('win:minimize');
  ipcMain.removeAllListeners('win:maximize');
  ipcMain.removeAllListeners('win:close');
  ipcMain.on('win:minimize', () => win.minimize());
  ipcMain.on('win:maximize', () => (win.isMaximized() ? win.unmaximize() : win.maximize()));
  ipcMain.on('win:close', () => win.close());

  ipcMain.removeAllListeners('moe:modelscope-login');
  ipcMain.on('moe:modelscope-login', () => {
    const login = new BrowserWindow({
      width: 1000, height: 760, title: '魔搭 ModelScope 登录', parent: win,
      backgroundColor: '#ffffff', autoHideMenuBar: true,
      webPreferences: { contextIsolation: true, nodeIntegration: false },
    });
    login.loadURL('https://www.modelscope.cn/my/myaccesstoken');
    const timer = setInterval(async () => {
      if (login.isDestroyed()) return;
      try {
        const tok = await login.webContents.executeJavaScript(`(() => {
          const txt = document.body ? document.body.innerText : '';
          const m = txt.match(/(?:Access Token|访问令牌|access token)[\\s\\S]{0,160}?([A-Za-z0-9_-]{24,64})/i);
          if (m) return m[1];
          for (const el of document.querySelectorAll('input,textarea')) {
            const v = el.value || '';
            if (v.length >= 24 && /^[A-Za-z0-9_-]+$/.test(v)) return v;
          }
          return null;
        })()`);
        if (tok) { clearInterval(timer); win.webContents.send('moe:modelscope-token', tok); login.close(); }
      } catch (e) {}
    }, 1500);
    login.on('close', async () => {
      try {
        const cs = await login.webContents.session.cookies.get({ domain: '.modelscope.cn' });
        if (cs.length) win.webContents.send('moe:modelscope-cookie', cs.map(c => c.name + '=' + c.value).join('; '));
      } catch (e) {}
    });
    login.on('closed', () => clearInterval(timer));
  });
  return win;
}

app.whenReady().then(async () => {
  await ensureBackend();
  create();
  app.on('activate', () => { if (BrowserWindow.getAllWindows().length === 0) create(); });
});
app.on('before-quit', () => { try { if (backend) backend.kill(); } catch (e) {} });
app.on('window-all-closed', () => { if (process.platform !== 'darwin') app.quit(); });
