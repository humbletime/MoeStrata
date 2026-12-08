// 兜底窗口控制：如果页面还没有自绘标题栏，注入一个极简可拖动条
(function(){
  if (!window.moeWin) return;
  if (document.querySelector('[data-titlebar]')) return;
  if (document.getElementById('moe-sysbar')) return;
  const bar = document.createElement('div');
  bar.id = 'moe-sysbar';
  bar.style.cssText = 'position:fixed;left:0;right:0;top:0;height:28px;z-index:99999;' +
    'background:rgba(18,18,22,.92);border-bottom:1px solid #232329;-webkit-app-region:drag;' +
    'display:flex;align-items:center;justify-content:flex-end;gap:2px;padding:0 6px;';
  const mk = (t, fn, danger) => {
    const b = document.createElement('button');
    b.textContent = t;
    b.style.cssText = 'width:34px;height:22px;border:0;border-radius:6px;background:transparent;' +
      'color:' + (danger ? '#e2686b' : '#9a9aa4') + ';font:12px/1 sans-serif;-webkit-app-region:no-drag;cursor:pointer';
    b.onmouseenter = () => b.style.background = danger ? '#3a1f24' : '#22222c';
    b.onmouseleave = () => b.style.background = 'transparent';
    b.onclick = fn;
    return b;
  };
  bar.append(mk('—', () => window.moeWin.minimize()),
             mk('□', () => window.moeWin.maximize()),
             mk('✕', () => window.moeWin.close(), true));
  document.documentElement.appendChild(bar);
  document.body.style.paddingTop = '28px';
})();
