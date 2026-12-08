const { contextBridge, ipcRenderer } = require('electron');
contextBridge.exposeInMainWorld('moeWin', {
  minimize: () => ipcRenderer.send('win:minimize'),
  maximize: () => ipcRenderer.send('win:maximize'),
  close: () => ipcRenderer.send('win:close'),
  platform: process.platform,
  isElectron: true,
  openModelScopeLogin: () => ipcRenderer.send('moe:modelscope-login'),
  onModelScopeToken: (cb) => ipcRenderer.on('moe:modelscope-token', (_e, tok) => cb(tok)),
  onModelScopeCookie: (cb) => ipcRenderer.on('moe:modelscope-cookie', (_e, ck) => cb(ck)),
});
