// 由 index.html 注入的界面骨架（原 index.html 的 body 标记 + svg sprite）
const __SHELL = `<svg class="sprite" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" focusable="false">
  <symbol id="i-chat" viewBox="0 0 24 24"><path d="M20.5 11.5a8.5 8.5 0 0 1-12.2 7.6L4 20.5l1.4-4.3A8.5 8.5 0 1 1 20.5 11.5z"/></symbol>
  <symbol id="i-layers" viewBox="0 0 24 24"><path d="M12 3.2 3.6 7.4 12 11.6l8.4-4.2L12 3.2z"/><path d="M3.6 12 12 16.2 20.4 12"/><path d="M3.6 16.5 12 20.7l8.4-4.2"/></symbol>
  <symbol id="i-cpu" viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2"/><rect x="10" y="10" width="4" height="4"/><path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4"/></symbol>
  <symbol id="i-compass" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="m15.6 8.4-1.9 5.3-5.3 1.9 1.9-5.3 5.3-1.9z"/></symbol>
  <symbol id="i-rocket" viewBox="0 0 24 24"><path d="M4.6 16.4c-1.4 1.9-1 3.9-1 3.9s2 .4 3.9-1"/><path d="M9 15.2 6.8 13c0-5.6 4.3-10 12.2-10 0 7.9-4.4 12.2-10 12.2z"/><circle cx="14.5" cy="8.5" r="1.2"/></symbol>
  <symbol id="i-cloud" viewBox="0 0 24 24"><path d="M7 18.5h10.2a4 4 0 0 0 .6-7.9A6 6 0 0 0 6.2 9 4.8 4.8 0 0 0 7 18.5z"/></symbol>
  <symbol id="i-monitor" viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8.5 20h7M12 16v4"/></symbol>
  <symbol id="i-refresh" viewBox="0 0 24 24"><path d="M20 12a8 8 0 1 1-2.4-5.7"/><path d="M20 4.2V9h-4.8"/></symbol>
  <symbol id="i-close" viewBox="0 0 24 24"><path d="M6 6l12 12M18 6 6 18"/></symbol>
  <symbol id="i-min" viewBox="0 0 24 24"><path d="M6 12h12"/></symbol>
  <symbol id="i-max" viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="1.2"/></symbol>
  <symbol id="i-chevron-down" viewBox="0 0 24 24"><path d="m6.5 9.5 5.5 5.5 5.5-5.5"/></symbol>
  <symbol id="i-chevron-left" viewBox="0 0 24 24"><path d="m14 6-6 6 6 6"/></symbol>
  <symbol id="i-chevron-right" viewBox="0 0 24 24"><path d="m10 6 6 6-6 6"/></symbol>
  <symbol id="i-sidebar" viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/></symbol>
  <symbol id="i-search" viewBox="0 0 24 24"><circle cx="11" cy="11" r="6.5"/><path d="m15.8 15.8 4.2 4.2"/></symbol>
  <symbol id="i-sort" viewBox="0 0 24 24"><path d="M4 7h9M4 12h6M4 17h3"/><path d="M17 5v13"/><path d="m14 15 3 3 3-3"/></symbol>
  <symbol id="i-play" viewBox="0 0 24 24"><path d="M8 5.3v13.4L19 12 8 5.3z" fill="currentColor" stroke="none"/></symbol>
  <symbol id="i-stop" viewBox="0 0 24 24"><rect x="7" y="7" width="10" height="10" rx="1.6" fill="currentColor" stroke="none"/></symbol>
  <symbol id="i-trash" viewBox="0 0 24 24"><path d="M4 7h16M9.5 7V5.5A1.5 1.5 0 0 1 11 4h2a1.5 1.5 0 0 1 1.5 1.5V7M6 7l1 12.5A1.5 1.5 0 0 0 8.5 21h7a1.5 1.5 0 0 0 1.5-1.5L18 7M10 11v6M14 11v6"/></symbol>
  <symbol id="i-people" viewBox="0 0 24 24"><circle cx="9" cy="8" r="3"/><path d="M3.5 20c0-3 2.5-5 5.5-5s5.5 2 5.5 5"/><circle cx="17" cy="9" r="2.2"/><path d="M15.5 14.3c2.6.2 4.5 2 4.5 4.7"/></symbol>
  <symbol id="i-sliders" viewBox="0 0 24 24"><path d="M4 8h5.5M14.5 8H20M4 16h6.5M17.5 16H20"/><circle cx="12" cy="8" r="2"/><circle cx="15" cy="16" r="2"/></symbol>
  <symbol id="i-spark" viewBox="0 0 24 24"><path d="m12 3.6 1.6 5 5 1.6-5 1.6-1.6 5-1.6-5-5-1.6 5-1.6 1.6-5z"/><path d="M18.5 16.5 19 18l1.5.5L19 19l-.5 1.5L18 19l-1.5-.5L18 18l.5-1.5z"/></symbol>
  <symbol id="i-download" viewBox="0 0 24 24"><path d="M12 3.5v11M7.5 10.5 12 15l4.5-4.5M4.5 20.5h15"/></symbol>
  <symbol id="i-external" viewBox="0 0 24 24"><path d="M14.5 4H20v5.5M20 4l-8.5 8.5M18 14v5a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 19V7.5A1.5 1.5 0 0 1 5 6h5"/></symbol>
  <symbol id="i-sun" viewBox="0 0 20 20"><circle cx="10" cy="10" r="3.6"/><path d="M10 2.4v2M10 15.6v2M2.4 10h2M15.6 10h2M4.6 4.6l1.4 1.4M14 14l1.4 1.4M15.4 4.6L14 6M6 14l-1.4 1.4"/></symbol>
<symbol id="i-moon" viewBox="0 0 20 20"><path d="M15.5 12.4A6.5 6.5 0 0 1 7.6 4.5a6.6 6.6 0 1 0 7.9 7.9z"/></symbol>
<symbol id="i-download-tray" viewBox="0 0 24 24"><path d="M12 3.5v10.5"/><path d="M7.5 10 12 14.5 16.5 10"/><path d="M4.5 15.5v3.2a1.3 1.3 0 0 0 1.3 1.3h12.4a1.3 1.3 0 0 0 1.3-1.3v-3.2"/></symbol>
<symbol id="i-folder" viewBox="0 0 20 20"><path d="M3 6.4A1.4 1.4 0 0 1 4.4 5h3.9l1.9 2h5.4A1.4 1.4 0 0 1 17 8.4v7.2a1.4 1.4 0 0 1-1.4 1.4H4.4A1.4 1.4 0 0 1 3 15.6z"/></symbol>
<symbol id="i-file" viewBox="0 0 20 20"><path d="M6 3.2h5.8l4 4v9.1a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V4.2a1 1 0 0 1 1-1z"/><path d="M11.8 3.4v4h4"/></symbol>
<symbol id="i-plus" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></symbol>
  <symbol id="i-check" viewBox="0 0 24 24"><path d="m5 12.5 4.5 4.5L19 7.5"/></symbol>
  <symbol id="i-alert" viewBox="0 0 24 24"><path d="M12 4.2 2.9 20h18.2L12 4.2z"/><path d="M12 10v4.4M12 17.4v.1"/></symbol>
  <symbol id="i-info" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 11v5.5M12 7.8v.1"/></symbol>
  <symbol id="i-arrow-up" viewBox="0 0 24 24"><path d="M12 19V5M6.5 10.5 12 5l5.5 5.5"/></symbol>
  <symbol id="i-arrow-right" viewBox="0 0 24 24"><path d="M4.5 12h15M13.5 6l6 6-6 6"/></symbol>
  <symbol id="i-bolt" viewBox="0 0 24 24"><path d="M13 2.5 4.5 14H11l-1 7.5L19.5 10H13l0-7.5z"/></symbol>
</svg>

<div class="app">
  <header class="titlebar" data-titlebar id="titlebar">
    <div class="tb-brand">
      <span class="brand-mark" aria-hidden="true"><svg class="ic" viewBox="0 0 24 24"><use href="#i-layers"/></svg></span>
      <span class="brand-word">MoeStrata</span>
    </div>
    <div class="tb-view">
      <span class="tb-title" id="tbTitle">对话</span>
      <span class="tb-sub" id="tbSub">本地实例</span>
    </div>
    <div class="tb-sp"></div>
    <div class="tb-right">
      <button class="tb-icon" id="taskTop" title="运行任务" aria-label="运行任务">⏳<span class="task-dot" hidden></span></button>
      <button class="tb-icon" id="dlTop" title="下载管理器" aria-label="下载管理器"><svg class="ic"><use href="#i-download-tray"/></svg></button>
      <div class="status-chip" id="statusChip" title="守护进程状态"><span class="dot warn" id="dot"></span><span id="status">连接中</span></div>
      <div class="win-controls" id="winControls">
        <button class="win-btn" id="winMin" data-win="min" title="最小化" aria-label="最小化"><svg class="ic"><use href="#i-min"/></svg></button>
        <button class="win-btn" id="winMax" data-win="max" title="最大化" aria-label="最大化"><svg class="ic"><use href="#i-max"/></svg></button>
        <button class="win-btn" id="winClose" data-win="close" title="关闭" aria-label="关闭"><svg class="ic"><use href="#i-close"/></svg></button>
      </div>
    </div>
  </header>

  <div class="shell">
    <aside class="rail">
      <nav class="nav" id="nav" aria-label="主导航">
        <button class="nav-item on" data-v="chat" title="对话"><svg class="ic"><use href="#i-chat"/></svg><span>对话</span></button>
        <button class="nav-item" data-v="market" title="模型市场"><svg class="ic"><use href="#i-compass"/></svg><span>模型市场</span></button>
        <button class="nav-item" data-v="engines" title="推理引擎"><svg class="ic"><use href="#i-cpu"/></svg><span>推理引擎</span></button>
        <button class="nav-item" data-v="cloud" title="云端 API"><svg class="ic"><use href="#i-cloud"/></svg><span>云端 API</span></button>
        <button class="nav-item" data-v="convert" title="格式转换"><svg class="ic"><use href="#i-refresh"/></svg><span>格式转换</span></button>
        <button class="nav-item" data-v="deploy" title="部署"><svg class="ic"><use href="#i-rocket"/></svg><span>部署</span></button>
        <button class="nav-item" data-v="models" title="本地模型"><svg class="ic"><use href="#i-layers"/></svg><span>本地模型</span></button>
        <button class="nav-item" data-v="teams" title="AI 智能体团队"><svg class="ic"><use href="#i-people"/></svg><span>AI 团队</span></button>
        <button class="nav-item" data-v="system" title="系统"><svg class="ic"><use href="#i-monitor"/></svg><span>监控</span></button>
      </nav>
      <div class="rail-sec" data-sec="team"><span class="sec-lead"><svg class="ic sec-ico"><use href="#i-people"/></svg><svg class="ic sec-chev"><use href="#i-chevron-down"/></svg></span><span class="sec-label">AI 智能体团队</span><span class="count" id="teamCount">0</span></div>
      <div class="team-list" id="teamList"></div>
      <div class="rail-sec" data-sec="inst"><span class="sec-lead"><svg class="ic sec-ico"><use href="#i-layers"/></svg><svg class="ic sec-chev"><use href="#i-chevron-down"/></svg></span><span class="sec-label">实例</span><span class="count" id="instCount">0</span></div>
      <div class="inst-list" id="instList"></div>

      <div class="rail-sec ws-sec" data-sec="ws">
        <span class="sec-lead"><svg class="ic sec-ico"><use href="#i-folder"/></svg><svg class="ic sec-chev"><use href="#i-chevron-down"/></svg></span>
        <span class="sec-label">工作区</span>
        <span class="ws-tools">
          <button class="ws-ico" id="wsSearch" title="搜索会话"><svg class="ic"><use href="#i-search"/></svg></button>
          <button class="ws-ico" id="wsSort" title="切换排序（最近/标题）"><svg class="ic"><use href="#i-sort"/></svg></button>
          <button class="ws-ico" id="wsArch" title="显示已归档">🗄</button>
          <button class="ws-ico" id="wsNew" title="新建会话"><svg class="ic"><use href="#i-plus"/></svg></button>
        </span>
      </div>
      <div class="ws-search" id="wsSearchBox" hidden><input id="wsQ" placeholder="搜索标题或内容…"></div>
      <div class="ws-list" id="wsList"></div>
      <div class="rail-foot">
        <button class="rail-credit" id="aboutBtn" title="关于 MoeStrata">MoeStrata · v0.1.0</button>
        <div class="gw">
          <div class="gw-k">OpenAI 兼容网关</div>
          <div class="gw-v">127.0.0.1:8788/v1</div>
        </div>
        <button class="rail-toggle" id="railToggle" title="收起侧栏" aria-label="收起侧栏"><svg class="ic"><use href="#i-sidebar"/></svg></button>
      </div>
    </aside>

    <main class="main">
      <div class="view" id="view"></div>

      <div class="composer" id="composer">
        <div class="composer-inner">
          <div class="box">
            <textarea id="input" rows="1" placeholder="写一句想说的话…" aria-label="输入消息"></textarea>
            <div class="box-row">
              <button class="sess-stat" id="sessStatBtn" title="会话统计">0 轮 · —</button>
              <span class="hint">Enter 发送 · Shift + Enter 换行</span>
              <div class="box-actions">
                <select id="effortSel" class="effort-sel" title="思考强度">
                  <option value="auto">思考·自动</option>
                  <option value="off">思考·关</option>
                  <option value="low">思考·低</option>
                  <option value="medium">思考·中</option>
                  <option value="high">思考·高</option>
                  <option value="xhigh">思考·极高</option>
                  <option value="max">思考·最大（max）</option>
                </select>
                <button class="btn xs" id="advPerm" title="高级权限：模型可只读访问 /data 与家目录，并查询 MoeStrata 状态">高级</button>
                <button class="inst-chip" id="instChip" title="选择实例">
                  <span class="dot off" id="chipDot"></span><span id="instName">未选实例</span>
                  <svg class="ic"><use href="#i-chevron-down"/></svg>
                </button>
                <button class="send" id="send" title="发送" aria-label="发送"><svg class="ic"><use href="#i-arrow-up"/></svg></button>
              </div>
            </div>
          </div>
          <div class="sess-pop" id="sessPop" hidden>
            <div class="sp-h">会话统计</div>
            <div class="sp-row"><span>模型用时</span><b id="sp_model">0 秒</b></div>
            <div class="sp-row"><span>工具调用用时</span><b id="sp_tool">0 秒</b></div>
            <div class="sp-row"><span>首 token 平均 (TTFT)</span><b id="sp_ttft">—</b></div>
            <div class="sp-row"><span>输出速度 (TPS)</span><b id="sp_tps">—</b></div>
            <div class="sp-row"><span>轮次 / 工具步数</span><b id="sp_round">0 / 0</b></div>
            <div class="sp-sec">Token 用量</div>
            <div class="sp-total"><span id="tk_total">0</span> tok</div>
            <div class="sp-row"><span>缓存命中</span><b id="tk_hit">—</b></div>
            <div class="sp-row"><span>未缓存输入</span><b id="tk_uncached">0 tok</b></div>
            <div class="sp-row"><span>缓存读取</span><b id="tk_cached">0 tok</b></div>
            <div class="sp-row"><span>输出</span><b id="tk_out">0 tok</b></div>
            <div class="sp-sec">上下文已用 <span id="ctx_pct" style="margin-left:auto">0%</span></div>
            <div class="sp-row" style="padding-top:0"><span>已用 / 上限</span><b><span id="ctx_used">0</span> / <span id="ctx_total">0</span></b></div>
            <div class="ctx-bar"><i id="cb_sys"></i><i id="cb_tool"></i><i id="cb_msg"></i></div>
            <div class="sp-row"><span>■ 系统提示词</span><b id="cb_sysv">~0</b></div>
            <div class="sp-row"><span>■ 工具定义</span><b id="cb_toolv">~0</b></div>
            <div class="sp-row"><span>■ 对话消息</span><b id="cb_msgv">~0</b></div>
          </div>
        </div>
      </div>

      <aside class="panel" id="panel" aria-label="实例详情">
        <div class="panel-head">
          <div class="panel-title" id="panelTitle"><span class="pt-1">实例详情</span></div>
          <button class="icon-btn" id="panelClose" title="收起" aria-label="收起"><svg class="ic"><use href="#i-close"/></svg></button>
        </div>
        <div class="panel-body" id="panelBody"></div>
      </aside>

      <div class="modal" id="modal" role="dialog" aria-modal="true">
        <div class="sheet" id="sheet"></div>
      </div>
    </main>
  </div>
</div>
<div class="toasts" id="toasts" aria-live="polite"></div>`;
(function () { const r = document.getElementById('root'); if (r) r.innerHTML = __SHELL; })();

const API = location.origin;

/* ---------- 核心助手（放在最前，别在后续替换里被误删） ---------- */
const SHEET_LAYERS = [];
function openSheet(html, width){
  const body = `<button class="sheet-x" type="button" aria-label="关闭" onclick="closeSheet()">${icon('i-close')}</button>` + html;
  // 已有弹层时叠一层，关闭后回到上一层的状态（不会把前一个窗口顶掉）
  if($('#modal').classList.contains('open')){
    const layer = document.createElement('div');
    layer.className = 'modal open sheet-layer';
    layer.innerHTML = `<div class="sheet" style="width:min(${width||880}px,100%)">${body}</div>`;
    layer.addEventListener('click', e=>{ if(e.target===layer) closeSheet(); });
    document.body.appendChild(layer);
    SHEET_LAYERS.push(layer);
    layer.querySelector('.sheet').scrollTop = 0;
    return;
  }
  const sheet = $('#sheet');
  sheet.style.width = width ? `min(${width}px,100%)` : '';
  sheet.innerHTML = body;
  $('#modal').classList.add('open');
  sheet.scrollTop = 0;
}
function closeSheet(){
  if(SHEET_LAYERS.length){ SHEET_LAYERS.pop().remove(); return; }
  $('#modal').classList.remove('open');
}
const MK = {find:"", q:"", source:"all", railOpen:true, kind:"all", vendor:"", author:"", authorDraft:"", sort:"hot", page:1,
            items:[], feed:[], busy:false, problem:"", mem:[], memDir:""};
const MK_KINDS = [["all","全部"],["main_image","主模型·图像"],["main_video","主模型·视频"],
  ["reason_text","推理模型·纯文本"],["reason_mm","推理模型·图文理解"],["vision_eye","视觉模型"],
  ["encoder","文本编码器"],["lora","LoRA"],["audio","配音配乐"],["memtable","记忆表"]];
const MK_VENDORS = ["Qwen","MiniMax","moonshotai","zai-org","Lightricks","krea","baidu","deepseek-ai",
  "black-forest-labs","stabilityai","Wan-AI","Tencent-Hunyuan"];
const MK_AUTHORS = ["unsloth","bartowski","mradermacher","madebyollin","city96"];

const mkWord = k => (MK_KINDS.find(x=>x[0]===k)||[k,k])[1];
const heatText = n => { if(!n) return ""; if(n<10000) return String(n);
  const wan=n/10000; const r = wan>=100? String(Math.round(wan)) : (Math.round(wan*10)/10).toFixed(1).replace(/\.0$/,"");
  return r+"万"; };
const dayText = s => (s||"").slice(0,10);
function hueOf(k){ let h=0; for(let i=0;i<k.length;i++) h=(h*31+k.charCodeAt(i))%360; return h; }
const BRANDS = [
  [/minimax|海螺|hailuo/i,"minimax.svg"],[/qwen|通义|万相|wan[\d.·\- ]|qwq|千问/i,"qwen.svg"],
  [/deepseek|deep\s*seek/i,"deepseek.svg"],[/kimi|moonshot|月之暗/i,"kimi.svg"],
  [/openai|sora|gpt[-\s]?image|dall/i,"openai.svg"],[/anthropic|claude/i,"anthropic.svg"],
  [/gemini|veo|google/i,"google.svg"],[/aliyun|阿里云|百炼|dashscope/i,"alibabacloud.svg"],
  [/ollama/i,"ollama.svg"],[/lm\s*studio/i,"lmstudio.svg"],[/openrouter/i,"openrouter.svg"],
  [/mistral/i,"mistralai.svg"],[/kling|可灵/i,"kling.png"],[/bonsai|prism|abliterated/i,"prism-ml.png"],
  [/cosyvoice/i,"funaudiollm.png"],[/comfy/i,"comfy-org.png"]];
function brandLogo(...keys){
  const hay=keys.filter(Boolean).join(" ").toLowerCase();
  for(const [re,f] of BRANDS){ if(re.test(hay)) return "/brands/"+f; } return null;
}
function mkCard(it){
  const heat = heatText(it.downloads);
  const logo = brandLogo(it.id, it.name, it.author);
  const h = hueOf(it.author||it.id||"x");
  const ava = logo ? `<img class="lxmk-logo${logo.endsWith('.png')?' is-png':''}" src="${logo}" alt="">`
    : `<span class="lxmk-ava" title="${esc(it.author||'')}" style="background:hsl(${h} 34% 22%);color:hsl(${h} 58% 74%)">${esc((it.author||it.name||it.id||"?").slice(0,1).toUpperCase())}</span>`;
  return `<article class="lxmk-card" data-id="${esc(it.id)}">
    <div class="lxmk-top">${ava}
      <div class="lxmk-id"><span class="lxmk-name">${esc(it.name||it.id)}</span>
        <span class="lxmkm-by">${esc(it.author||"未署名")}</span></div>
      ${heat?`<span class="lxmkm-heat" title="下载量">↓ ${heat}</span>`:""}</div>
    <div class="lxmk-badges">${it.kind?`<em class="lxmk-kind">${esc(mkWord(it.kind))}</em>`:""}
      ${it.quantized?'<em class="lxmkm-tag is-quant">含量化</em>':""}
      ${it.gated?'<em class="lxmkm-tag is-gated">需授权</em>':""}</div>
    <div class="lxmkm-act"><button class="lxmkm-link is-more" data-detail="${esc(it.id)}">查看详情</button>
      <a class="lxmkm-link" href="${esc(it.url||('https://huggingface.co/'+it.id))}" target="_blank" rel="noreferrer">技术库 ↗</a></div></article>`;
}
async function mkLoad(){
  if(MK.kind==='memtable') return mkLoadMem();
  MK.busy=true; MK.problem=""; mkPaint();
  try{
    const src=(MK.source==='hf')?'':(MK.source||'all');
    const qs=new URLSearchParams({kind:MK.kind,vendor:MK.vendor,author:MK.author,q:MK.q,sort:MK.sort,page:MK.page,source:src});
    const d=await j('/api/market?'+qs.toString());
    if(!d.ok){ MK.items=[]; MK.problem=d.say||'仓库没答话，稍后再试'; } else { MK.items=d.items||[]; MK.pins=d.pins||[]; MK.notice=d.notice||{}; }
  }catch(e){ MK.items=[]; MK.problem='仓库没答话，稍后再试'; }
  MK.busy=false; mkPaint();
}
async function mkLoadMem(){
  MK.busy=true; mkPaintMem();
  try{
    const d=await j('/api/market/memtables');
    if(!d.ok){ MK.mem=[]; MK.problem=d.say||'读取失败'; }
    else { MK.mem=d.items||[]; MK.memDir=d.dir||''; MK.problem=''; }
  }catch(e){ MK.mem=[]; MK.problem='仓库没答话，稍后再试'; }
  MK.busy=false; mkPaintMem();
}
function mkPaintMem(){
  const el=document.querySelector('#mk_main'); if(!el) return;
  if(MK.busy){ el.innerHTML='<div class="lxmk-grid">'+Array.from({length:3}).map(()=>'<div class="lxmk-card sk-card"><div class="sk" style="height:12px;width:60%"></div><div class="sk" style="height:9px;width:40%;margin-top:8px"></div><div class="sk" style="height:16px;width:52%;margin-top:10px"></div></div>').join('')+'</div>'; return; }
  const groups={}; (MK.mem||[]).forEach(it=>{ const k=it.vendor_label||it.vendor||'其他'; (groups[k]=groups[k]||[]).push(it); });
  const body=Object.entries(groups).map(([v,arr])=>`<div class="lxmkm-feed"><span class="gt">${esc(v)}</span>
    <div class="lxmk-grid">${arr.map(mkMemCard).join('')}</div></div>`).join('');
  el.innerHTML=`<div class="mut" style="margin:0 0 12px;font-size:11.5px">已找到的 Engram / PLE 记忆表，按厂商归档；只列实际能取到公开分片的条目。下载优先存到对应模型的目录，没有本地模型时存到模型盘：${esc(MK.memDir||'')}</div>
    ${body||`<div class="empty"><div class="em-ic">${icon('i-compass')}</div><h4>${MK.problem?'读取失败':'还没有可下载的记忆表'}</h4><p>${esc(MK.problem||'等官方放出独立分片后会自动出现。')}</p></div>`}`;
  el.querySelectorAll('[data-mem-dl]').forEach(b=>b.onclick=()=>mtSheet(b.dataset.memDl));
}
function mkMemCard(it){
  const kind=it.kind==='ple'?'PLE':'Engram';
  const gb=Number(it.gib||0);
  return `<article class="lxmk-card">
    <div class="lxmk-top"><span class="lxmk-ava" style="background:#1d2a2a;color:#7fd6c2">${kind==='PLE'?'P':'E'}</span>
      <div class="lxmk-id"><span class="lxmk-name">${esc(it.model||it.id)}</span>
        <span class="lxmkm-by">${esc(it.repo)}</span></div>
      <span class="lxmkm-heat" title="分片数">${it.files} 片</span></div>
    <div class="lxmk-badges"><em class="lxmk-kind">${kind} 记忆表</em>
      <em class="lxmkm-tag is-quant">${gb.toFixed(1)} GiB</em>
      ${it.installed?'<em class="lxmkm-tag is-quant">已内置</em>':''}</div>
    <div class="mut" style="margin:6px 0 8px;font-size:11px;line-height:1.5">${esc(it.note||'')}</div>
    <div class="mut" style="font-size:10.5px;word-break:break-all;margin-bottom:8px">存到 ${esc(it.dest||MK.memDir)}</div>
    <div class="lxmkm-act">${it.installed
      ? '<span class="mut" style="font-size:11px">本地模型已带这张表</span>'
      : `<button class="btn sm pri" data-mem-dl="${esc(it.id)}">下载到硬盘</button>`}
      <a class="lxmkm-link" href="https://huggingface.co/${esc(it.repo)}/tree/main" target="_blank" rel="noreferrer">仓库 ↗</a></div>
  </article>`;
}
async function mtSheet(id){
  const it=(MK.mem||[]).find(x=>x.id===id)||{};
  const started=Date.now();
  const gib=n=>((n||0)/1073741824).toFixed(2)+' GiB';
  openSheet(`<h3>下载记忆表 · ${esc(it.model||id)}</h3>
    <div class="sub">${esc(it.vendor_label||'')} · ${it.kind==='ple'?'PLE':'Engram'} · ${it.files||'—'} 个分片。分片会同时出现在「下载」页，可暂停/取消。</div>
    <div class="dt-prog" style="margin-top:12px">
      <div class="dt-line"><b id="mt_cur">准备中…</b><span class="mut" id="mt_eta">已用 0s</span></div>
      <div class="sc-bar" style="height:6px"><b id="mt_bar" style="width:0%"></b></div>
      <div class="mut" id="mt_cnt" style="margin-top:6px;font-size:11px">0 / —</div>
    </div>
    <div class="mut" style="margin-top:8px;font-size:11px;word-break:break-all">落盘：${esc(it.dest||MK.memDir||'')}</div>
    <div id="mt_log" class="adv-log" style="max-height:220px;overflow:auto;margin-top:10px;font-size:11px"><div class="mut">开始…</div></div>
    <div class="sheet-foot"><button class="btn pri" id="mt_go">在下载页查看</button>
      <button class="btn" id="mt_bg">后台运行，关闭</button></div>`, 660);
  document.querySelector('#mt_bg').onclick=()=>closeSheet();
  document.querySelector('#mt_go').onclick=()=>{ closeSheet(); setView('downloads'); };
  const r=await j('/api/market/memtable/download',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id})});
  if(!r.ok){ const c=document.querySelector('#mt_cur'); if(c) c.textContent=r.say||'启动失败'; toast(r.say||'启动失败','err'); return; }
  let seen=0;
  const tick=async()=>{
    const st=await j('/api/market/memtable/status?id='+encodeURIComponent(id)).catch(()=>null);
    if(!st) return;
    const eta=document.querySelector('#mt_eta'); if(eta) eta.textContent='已用 '+Math.round((Date.now()-started)/1000)+' s';
    const cur=document.querySelector('#mt_cur'); if(cur && st.current) cur.textContent=st.current;
    const bar=document.querySelector('#mt_bar'), cnt=document.querySelector('#mt_cnt');
    const total=st.total||0, done=st.done||0;
    if(bar && total) bar.style.width=Math.round(done*100/total)+'%';
    if(cnt) cnt.textContent=`${done} / ${total||'—'} 分片 · ${gib(st.bytes)} / ${gib(st.bytes_total)}`;
    const log=document.querySelector('#mt_log'); const arr=st.log||[];
    if(log && arr.length>seen){ arr.slice(seen).forEach(l=>log.insertAdjacentHTML('beforeend',`<div class="mut">${esc(l.msg||l)}</div>`)); seen=arr.length; log.scrollTop=log.scrollHeight; }
    if(st.phase==='done'){ if(bar) bar.style.width='100%'; toast(st.say||'下载完成','ok'); return; }
    if(st.phase==='failed'){ toast(st.say||'下载失败','err'); return; }
    setTimeout(tick,2000);
  };
  setTimeout(tick,800);
}
async function mkFeed(){ try{ const d=await j('/api/market/feed'); MK.feed=d.ok?(d.items||[]):[]; }catch(e){ MK.feed=[]; } }
function openMsToken(){
  openSheet(`<h3>魔搭 ModelScope 令牌</h3>
    <div class="sub">搜索/下载魔搭现在要求登录。登录 modelscope.cn → 头像 → 访问令牌，复制后填这里（只存本机 config/modelscope.json）。</div>
    <input id="ms_tok" placeholder="粘贴 Access Token" style="width:100%;margin-top:10px">
    <div style="display:flex;gap:8px;margin-top:10px"><button class="btn pri" id="ms_save">保存</button>
      <button class="btn" onclick="closeSheet()">取消</button></div>
    <div class="mut" id="ms_msg" style="margin-top:8px"></div>`);
  const saveBtn=document.querySelector('#ms_save');
  if(saveBtn) saveBtn.onclick=async()=>{
    const t=document.querySelector('#ms_tok').value.trim();
    const r=await j('/api/market/ms_token',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({token:t})});
    const m=document.querySelector('#ms_msg'); if(m) m.textContent=r.say||'';
    if(r.ok) setTimeout(()=>{ closeSheet(); mkLoad(); }, 500);
  };
}
function mkPaint(){
  const el=document.querySelector('#mk_main'); if(!el) return;
  if(MK.busy){
    el.innerHTML='<div class="lxmk-grid">'+Array.from({length:6}).map(()=>'<div class="lxmk-card sk-card"><div class="sk" style="width:34px;height:34px;border-radius:9px"></div><div class="sk" style="height:11px;width:72%;margin-top:2px"></div><div class="sk" style="height:9px;width:46%"></div><div class="sk" style="height:17px;width:58%;margin-top:6px"></div></div>').join('')+'</div>';
    return;
  }
  const pins=(MK.pins&&MK.pins.length)?`<div class="lxmkm-feed"><span class="gt">NInfer v3 · 精选直达</span>
    <div class="lxmkm-rail-row">${MK.pins.map(p=>`<div class="lxmkm-slot"><div class="lxmk-card" style="border-color:#3a3320">
      <div class="lxmk-top"><span class="lxmk-ava" style="background:#2a2213;color:#e5b455">N</span>
        <div class="lxmk-id"><span class="lxmk-name">${esc(p.name)}</span>
          <span class="lxmkm-by">${esc(p.author)} · ${p.size_gib} GiB</span></div></div>
      <div class="lxmk-badges"><em class="lxmk-kind">NInfer v3</em>${(p.tags||[]).map(t=>`<em class="lxmkm-tag">${esc(t)}</em>`).join('')}</div>
      <div class="mut" style="margin:6px 0 8px;font-size:11px;line-height:1.5">${esc(p.note||'')}</div>
      <div class="lxmkm-act"><button class="btn sm pri" data-pin-dl="${esc(p.id)}" data-file="${esc(p.file)}">下载 ${p.size_gib} GiB</button>
        <a class="lxmkm-link" href="https://huggingface.co/${esc(p.id)}" target="_blank">仓库</a></div></div></div>`).join('')}</div></div>`:'';
  const feedRow=(MK.kind==='all'&&MK.q===''&&MK.feed.length)?
    `<div class="lxmkm-feed"><span class="gt">大厂新发布</span><div class="lxmkm-rail-row">${MK.feed.map(it=>`<div class="lxmkm-slot">${mkCard(it)}</div>`).join('')}</div></div>`:'';
  const msNeed = MK.source==='modelscope' && MK.notice && MK.notice.need_token;
  const grid=MK.items.length?`<div class="lxmk-grid">${MK.items.map(mkCard).join('')}</div>`
    : `<div class="empty"><div class="em-ic">${icon('i-compass')}</div><h4>${msNeed?'魔搭需要登录':(MK.problem?'仓库没答话':'没找到对得上的模型')}</h4>
       <p>${msNeed?'登录魔搭后即可搜索和显示魔搭模型。':(MK.problem?esc(MK.problem):'换个用途，或把厂商、作者清掉再试。')}</p>
       ${msNeed?'<button class="btn sm pri" id="mk_ms_login2">魔搭登录</button> ':''}
       <button class="btn sm" id="mk_reset">清掉筛选</button></div>`;
  el.innerHTML=`${pins}${feedRow}${grid}
    ${(MK.items.length||MK.page>1)?`<div class="lxmkm-pager">
      <button class="btn sm" id="mk_prev" ${MK.page<=1?'disabled':''}>上一页</button>
      <span class="lxmkm-page">${MK.page}</span>
      <button class="btn sm" id="mk_next" ${MK.items.length===0?'disabled':''}>下一页</button></div>`:''}`;

  el.querySelectorAll('[data-detail]').forEach(b=>b.onclick=e=>{ e.stopPropagation(); mkDetail(b.dataset.detail); });
  el.querySelectorAll('[data-pin-dl]').forEach(b=>b.onclick=async()=>{
    const repo=b.dataset.pinDl, file=b.dataset.file;
    const url=`https://huggingface.co/${repo}/resolve/main/${file}`;
    b.disabled=true; b.textContent='已加入下载…';
    const d=await j('/api/engines/download',{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({engine:'ninfer', name:file, url})});
    toast(d.ok? '已加入下载队列（在下载页看进度）':'下载失败', d.ok?'ok':'err');
    if(d.ok) b.textContent='下载中';
  });
  const msLogin=el.querySelector('#mk_ms_login2');
  if(msLogin) msLogin.onclick=()=>{ if(window.moeWin && window.moeWin.openModelScopeLogin) window.moeWin.openModelScopeLogin(); else openMsToken(); };
  const resetBtn=el.querySelector('#mk_reset');
  if(resetBtn) resetBtn.onclick=()=>{ Object.assign(MK,{find:"",q:"",kind:"all",vendor:"",author:"",authorDraft:"",page:1}); renderMarket(); };

  const rt=document.querySelector('#mk_rail_toggle');
  if(rt) rt.onclick=()=>{ MK.railOpen = MK.railOpen===false; const r=document.querySelector('#mk_rail'); if(r) r.hidden=!MK.railOpen; rt.textContent=MK.railOpen?'收起筛选':'显示筛选'; };

  const note=document.querySelector('#mk_src_note');
  if(note) note.textContent = (MK.notice&&MK.notice.need_token) ? '魔搭需要登录：切到「魔搭」后用右上角登录' : '三源实时聚合 · 搜索/筛选/排序按来源生效';

  const p=el.querySelector('#mk_prev'), n=el.querySelector('#mk_next');
  if(p) p.onclick=()=>{ MK.page=Math.max(1,MK.page-1); mkLoad(); };
  if(n) n.onclick=()=>{ MK.page+=1; mkLoad(); };
}
async function mkDetail(id){
  const box=document.createElement('div');
  const logo=brandLogo(id);
  box.className='modal open';
  const langs=[['zh','中文'],['en','English'],['hi','हिन्दी'],['es','Español'],['ar','العربية'],
               ['fr','Français'],['ru','Русский'],['bn','বাংলা'],['pt','Português'],['de','Deutsch']];
  box.innerHTML=`<div class="sheet" style="width:min(920px,94vw);max-height:88vh;display:flex;flex-direction:column">
    <h3 style="display:flex;align-items:center;gap:9px">${logo?`<img class="lxmk-logo" src="${logo}" alt="">`:''}${esc(id)}</h3>
    <div class="sub" id="mk_d">正在读仓库说明…</div>
    <div class="mk-doc-tools" style="display:flex;gap:8px;align-items:center;margin:10px 0 6px;flex-wrap:wrap">
      <select id="mk_tlang" class="select-sm" style="width:150px">
        ${langs.map(([k,v])=>`<option value="${k}" ${k==='zh'?'selected':''}>${v}</option>`).join('')}</select>
      <button class="btn sm pri" id="mk_trans">翻译说明</button>
      <button class="btn sm" id="mk_orig">看原文</button>
      <span class="mut" id="mk_tmsg"></span></div>
    <div style="display:flex;gap:12px;flex:1;min-height:0">
      <div class="mk-doc" id="mk_doc" style="flex:1;overflow:auto;font-size:12.5px;line-height:1.7"></div>
      <aside class="mk-files" id="mk_files"><div class="mut">文件列表加载中…</div></aside></div>
    <div style="margin-top:12px;display:flex;gap:8px">
      <a class="btn" href="https://huggingface.co/${esc(id)}" target="_blank">打开仓库</a>
      <button class="btn" data-close>关闭</button></div></div>`;
  document.body.appendChild(box);
  box.onclick=e=>{ if(e.target===box||e.target.hasAttribute('data-close')) box.remove(); };

  let raw='', translated=null;
  const doc=box.querySelector('#mk_doc'), sub=box.querySelector('#mk_d');
  const render=(mdText)=>{ doc.innerHTML=mkMarkdown(mdText, id); };

  try{
    const [rd,dt]=await Promise.all([
      j('/api/market/readme?id='+encodeURIComponent(id)),
      j('/api/market/detail?id='+encodeURIComponent(id)).catch(()=>({ok:false}))]);
    raw = rd.ok? (rd.md||'') : '';
    if(dt&&dt.ok&&dt.item){
      const it=dt.item;
      sub.innerHTML=`${esc(it.author)} · 点赞 ${heatText(it.likes)||'—'} · 更新 ${esc(dayText(it.updated))}${it.vlm?' · 视觉模型':''}`;
      const fl=(it.files||[]).slice(0,10);
      box.querySelector('#mk_files').innerHTML = fl.length? fl.map(f=>`<div class="mk-file">
        <b title="${esc(f.name)}">${esc(f.name)}</b>
        <span>${f.gb>=0.01? f.gb.toFixed(2)+' GiB' : Math.round(f.bytes/1024)+' KiB'}</span>
        <button class="btn sm" data-mdl="${esc(f.name)}">下载</button></div>`).join('')
        : '<div class="mut">仓库没有列出文件</div>';
      box.querySelectorAll('[data-mdl]').forEach(b=>b.onclick=async()=>{
        b.disabled=true; b.textContent='开始…';
        const r=await j('/api/models/download',{method:'POST',headers:{'Content-Type':'application/json'},
          body:JSON.stringify({repo:id, file:b.dataset.mdl})});
        b.textContent = r.ok? '已加入' : '失败';
        toast(r.say||(r.ok?'已开始下载':'下载失败'), r.ok?'ok':'err');
        if(r.ok) dlPoll(true);
        b.disabled=false;
      });
    }
    if(!raw){ doc.innerHTML='<div class="mut">这个仓库没有 README.md，或仓库要求登录</div>'; return; }
    render(raw);
    box.querySelector('#mk_orig').onclick=()=>{ if(translated!==null) render(raw); };
    box.querySelector('#mk_trans').onclick=async()=>{
      const to=box.querySelector('#mk_tlang').value, msg=box.querySelector('#mk_tmsg');
      const btn=box.querySelector('#mk_trans');
      btn.disabled=true; msg.textContent='翻译中（按 3000 字分段，可能几十秒）…';
      const r=await j('/api/translate',{method:'POST',headers:{'Content-Type':'application/json'},
        body:JSON.stringify({text:raw.slice(0,24000), to})});
      btn.disabled=false;
      if(!r.ok){ msg.textContent=r.say||'翻译失败'; return; }
      translated=r.text; msg.textContent='已翻译 · 模型 '+r.model; render(translated);
    };
  }catch(e){
    doc.innerHTML=`<div class="mut">读说明失败：${esc(e.message)}</div>`;
  }
}

/* 极简 Markdown：标题/加粗/代码块/图片/链接，够读模型卡 */
function mkMarkdown(md, repo){
  let t=(md||'').replace(/^---[\s\S]*?\n---\n/, '');
  t=t.replace(/<script[\s\S]*?<\/script>/gi,'').replace(/<style[\s\S]*?<\/style>/gi,'');
  const hl=(x)=>esc(x);
  const blocks=t.split(/\n{2,}/).map(b=>{
    const s=b.trim(); if(!s) return '';
    const img=s.match(/^!\[([^\]]*)\]\(([^)\s]+)[^)]*\)$/);
    if(img){ return `<figure style="margin:10px 0"><img src="${imgUrl(img[2],repo)}" alt="${hl(img[1])}" style="max-width:100%;border-radius:8px"><figcaption class="mut">${hl(img[1])}</figcaption></figure>`; }
    if(/^```/.test(s)){ return `<pre>${hl(s.replace(/^```[a-z]*\n?/,'').replace(/```$/,''))}</pre>`; }
    const h=s.match(/^(#{1,4})\s+(.*)$/);
    if(h){ const lv=Math.min(4,h[1].length); const sz=[18,15.5,14,13][lv-1]; return `<div style="font-size:${sz}px;font-weight:600;margin:12px 0 6px;color:var(--tx)">${inline(h[2],repo)}</div>`; }
    if(/^>\s?/.test(s)){ return `<blockquote style="border-left:2px solid var(--line-strong);padding-left:10px;color:var(--tx-2);margin:8px 0">${inline(s.replace(/^>\s?/gm,''),repo)}</blockquote>`; }
    if(/^([-*+]|\d+\.)\s/.test(s)){
      const items=s.split(/\n/).map(li=>`<li>${inline(li.replace(/^([-*+]|\d+\.)\s+/,''),repo)}</li>`).join('');
      return `<ul style="margin:6px 0 6px 18px">${items}</ul>`;
    }
    if(/^\|/.test(s)){ return `<pre style="white-space:pre-wrap">${hl(s)}</pre>`; }
    return `<p style="margin:6px 0">${inline(s,repo)}</p>`;
  });
  return blocks.join('\n');
}
function imgUrl(u, repo){
  if(/^https?:|^data:/.test(u)) return u;
  return `https://huggingface.co/${repo}/resolve/main/${u.replace(/^\.\//,'')}`;
}
function inline(t, repo){
  let x=esc(t);
  x=x.replace(/!\[([^\]]*)\]\(([^)\s]+)[^)]*\)/g,(_,a,u)=>`<img src="${imgUrl(u,repo)}" alt="${a}" style="max-width:100%;border-radius:6px">`);
  x=x.replace(/\[([^\]]+)\]\(([^)\s]+)[^)]*\)/g,(_,a,u)=>`<a href="${esc(u)}" target="_blank" style="color:var(--ac-2)">${a}</a>`);
  x=x.replace(/`([^`\n]+)`/g,'<code>$1</code>');
  x=x.replace(/\*\*([^*]+)\*\*/g,'<b>$1</b>');
  return x;
}


const $ = s => document.querySelector(s);
const $$ = s => Array.from(document.querySelectorAll(s));
const esc = s => String(s??'').replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
let INST=[], ENG=[], VIEW='chat', CUR=null, CHAT=[], busy=false, ADVPERM=false;
let TEAMS=[];
const PANEL = {id:''};
const SESS = {list:[], ws:[], q:'', sort:'recent', active:null, open:{}, showArchived:false};
let RUNNING={tune:null};
const HAS_WIN = !!(window.moeWin && typeof window.moeWin.minimize === 'function');
if(HAS_WIN) document.documentElement.classList.add('is-electron');

function icon(name, cls=''){ return `<svg class="ic ${cls}" aria-hidden="true"><use href="#${name}"/></svg>`; }
function pageHead(title, sub, right=''){
  return `<header class="page-head"><div class="ph-main"><h1>${title}</h1><p>${sub}</p></div>${right?`<div class="ph-act">${right}</div>`:''}</header>`;
}
function emptyState(ic, title, desc, action=''){
  return `<div class="empty"><div class="em-ic">${icon(ic)}</div><h4>${title}</h4><p>${desc}</p>${action}</div>`;
}
function skeleton(n=4){
  return `<div class="sk-page">${Array.from({length:n}).map(()=>'<div class="sk-card"><div class="sk" style="height:13px;width:36%"></div><div class="sk" style="height:10px;width:72%;margin-top:10px"></div><div class="sk" style="height:10px;width:56%;margin-top:7px"></div></div>').join('')}</div>`;
}
function skeletonRows(n=3){
  return `<div class="sk-page">${Array.from({length:n}).map(()=>'<div class="sk" style="height:26px;width:100%;margin-bottom:4px"></div>').join('')}</div>`;
}
function toast(msg, tone='info'){
  const el=document.createElement('div');
  el.className='toast '+tone;
  const ic = tone==='ok'?'i-check':(tone==='err'||tone==='warn')?'i-alert':'i-info';
  el.innerHTML=icon(ic)+`<span>${esc(msg)}</span>`;
  $('#toasts').appendChild(el);
  setTimeout(()=>{ el.classList.add('out'); setTimeout(()=>el.remove(),240); }, 4200);
}
function askConfirm({title, body, ok='确认', danger=false}){
  return new Promise(res=>{
    const ov=document.createElement('div');
    ov.className='modal open';
    ov.innerHTML=`<div class="sheet" style="width:min(440px,100%)">
      <button class="sheet-x" type="button" aria-label="关闭" data-no>${icon('i-close')}</button>
      <h3>${esc(title)}</h3><p class="sub">${esc(body)}</p>
      <div class="sheet-foot"><button class="btn" data-no>取消</button>
      <button class="btn ${danger?'dan':'pri'}" data-yes>${esc(ok)}</button></div></div>`;
    document.body.appendChild(ov);
    const done=v=>{ ov.remove(); res(v); };
    ov.addEventListener('click',e=>{
      if(e.target===ov||e.target.closest('[data-no]')) done(false);
      else if(e.target.closest('[data-yes]')) done(true);
    });
  });
}
const VIEW_META={downloads:['下载','存储 · 任务'],chat:['对话','本地实例'],models:['本地模型','托管与参数'],engines:['推理引擎','运行时 · 缓存 · 前端'],
  market:['模型市场','HF · 魔搭 · GitHub'],convert:['格式转换','HF · GGUF · basalt · ninfer'],deploy:['部署','引擎 + 权重'],cloud:['云端 API','OpenAI 兼容'],system:['监控','设备信息 · 硬件体检'],teams:['AI 智能体团队','规划 · 并行 · 校验'],collab:['工作站','群聊 · 编队']};
function updateTitlebar(){
  const meta=VIEW_META[VIEW]||['MoeStrata',''];
  const t=$('#tbTitle'), s=$('#tbSub'); if(!t) return;
  t.textContent=meta[0];
  const m=curInst();
  s.textContent = VIEW==='chat' ? (m? (m.name||m.id) : '未选实例') : meta[1];
  s.title=s.textContent;
}
function parseSize(v, def){
  if(v==null) return def||0;
  let t=String(v).trim().toLowerCase().replace(/[,_\s]/g,'');
  if(!t) return def||0;
  let mul=1;
  if(t.endsWith('k')){ mul=1024; t=t.slice(0,-1); }
  else if(t.endsWith('m')){ mul=1024*1024; t=t.slice(0,-1); }
  const n=parseFloat(t);
  if(isNaN(n)) return def||0;
  return Math.round(n*mul);
}
function fmtSize(n){
  if(!n) return '';
  if(n>=1048576){ const v=n/1048576; return (Number.isInteger(v)? v : v.toFixed(1))+'M'; }
  if(n>=1024){ const v=n/1024; return (Number.isInteger(v)? v : v.toFixed(1))+'k'; }
  return String(n);
}

const SIZE_CTX_PRESETS=[16384,32768,65536,131072,262144,524288,1048576];
const SIZE_OUT_PRESETS=[1024,2048,4096,8192,16384,32768,65536];
function bindValueCombo(el, presets){
  if(!el || el.dataset.vcombo) return; el.dataset.vcombo='1';
  let wrap=el.closest('.combo-wrap');
  if(!wrap){ wrap=document.createElement('div'); wrap.className='combo-wrap'; el.parentNode.insertBefore(wrap, el); wrap.appendChild(el); }
  const list=document.createElement('div'); list.className='combo-list'; list.hidden=true; wrap.appendChild(list);
  let items=presets.slice(), active=-1;
  const paint=(kw)=>{ const k=String(kw||'').trim().toLowerCase();
    items=presets.filter(v=> !k || v.toLowerCase().includes(k));
    list.innerHTML=items.map((v,i)=>`<div class="combo-item ${i===active?'on':''}" data-v="${esc(v)}">${esc(v)}</div>`).join('') || '<div class="combo-item">没有匹配</div>';
    list.querySelectorAll('[data-v]').forEach(d=>d.onmousedown=(ev)=>{ ev.preventDefault(); pick(d.dataset.v); });
  };
  const open=()=>{ paint(''); const r=wrap.getBoundingClientRect(); const below=window.innerHeight-r.bottom;
    list.style.top = (below<190 && r.top>190)? 'auto':'calc(100% + 4px)';
    list.style.bottom = (below<190 && r.top>190)? 'calc(100% + 4px)':'auto';
    list.hidden=false; };
  const close=()=>{ list.hidden=true; active=-1; };
  const pick=(v)=>{ el.value=v; close(); };
  el.addEventListener('focus', open); el.addEventListener('click', open);
  el.addEventListener('input', ()=>{ active=-1; paint(el.value); list.hidden=false; });
  el.addEventListener('keydown', e=>{
    if(e.key==='ArrowDown'||e.key==='ArrowUp'){ if(list.hidden) open(); const c=list.querySelectorAll('[data-v]').length; if(!c) return;
      active=(active+(e.key==='ArrowDown'?1:-1)+c)%c; paint(el.value); e.preventDefault(); }
    else if(e.key==='Enter'){ e.preventDefault(); if(!list.hidden && items[active]!==undefined) pick(items[active]); close(); }
    else if(e.key==='Escape') close();
  });
  el.addEventListener('blur', ()=>setTimeout(close,120));
}
function bindSizeCombo(el, presets){
  if(!el || el.dataset.combo) return; el.dataset.combo='1';
  let wrap=el.closest('.combo-wrap');
  if(!wrap){ wrap=document.createElement('div'); wrap.className='combo-wrap'; el.parentNode.insertBefore(wrap, el); wrap.appendChild(el); }
  const hint=document.createElement('div'); hint.className='num-hint'; wrap.appendChild(hint);
  const showHint=()=>{ const n=parseSize(el.value, 0); hint.textContent = (el.value && n && String(el.value).toLowerCase()!==String(n)) ? ('= '+n) : ''; };
  const list=document.createElement('div'); list.className='combo-list'; list.hidden=true; wrap.appendChild(list);
  let items=presets.slice(), active=-1;
  const paint=(kw)=>{ const k=String(kw||'').trim().toLowerCase(); const num=k? parseSize(k, NaN): NaN;
    items=presets.filter(n=> !k || isNaN(num) || String(n).startsWith(String(num)));
    list.innerHTML=items.map((n,i)=>`<div class="combo-item ${i===active?'on':''}" data-n="${n}">${fmtSize(n)}<span>${n}</span></div>`).join('') || '<div class="combo-item">没有匹配</div>';
    list.querySelectorAll('[data-n]').forEach(d=>d.onmousedown=(ev)=>{ ev.preventDefault(); pick(+d.dataset.n); });
  };
  const open=()=>{
    paint('');
    const r=wrap.getBoundingClientRect();
    const below=window.innerHeight - r.bottom;
    list.style.top = (below < 190 && r.top > 190) ? 'auto' : 'calc(100% + 4px)';
    list.style.bottom = (below < 190 && r.top > 190) ? 'calc(100% + 4px)' : 'auto';
    list.hidden=false;
  };
  const close=()=>{ list.hidden=true; active=-1; };
  const pick=(n)=>{ el.value=fmtSize(n); close(); };
  el.addEventListener('focus', ()=>{ open(); showHint(); });
  el.addEventListener('click', open);
  el.addEventListener('input', ()=>{ active=-1; showHint(); paint(el.value); list.hidden=false; });
  el.addEventListener('keydown', e=>{
    if(e.key==='ArrowDown'||e.key==='ArrowUp'){ if(list.hidden) open(); const c=list.querySelectorAll('[data-n]').length; if(!c) return;
      active=(active + (e.key==='ArrowDown'?1:-1) + c) % c; paint(el.value); e.preventDefault(); }
    else if(e.key==='Enter'){ e.preventDefault(); if(!list.hidden && items[active]!==undefined) pick(items[active]);
      else { const n=parseSize(el.value,0); if(n) el.value=fmtSize(n); } close(); el.blur(); }
    else if(e.key==='Escape'){ close(); }
  });
  el.addEventListener('blur', ()=>{ setTimeout(()=>{ close(); const n=parseSize(el.value,0); if(n){ el.value=fmtSize(n); } showHint(); },120); });
}

function ctxText(n){ if(!n) return '—'; const k=Number(n)/1024; return (k>=100?Math.round(k):k.toFixed(1).replace(/\.0$/,''))+'k'; }

async function j(url, opt){ const r=await fetch(API+url, opt); return r.json(); }

let DL_TIMER=null;
let DL_BOUND=false;
function dlBindHead(){
  if(DL_BOUND) return; DL_BOUND=true;
  const head=document.querySelector('#dlHead'), list=document.querySelector('#dlList'), chev=document.querySelector('#dlChev');
  if(!head) return;
  const apply=()=>{ if(list) list.classList.toggle('collapsed', DL_COLLAPSED); if(chev) chev.classList.toggle('closed', DL_COLLAPSED); };
  apply();
  head.onclick=()=>{ DL_COLLAPSED=!DL_COLLAPSED; try{ localStorage.setItem('moe.dlCollapsed', DL_COLLAPSED?'1':'0'); }catch(e){} apply(); };
  const op=document.querySelector('#dlOpen'); if(op) op.onclick=openDownloads;
}
async function moveDialog(path, label){
  let d={}; try{ d=await j('/api/storage'); }catch(e){}
  const cs=(d.candidates||[]).filter(c=>!(path||'').startsWith(c.mount));
  openSheet(`<h3>迁移文件</h3><div class="sub">${esc(label||path)}</div>
    <div class="mut" style="margin:8px 0;font-family:var(--mono);font-size:11px;word-break:break-all">${esc(path)}</div>
    <div class="sub" style="margin:10px 0 6px">搬到：</div>
    ${cs.length? cs.map(c=>`<div class="kv store-row"><b>${esc(c.mount)}</b>
      <span class="mut">${esc(c.device)} · ${(c.free/1073741824).toFixed(0)} GiB 可用</span>
      <button class="btn sm" data-mv="${esc(c.path)}">搬到这里</button></div>`).join('') : '<div class="mut">没有其它可用磁盘</div>'}
    <div style="margin-top:14px"><button class="btn" onclick="closeSheet()">取消</button></div>
    <div class="mut" id="mv_msg" style="margin-top:8px"></div>`, 560);
  const box=document.querySelector('#sheet');
  box.querySelectorAll('[data-mv]').forEach(b=>b.onclick=async()=>{
    b.disabled=true; b.textContent='迁移中…';
    const r=await j('/api/storage/move',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({path, to:b.dataset.mv})});
    const m=document.querySelector('#mv_msg'); if(m) m.textContent=r.say||'';
    if(r.ok) toast('已开始后台迁移，完成后实例路径需手动更新', 'ok');
  });
}

function dlDelete(id, name){
  openSheet(`<h3>移除下载记录</h3>
    <div class="sub">${esc(name)}</div>
    <label style="display:flex;gap:9px;align-items:center;margin-top:12px;font-size:13px">
      <input type="checkbox" id="dl_purge"><span>同时删除本地文件（未完成的分片也会删掉，不可恢复）</span></label>
    <div style="margin-top:14px;display:flex;gap:8px">
      <button class="btn dan" id="dl_del_go">移除</button>
      <button class="btn" onclick="closeSheet()">取消</button></div>
    <div class="mut" id="dl_del_msg" style="margin-top:8px"></div>`, 520);
  const go=document.querySelector('#dl_del_go');
  if(go) go.onclick=async()=>{
    const purge=document.querySelector('#dl_purge').checked;
    go.disabled=true; go.textContent='处理中…';
    const r=await j('/api/downloads/'+encodeURIComponent(id)+(purge?'?purge=1':''),{method:'DELETE'});
    const m=document.querySelector('#dl_del_msg');
    if(m) m.textContent = r.ok? (purge? '已移除并删除文件':'已移除记录（文件保留）') : (r.say||'失败');
    if(r.ok) setTimeout(()=>{ closeSheet(); dlPoll(true); }, 600);
    go.disabled=false; go.textContent='移除';
  };
}

function openDownloads(){
  openSheet(`<div style="display:flex;align-items:baseline;gap:10px"><h3 style="margin:0">下载</h3><span class="sub" style="margin:0" id="dlw_meta">多连接 · 断点续传</span></div>
    <div style="display:flex;align-items:center;gap:8px;margin:14px 0 12px;padding:10px 12px;border:1px solid var(--line);border-radius:10px;background:rgba(255,255,255,.02)">
      <span class="mut" style="font-size:11px">存放位置</span>
      <b class="mono" id="dlw_path" style="font-size:11px;flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">…</b>
      <button class="btn sm" id="dlw_open">打开</button>
      <button class="btn sm" id="dlw_change">更改</button>
    </div>
    <div id="dl_modal_list" style="max-height:56vh;overflow:auto"></div>
    <div style="display:flex;gap:8px;margin-top:14px;align-items:center">
      <button class="btn sm" id="dlw_set">设置</button>
      <button class="btn sm" id="dlw_files">实例文件</button>
      <span style="flex:1"></span>
      <button class="btn" onclick="closeSheet()">关闭</button></div>`, 1100);
  const sh=document.querySelector('#modal .sheet'); if(sh) sh.classList.add('dl-sheet');
  const setPath=async()=>{ try{ const d=await j('/api/storage'); window.__STORE=d; const p=document.querySelector('#dlw_path'); if(p) p.textContent=d.models_dir||'—'; }catch(e){} };
  setPath();
  const paint=async()=>{
    const d=await j('/api/downloads'); const jobs=(d.jobs||[]);
    const box=document.querySelector('#dl_modal_list'); if(!box) return;
    if(!jobs.length){ box.innerHTML='<div class="empty-inline">暂无下载任务</div>'; return; }
    box.innerHTML=jobs.map(j=>{
      const pct=j.total?Math.round(j.done*100/j.total):(j.state==='done'?100:0);
      const zh = j.state==='running'?'下载中':j.state==='paused'?'已暂停':j.state==='done'?'完成':j.state==='cancelled'?'已取消':'失败';
      return `<div class="dl-item" style="border-bottom:1px solid var(--line-soft)">
        <div class="dl-top"><span class="dl-name" title="${esc(j.name)}">${esc(j.name)}</span>
          <span class="dl-meta">${zh}</span></div>
        <div class="dl-bar"><i style="width:${pct}%"></i></div>
        <div class="dl-meta">${j.total?`${pct}% · ${(j.done/1073741824).toFixed(2)}/${(j.total/1073741824).toFixed(2)} GiB`:`已下 ${(j.done/1073741824).toFixed(2)} GiB（大小未知）`}
          ${j.speed_bps?(' · '+(j.speed_bps/1048576).toFixed(1)+' MiB/s'):''}
          ${j.eta_s>1?(' · 剩 '+(j.eta_s<60?Math.round(j.eta_s)+' 秒':Math.round(j.eta_s/60)+' 分钟')):''} ${j.mirror?(' · '+esc(j.mirror)):''}
          ${j.state==='failed'?(' · '+esc(j.say||'')):''}</div>
        <div class="dl-acts">
          ${j.state==='running'?`<button data-mp="${esc(j.id)}">暂停</button>`:''}
          ${(j.state==='paused'||j.state==='failed')?`<button data-mr="${esc(j.id)}">${j.state==='failed'?'重试续传':'继续'}</button>`:''}
          ${(j.state==='running'||j.state==='paused')?`<button data-mc="${esc(j.id)}">取消</button>`:''}
          ${j.state==='done'?`<button data-mj="${esc(j.name)}">迁移</button>`:''}
          ${j.state!=='running'?`<button data-md="${esc(j.id)}" data-mn="${esc(j.name)}">移除</button>`:''}
        </div></div>`;
    }).join('');
    box.querySelectorAll('[data-mp]').forEach(b=>b.onclick=()=>j('/api/downloads/pause',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.mp})}).then(paint));
    box.querySelectorAll('[data-mr]').forEach(b=>b.onclick=()=>j('/api/downloads/resume',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.mr})}).then(paint));
    box.querySelectorAll('[data-mj]').forEach(b=>b.onclick=()=>{ const job=jobs.find(x=>x.name===b.dataset.mj); moveDialog(job?.path||'', b.dataset.mj); });
    box.querySelectorAll('[data-md]').forEach(b=>b.onclick=()=>dlDelete(b.dataset.md, b.dataset.mn));
    box.querySelectorAll('[data-mc]').forEach(b=>b.onclick=()=>j('/api/downloads/cancel',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.mc})}).then(paint));
  };
  paint();
  const iv=setInterval(paint, 1500);
  const mo=new MutationObserver(()=>{ if(!document.querySelector('#modal').classList.contains('open')){ clearInterval(iv); mo.disconnect(); } });
  mo.observe(document.querySelector('#modal'),{attributes:true,attributeFilter:['class']});
  const op=document.querySelector('#dlw_open'); if(op) op.onclick=()=>{ const p=document.querySelector('#dlw_path').textContent; if(p&&p!=='…') fetch('/api/open?path='+encodeURIComponent(p)).catch(()=>{}); };
  const ch=document.querySelector('#dlw_change'); if(ch) ch.onclick=dlsChange;
  const st=document.querySelector('#dlw_set'); if(st) st.onclick=dlsSettings;
  const fi=document.querySelector('#dlw_files'); if(fi) fi.onclick=dlsFiles;
}
function dlRender(jobs){
  const box=document.querySelector('#dlList'); if(!box) return;
  const cnt=document.querySelector('#dlCount'); if(cnt) cnt.textContent=String(jobs.length);
  if(!jobs.length){ box.innerHTML='<div class="ws-empty">暂无下载任务</div>'; return; }
  box.innerHTML=jobs.map(j=>{
    const pct = j.total? Math.round(j.done*100/j.total) : (j.state==='done'?100:0);
    const sp = j.speed_bps? (j.speed_bps/1048576).toFixed(1)+' MiB/s':'';
    const gb = j.total? (j.total/1073741824).toFixed(2)+' GiB':(j.done/1073741824).toFixed(2)+' GiB';
    const runMeta = j.total
      ? `${pct}% · ${sp||'连接中'} · ${(j.done/1073741824).toFixed(2)}/${gb}${j.eta_s>2?` · 剩 ${j.eta_s<60?Math.round(j.eta_s)+' 秒':Math.round(j.eta_s/60)+' 分钟'}`:''}`
      : `${sp||'连接中'} · 已下 ${gb}（大小未知）`;
    const short = j.name.length>26? j.name.slice(0,24)+'…' : j.name;
    return `<div class="dl-item">
      <div class="dl-top"><span class="dl-name" title="${esc(j.name)}">${esc(short)}</span>
        ${j.state==='running'?`<button class="dl-x" data-cancel="${esc(j.id)}" title="取消">✕</button>`:''}</div>
      <div class="dl-bar"><i style="width:${pct}%"></i></div>
      <div class="dl-meta">${j.state==='running'?runMeta:j.state==='paused'?`已暂停 · ${j.total?pct+'%':''}`:j.state==='done'?'✓ 完成':(j.state==='cancelled'?'已取消':`失败 · ${esc(j.say||'')}`)}</div>
      <div class="dl-acts">
        ${j.state==='running'?`<button data-pause="${esc(j.id)}">暂停</button>`:''}
        ${(j.state==='paused'||j.state==='failed')?`<button data-resume="${esc(j.id)}">${j.state==='failed'?'重试续传':'继续'}</button>`:''}
        ${(j.state==='running'||j.state==='paused')?`<button data-cancel="${esc(j.id)}">取消</button>`:''}
        ${j.state==='done'&&j.path?`<button data-dir="${esc(j.path)}">目录</button>`:''}
        ${j.state==='done'?`<button data-move="${esc(j.name)}">迁移</button>`:''}
        ${j.state!=='running'?`<button data-del="${esc(j.id)}" data-name="${esc(j.name)}">移除</button>`:''}
      </div></div>`;
  }).join('');
  box.querySelectorAll('[data-pause]').forEach(b=>b.onclick=()=>j('/api/downloads/pause',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.pause})}).then(()=>dlPoll(true)));
  box.querySelectorAll('[data-resume]').forEach(b=>b.onclick=()=>j('/api/downloads/resume',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.resume})}).then(()=>dlPoll(true)));
  box.querySelectorAll('[data-move]').forEach(b=>b.onclick=()=>{ b.disabled=true; moveDialog(jobs.find(x=>x.name===b.dataset.move)?.path||'', b.dataset.move); });
  box.querySelectorAll('[data-del]').forEach(b=>b.onclick=()=>dlDelete(b.dataset.del, b.dataset.name));
  box.querySelectorAll('[data-dir]').forEach(b=>b.onclick=()=>{ const p=b.dataset.dir; j('/api/open?path='+encodeURIComponent(p.slice(0,p.lastIndexOf('/')))).catch(()=>{}); });
  box.querySelectorAll('[data-cancel]').forEach(b=>b.onclick=async()=>{
    await j('/api/downloads/cancel',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.cancel})});
    dlPoll(true);
  });
}
async function dlPoll(force){
  dlBindHead();
  try{
    const d=await j('/api/downloads');
    const jobs=(d.jobs||[]).sort((a,b)=>(b.state==='running')-(a.state==='running'));
    dlRender(jobs);
    const running=jobs.some(x=>x.state==='running');
    if(running && !DL_TIMER) DL_TIMER=setTimeout(()=>{ DL_TIMER=null; dlPoll(); }, 2000);
  }catch(e){}
}

async function loadSessions(){
  try{
    const d = await j('/api/sessions');
    SESS.list = (d.sessions||[]).filter(x=>!(x.model||'').startsWith('team:'));
    SESS.ws = [...new Set(SESS.list.map(x=>x.workspace||'默认工作区'))];
    renderSessions();
  }catch(e){}
}

function fmtAgo(ts){
  if(!ts) return '';
  const dt = Date.now()/1000 - ts;
  if(dt < 60) return '刚刚';
  if(dt < 3600) return Math.floor(dt/60)+' 分钟';
  if(dt < 86400) return Math.floor(dt/3600)+' 小时';
  if(dt < 86400*7) return Math.floor(dt/86400)+' 天';
  return new Date(ts*1000).toLocaleDateString('zh-CN');
}

function renderSessions(){
  const box = document.querySelector('#wsList'); if(!box) return;
  const _sig=(rows)=>rows.map(s=>s.id+'|'+s.updated+'|'+s.title).join(',')+'#'+SESS.active+JSON.stringify(SESS.open)+'#'+SESS.q;
  const q = SESS.q.trim().toLowerCase();
  let rows = SESS.list.filter(s=>SESS.showArchived?!!s.archived:!s.archived);
  if(q) rows = rows.filter(s => (s.title||'').toLowerCase().includes(q) || (s.preview||'').toLowerCase().includes(q));
  if(SESS.sort === 'title') rows.sort((a,b)=>(a.title||'').localeCompare(b.title||'','zh-CN'));
  else rows.sort((a,b)=>b.updated-a.updated);
  const groups = {};
  rows.forEach(s => { (groups[s.workspace||'默认工作区'] = groups[s.workspace||'默认工作区']||[]).push(s); });
  const names = Object.keys(groups).sort();
  const sig=_sig(rows)+'#'+names.join(',');
  if(box.dataset.sig===sig){ box.querySelectorAll('[data-sid]').forEach(b=>b.classList.toggle('on',b.dataset.sid===SESS.active)); return; }
  box.dataset.sig=sig;
  if(!names.length){ box.innerHTML = `<div class="ws-empty">${q?'没有匹配的会话':'还没有会话，说一句就自动建一条'}</div>`; return; }
  box.innerHTML = names.map(ws=>{
    const open = SESS.open[ws] !== false;
    const items = groups[ws].map(s=>{
      const on = s.id===SESS.active;
      return `<button class="ws-item${on?' on':''}" data-sid="${esc(s.id)}" data-menu="${esc(s.id)}" title="${esc(s.title||'新会话')}">
        <span class="ws-t">${esc(s.title||'新会话')}</span>
        <span class="ws-time">${fmtAgo(s.updated)}</span></button>`;
    }).join('');
    return `<div class="ws-group"><button class="ws-head" type="button" data-ws="${esc(ws)}">
        <span class="ws-lead"><svg class="ic fold-ic"><use href="#i-folder"/></svg><svg class="ic chev${open?'':' closed'}"><use href="#i-chevron-down"/></svg></span>
        <span class="ws-name">${esc(ws)}</span></button>
      <div class="ws-items" ${open?'':'hidden'}>${items}</div></div>`;
  }).join('');

  box.onclick=(e)=>{
    const h=e.target.closest('[data-ws]'); if(!h) return;
    const ws=h.dataset.ws; SESS.open[ws] = SESS.open[ws]===false; renderSessions();
  };
  box.querySelectorAll('[data-sid]').forEach(b=>{
    b.onclick=()=>{ SESS.active=b.dataset.sid; renderSessions(); openSession(b.dataset.sid); };
    let t=null;
    b.addEventListener('contextmenu', e=>{ e.preventDefault(); sessionMenu(b.dataset.sid); });
    b.addEventListener('pointerdown', ()=>{ t=setTimeout(()=>sessionMenu(b.dataset.sid), 600); });
    ['pointerup','pointerleave'].forEach(ev=>b.addEventListener(ev, ()=>clearTimeout(t)));
  });
}

async function openSession(id){
  if(busy){ toast('当前回复还没结束，等它完成再切换，避免消息被覆盖','warn'); return; }
  const seq = (SESS.seq = (SESS.seq||0) + 1);
  const d = await j('/api/sessions/'+encodeURIComponent(id));
  if(seq !== SESS.seq) return;
  if(!d.ok){ toast(d.say||'打不开','err'); return; }
  SESS.active = id;
  CHAT = (d.session.messages||[]).filter(m=>m.role==='user'||m.role==='assistant');
  if(d.session.model) CUR = d.session.model;
  setView('chat', document.querySelector('#nav button[data-v="chat"]'));
  renderChat(); renderSessions();
  $('#view').scrollTop = $('#view').scrollHeight;
}

async function newSession(){
  const d = await j('/api/sessions',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({title:'新会话', workspace:'默认工作区', model:CUR||''})});
  if(!d.ok){ toast('新建失败','err'); return; }
  SESS.active = d.session.id; CHAT = [];
  await loadSessions();
  setView('chat', document.querySelector('#nav button[data-v="chat"]'));
  renderChat();
}

function sessionMenu(id){
  const s = SESS.list.find(x=>x.id===id); if(!s) return;
  openSheet(`<h3>${esc(s.title||'新会话')}</h3>
    <div class="sub">${esc(s.workspace||'默认工作区')} · ${s.count} 条 · 更新于 ${new Date((s.updated||0)*1000).toLocaleString('zh-CN')}</div>
    <label class="pf" style="margin-top:12px"><span>标题</span><input id="sn_title" value="${esc(s.title||'')}"></label>
    <label class="pf" style="margin-top:8px"><span>工作区</span><input id="sn_ws" value="${esc(s.workspace||'默认工作区')}"></label>
    <div style="display:flex;gap:8px;margin-top:14px;flex-wrap:wrap">
      <button class="btn pri" id="sn_save">保存</button>
      <button class="btn" id="sn_open">打开</button>
      <button class="btn" id="sn_arc">${s.archived?'取消归档':'归档'}</button>
      <button class="btn dan" id="sn_del">删除</button>
      <button class="btn ghost" onclick="closeSheet()">取消</button></div>`);
  $('#sn_save').onclick=async()=>{
    await j('/api/sessions/'+encodeURIComponent(id),{method:'PATCH',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({title:$('#sn_title').value.trim()||'新会话', workspace:$('#sn_ws').value.trim()||'默认工作区'})});
    closeSheet(); await loadSessions();
  };
  $('#sn_open').onclick=()=>{ closeSheet(); openSession(id); };
  $('#sn_arc').onclick=async()=>{ await j('/api/sessions/'+encodeURIComponent(id),{method:'PATCH',headers:{'Content-Type':'application/json'},body:JSON.stringify({archived:!s.archived})}); closeSheet(); await loadSessions(); };
  $('#sn_del').onclick=async()=>{
    await j('/api/sessions/'+encodeURIComponent(id),{method:'DELETE'});
    if(SESS.active===id){ SESS.active=null; CHAT=[]; renderChat(); }
    closeSheet(); await loadSessions();
  };
}

async function persistSession(msgs, sid){
  sid = sid || SESS.active; if(!sid) return;
  msgs = msgs || CHAT;
  const first = msgs.find(m=>m.role==='user');
  const title = (first?.content||'新会话').slice(0,24).replace(/\n/g,' ');
  const meta = SESS.list.find(s=>s.id===sid);
  await j('/api/sessions/'+encodeURIComponent(sid),{method:'PATCH',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({messages:msgs, title: (meta?.title==='新会话'||!meta) ? title : undefined, model: CUR||''})}).catch(()=>{});
  loadSessions();
}

async function loadInstances(){
  try{
    const i = await j('/api/instances');
    INST = i.instances||[];
    const keep = CUR && (String(CUR).startsWith('team:') || String(CUR).startsWith('cloud:'));
    if(!keep && !INST.find(x=>x.id===CUR) && INST.length) CUR = (INST.find(x=>x.alive)||INST[0]).id;
    const on=INST.filter(x=>x.alive).length;
    const txt=`守护进程就绪 · ${on} 个实例运行`;
    $('#status').textContent=txt; $('#statusChip').title=txt;
    $('#dot').className='dot ok';
    $('#instCount').textContent=INST.length;
    renderInst();
    if(VIEW==='system') renderSpeedCards();
    if(!PANEL.id) renderRight();
  }catch(err){
    $('#status').textContent='守护进程未启动';
    $('#statusChip').title='守护进程未启动：检查 :8788 是否在运行';
    $('#dot').className='dot err';
  }
}
async function loadEngines(){
  try{
    const e = await j('/api/engines'); ENG = e.engines||[];
    const on=INST.filter(x=>x.alive).length;
    const txt=`守护进程就绪 · ${on} 个实例运行`;
    $('#status').textContent=txt; $('#statusChip').title=txt;
    const expanded=document.querySelector('.eng-assets[style*="block"]');
    if(VIEW==='engines' && !expanded) renderEngines();
  }catch(err){}
}
async function openTuneReportSettings(){
  const r=await j('/api/tuning/settings').catch(()=>({cfg:{}}));
  const c=r.cfg||{};
  openSheet(`<h3>调优报告</h3>
    <div class="sub">深度调优完成后会生成一份匿名报告：系统配置、模型名/大小/类别、引擎与加速方式、上下文/视觉、最终参数和测速结果。不包含用户名、路径、主机名等个人信息。</div>
    <label style="display:flex;gap:9px;align-items:center;margin-top:12px;font-size:13px">
      <input type="checkbox" id="tr_up" ${c.upload_reports?'checked':''}>
      <span>匿名上传报告（默认关闭；关闭后只保存在本机 tuning/ 目录）</span></label>
    <label class="field" style="margin-top:10px"><span>上传地址（可选，留空则不上传）</span>
      <input id="tr_ep" value="${esc(c.endpoint||'')}" placeholder="https://your-collector.example/report"></label>
    <div class="sheet-foot"><button class="btn pri" id="tr_save">保存</button><button class="btn" onclick="closeSheet()">取消</button></div>`, 560);
  const sv=document.querySelector('#tr_save');
  if(sv) sv.onclick=async()=>{
    const rr=await j('/api/tuning/settings',{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({upload_reports:document.querySelector('#tr_up').checked, endpoint:document.querySelector('#tr_ep').value.trim()})});
    toast(rr.ok?'已保存':'保存失败', rr.ok?'ok':'err'); if(rr.ok) closeSheet();
  };
}
async function openAbout(){
  const d=await j('/api/version').catch(()=>null);
  const v=d||{version:'0.1.0',latest:'',update_available:false,can_update:false,release_url:'https://github.com/humbletime/MoeStrata/releases'};
  const tag=v.update_available?'<span class="tag warn">有新版本</span>':'<span class="tag ok">已是最新</span>';
  openSheet(`<h3>关于 MoeStrata</h3>
    <div class="sub">本地大模型部署器 · Agent 对话 · 推理引擎管理</div>
    <div class="kv" style="margin-top:10px"><b>当前版本</b><span>v${esc(v.version||'')}${v.commit?' · '+esc(v.commit):''}</span></div>
    <div class="kv"><b>Git 最新</b><span>${v.latest?'v'+esc(v.latest):'未获取到（网络/限流）'} ${tag}</span></div>
    ${v.repo?`<div class="kv"><b>源码目录</b><span class="mut" style="font-size:11px">${esc(v.repo)}</span></div>`:''}
    <div class="kv"><b>网关</b><span>127.0.0.1:8788/v1</span></div>
    ${v.notes?`<div class="mut" style="margin-top:8px;white-space:pre-wrap;max-height:160px;overflow:auto;font-size:11px">${esc(v.notes)}</div>`:''}
    <div style="display:flex;gap:8px;margin-top:12px;flex-wrap:wrap">
      <button class="btn sm" id="ab_check">检查更新</button>
      <button class="btn sm" id="ab_release">打开发布页</button>
      <button class="btn sm" id="ab_tune_report">调优报告设置</button>
      ${v.can_update?'<button class="btn sm pri" id="ab_update">更新本地源码</button>':''}
    </div>
    <div id="ab_log" class="mut" style="margin-top:8px;font-size:11px;white-space:pre-wrap"></div>
    <div class="sheet-foot"><button class="btn" onclick="closeSheet()">关闭</button></div>`,560);
  document.querySelector('#ab_check').onclick=()=>{ closeSheet(); openAbout(); };
  document.querySelector('#ab_release').onclick=()=>{ window.open(v.release_url||'https://github.com/humbletime/MoeStrata/releases','_blank'); };
  document.querySelector('#ab_tune_report').onclick=()=>{ closeSheet(); openTuneReportSettings(); };
  const up=document.querySelector('#ab_update');
  if(up) up.onclick=async()=>{
    up.disabled=true; const log=document.querySelector('#ab_log'); if(log) log.textContent='正在 git pull…';
    const r=await j('/api/version/update',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});
    if(log) log.textContent=(r.ok?'✓ ':'✕ ')+(r.say||'')+'\n'+(r.log||'');
    toast(r.ok?'源码已更新':'更新失败', r.ok?'ok':'err');
  };
}
async function loadAll(){
  loadSessions();
  dlPoll();
  await loadInstances();      // 首屏只等实例（毫秒级）
  try{ CLOUD=((await j('/api/cloud')).providers||[]); }catch(e){}
  loadTeams();
  loadEngines();              // 引擎版本并行拉，不挡首屏
}
let CLOUD=[];
function curInst(){
  if(CUR && String(CUR).startsWith('team:')){
    const t=TEAMS.find(x=>'team:'+x.id===CUR); if(t) return {id:CUR,name:t.name,engine:'team',alive:true,ctx:0};
    return {id:CUR,name:'AI 团队',engine:'team',alive:true,ctx:0};
  }
  if(CUR && CUR.startsWith('cloud:')){ const c=CLOUD.find(x=>'cloud:'+x.id===CUR);
    return c? {id:CUR,name:c.name||c.id,engine:'cloud',alive:true,url:c.base_url,ctx:0,model:c.model}:null; }
  return INST.find(x=>x.id===CUR);
}
function renderInst(){
  const list=$('#instList'); if(!list) return;
  const sig=INST.map(m=>`${m.id}|${m.alive}|${m.name}|${CUR===m.id}`).join(',');
  if(list.dataset.sig===sig){ list.querySelectorAll('.inst').forEach(el=>el.classList.toggle('on',el.dataset.id===CUR)); return; }
  list.dataset.sig=sig;
  list.innerHTML = INST.map(m=>`<div class="inst${m.id===CUR?' on':''}" data-id="${esc(m.id)}" title="${esc((m.name||m.id)+' · '+(m.engine||'—')+' · '+(m.url||''))}">
    <span class="dot ${m.alive?'on':'off'}"></span>
    <span class="inst-name">${esc(m.name||m.id)}</span>
    <span class="inst-state">${m.alive?'在线':'离线'}</span></div>`).join('')
    || '<div class="rail-empty">还没有登记实例</div>';
  list.querySelectorAll('.inst[data-id]').forEach(el=>el.onclick=()=>{
    const id=el.dataset.id;
    const openNow = $('#panel').classList.contains('open') && PANEL.id===id;
    CUR=id; renderInst(); updateTitlebar();
    if(openNow){ $('#panel').classList.remove('open'); PANEL.id=''; }
    else { openInstPanel(id); }
    if(VIEW==='chat' && !busy) renderChat();
  });
  const m=curInst();
  $('#instName').textContent = m? (m.name||m.id) : '未选实例';
  $('#instChip').title = m? (m.name||m.id) : '选择实例';
  const cd=$('#chipDot'); if(cd) cd.className='dot '+(m&&m.alive?'ok':'off');
  updateTitlebar();
}
function renderRight(){ /* 旧右侧栏已并入实例面板 */ }
function hidePanel(){ $('#panel').classList.remove('open'); PANEL.id=''; renderInst(); }

function kvOptions(engine, name){
  const e=String(engine||'').toLowerCase(), n=String(name||'').toLowerCase();
  if(e==='basalt'){
    if(n.includes('deepseek')) return ['fp8','fp16'];
    if(n.includes('inkling')) return ['fp16','fp8'];
    if(n.includes('qwen4')) return ['fp16','int8','q4_0','nvfp4','k8v4','k8v5'];
    if(n.includes('qwen3.8')||n.includes('flash-next')) return ['fp16','int8','q4_0','k8v4'];
    if(n.includes('27b')) return ['fp16','int8','nvfp4'];
    return ['fp16','int8','q4_0','nvfp4','k8v4','k8v5','fp8'];
  }
  if(e==='llamacpp'||e==='prism'||e==='ikllamacpp') return ['int8','q8_0','q4_0'];
  return ['int8','fp8','fp16','q4_0','q8_0','nvfp4','k8v4','k8v5'];
}
function openInstPanel(id){
  const m = INST.find(x=>x.id===id); if(!m) return;
  const h = m.health || {};
  $('#panelTitle').innerHTML = `<span class="dot ${m.alive?'on':'off'}"></span><span class="pt-1">${esc(m.name||id)}</span><span class="pt-2">${esc(id)}</span>`;
  const kv=(k,v)=>`<div class="kv"><b>${k}</b><span>${v}</span></div>`;
  const field=(label,id,val,type='number',extra='')=>`<label class="pf"><span>${label}</span>
      <input id="pf_${id}" type="${type}" value="${esc(String(val??''))}" ${extra}></label>`;
  const sel=(label,id,val,opts)=>`<label class="pf"><span>${label}</span>
      <select id="pf_${id}">${opts.map(o=>`<option value="${esc(o)}" ${String(val)===o?'selected':''}>${esc(o)}</option>`).join('')}</select></label>`;
  $('#panelBody').innerHTML = `
    <div class="panel-sec">运行</div>
    ${kv('状态', m.alive?'<span class="tag ok">在线</span>':'<span class="tag no">离线</span>')}
    ${kv('引擎', `<span class="mono">${esc(m.engine||'—')}</span>`)}
    ${kv('地址', `<span class="mono">${esc(m.url||'—')}</span>`)}
    <div class="panel-sec">参数（可自由改，保存后重启生效）
      <button class="btn sm" id="pf_auto" style="float:right;margin-top:-4px">按硬件预设</button></div>
    <div class="pf-grid">
      ${field('上下文','ctx',m.ctx?fmtSize(m.ctx):'','text','placeholder="64k / 65536" class="numk"')}
      ${field('最大输出','max_tokens',m.max_tokens?fmtSize(m.max_tokens):'','text','placeholder="8k / 8192" class="numk"')}
      ${sel('KV 量化','kv',m.kv||'int8',kvOptions(m.engine,m.name))}
      ${field('显卡','gpu',m.gpu||'gpu0','text','placeholder="gpu0 / dual / 0,1"')}
      ${sel('显卡模式','gpu_mode',m.gpu_mode||'peer',['peer','split','tensor'])}
      ${field('ncmoe（专家留内存层数，-1=自动）','ncmoe',m.ncmoe??-1,'number','min="-1"')}
      ${field('批大小 batch','batch',m.batch||1024,'number','min="1"')}
      ${field('微批 ubatch','ubatch',m.ubatch||256,'number','min="1"')}
      ${field('线程','threads',m.threads||0,'number','min="0"')}
      ${field('留内存 G','ram_keep_gib',m.ram_keep_gib||0,'number','min="0"')}
      ${field('常驻专家 G','resident_gib',m.resident_gib||0,'number','min="0"')}
      ${visionFields('pf_',m.vision||'off')}
      <label class="pf"><span>思考</span><label class="ck" style="height:34px;display:flex;align-items:center;gap:7px"><input type="checkbox" id="pf_thinking" ${m.thinking?'checked':''}><span>开启思考（模型先推理再回答）</span></label></label>
    </div>
    <div class="panel-acts" style="margin-top:10px">
      <button class="btn pri" data-p-save>保存</button>
      <button class="btn" data-p-saverestart>保存并重启</button></div>
    <div class="panel-sec">引擎回报</div>
    ${h.model?kv('模型名', `<span class="mono">${esc(h.model)}</span>`):''}
    ${h.max_context?kv('最大上下文', Number(h.max_context).toLocaleString('en-US')):''}
    ${h.images!==undefined?kv('视觉', h.images?'已开启':'关闭'):''}
    <div class="panel-sec">进程</div>
    <div class="panel-acts">
      <button class="btn" data-p-start>${icon('i-play')}拉起</button>
      <button class="btn" data-p-stop>${icon('i-stop')}停止</button>
      <button class="btn" data-p-detail>${icon('i-sliders')}详情 / 调参</button>
      <button class="btn ghost" data-p-close>收起</button></div>
    <p class="panel-note">MoeStrata 拉起的进程按 pid 管；systemd 托管的实例（如 basalt-qwen38-nvfp4.service）会改用 systemctl 停止/启动。</p>`;
  $('#panel').classList.add('open'); PANEL.id=id; renderInst();
  const body=$('#panelBody');

  const collect=()=>{
    const g=id=>{ const el=document.querySelector('#pf_'+id); return el? el.value : ''; };
    return {
      ctx:+g('ctx')||undefined, max_tokens:+g('max_tokens')||undefined,
      ctx: parseSize(g('ctx'), 0) || undefined,
      max_tokens: parseSize(g('max_tokens'), 0) || undefined,
      kv:g('kv'), gpu:g('gpu'), gpu_mode:g('gpu_mode')||'peer', ncmoe:+g('ncmoe'), batch:+g('batch')||undefined,
      ubatch:+g('ubatch')||undefined, threads:+g('threads'), ram_keep_gib:+g('ram_keep_gib'),
      resident_gib:+g('resident_gib'), vision:(document.querySelector('#pf_vision_on')?.checked? (document.querySelector('#pf_vision_dev')?.value||'dynamic'):'off'), thinking:!!document.querySelector('#pf_thinking')?.checked,
    };
  };
  const save=async(restart)=>{
    const r=await j('/api/instances/'+encodeURIComponent(id),{method:'PATCH',
      headers:{'Content-Type':'application/json'}, body:JSON.stringify(collect())});
    toast(r.say||(r.ok?'已保存':'保存失败'), r.ok===false?'err':'ok');
    if(!r.ok) return;
    if(restart){
      toast('停止中…');
      await j('/api/instances/'+encodeURIComponent(id)+'/stop',{method:'POST'});
      toast('重启中，等 /health…');
      const st=await j('/api/instances/'+encodeURIComponent(id)+'/start',{method:'POST'});
      toast(st.say || (st.ok?'已重启':'重启失败'), st.ok===false?'err':'ok');
    }
    await loadAll(); openInstPanel(id);
  };
  bindVision('pf_');
  body.querySelector('[data-p-save]').onclick=()=>save(false);
  body.querySelector('[data-p-saverestart]').onclick=()=>save(true);
  body.querySelector('[data-p-start]').onclick=()=>act(id,'start');
  body.querySelector('[data-p-stop]').onclick=()=>act(id,'stop');
  body.querySelector('[data-p-detail]').onclick=()=>openInstance(id);
  body.querySelector('[data-p-close]').onclick=hidePanel;
}

async function act(id,what){
  const label = what==='start'?'拉起':'停止';
  try{
    const r=await j(`/api/instances/${id}/${what}`,{method:'POST'});
    toast(r.say || (what==='start'?(r.pid?`已拉起 pid ${r.pid}`:'已拉起'):'已停止'), r.ok===false?'err':'ok');
  }catch(e){ toast(`${label}失败：${e.message}`,'err'); }
  loadAll();
}

function setView(v,btn){
  VIEW=v;
  document.querySelectorAll('#nav button').forEach(b=>b.classList.toggle('on', btn? b===btn : b.dataset.v===v));
  $('#composer').style.display = v==='chat'?'':'none';
  $('#view').scrollTop=0;
  updateTitlebar();
  if(v==='chat') renderChat();
  if(v==='models') renderModels();
  if(v==='engines') renderEngines();
  if(v==='convert') renderConvert();
  if(v==='market') renderMarket();
  if(v==='deploy') renderDeploy();
  if(v==='cloud') renderCloud();
  if(v==='downloads') renderDownloads();
  if(v==='teams') renderTeams();
  if(v==='collab') renderCollab();
  if(v==='system') renderSystem();
  if(v!=='system') clearTimeout(window.__sysT);
}
/* ---------- 对话 ---------- */
function renderChat(){
  const m=curInst();
  $('#view').innerHTML = '<div class="page chat-page"><div class="chat" id="chat"></div></div>';
  const box=$('#chat');
  if(!CHAT.length){
    const sugs=["解释 KV cache 量化的代价","帮我写一段 Rust 流式解析","32k 上下文下 16G 卡怎么调？"];
    box.innerHTML = `<div class="chat-hero">
      <div class="hero-mark">${icon('i-layers')}</div>
      <h1>开始一段对话</h1>
      <p>消息经本地网关直连引擎，SSE 流式返回。当前实例：<b>${m?esc(m.name||m.id):'未选择'}</b></p>
      <div class="sugs">${sugs.map(q=>`<button class="sug" data-q="${esc(q)}"><span>${esc(q)}</span>${icon('i-arrow-up')}</button>`).join('')}</div>
      <div class="hero-meta">${m?esc([m.engine||'',(m.ctx?ctxText(m.ctx)+' 上下文':'')].filter(Boolean).join(' · ')):'先在左侧选择一个实例'}</div>
    </div>`;
    box.querySelectorAll('[data-q]').forEach(b=>b.onclick=()=>{
      const inp=$('#input'); inp.value=b.dataset.q; inp.focus(); inp.dispatchEvent(new Event('input'));
    });
    return;
  }
  CHAT.forEach((msg,ci)=>{
    if(msg.role==='user') box.insertAdjacentHTML('beforeend',`<div class="msg u" data-ci="${ci}"><div class="bub">${esc(msg.content)}</div></div>`);
    else {
      const st = msg.stats;
      const foot = st? `<div class="msg-stats">
        <span title="首字延迟">首字 ${st.ttft.toFixed(2)} s</span>
        <span title="预填充（输入）速度">预填 ${st.pps>0?st.pps.toFixed(0):'—'} tok/s</span>
        <span title="解码（输出）速度">解码 ${st.tps>0?st.tps.toFixed(1):'—'} tok/s</span>
        <span title="输出 token 总数">输出 ${st.tokens} tok</span>
        ${st.prompt!=null?`<span title="输入 token">入 ${st.prompt} tok</span>`:''}
        ${st.hit!=null?`<span title="前缀缓存命中">缓存 ${st.hit.toFixed(0)}%</span>`:''}
        ${st.ctxpct!=null?`<span title="上下文占该实例窗口的比例">上下文 ${st.ctxpct.toFixed(1)}%</span>`:''}
      </div>` : '';
      const tools=(msg.tools||[]).map(t=>{
        const f=t.file||''; const ext=(f.split('.').pop()||'').toLowerCase();
        const img=['png','jpg','jpeg','webp','gif'].includes(ext);
        const vid=['mp4','webm','mov'].includes(ext);
        return `<div class="mut" style="font-size:11px;margin:2px 0">🔧 ${esc(t.summary||t.name||'工具调用')}</div>`+
          (f?`<div class="file-card">${img?`<img src="/api/file?path=${encodeURIComponent(f)}">`:vid?`<video src="/api/file?path=${encodeURIComponent(f)}" controls></video>`:''}
            <span class="fp">${esc(f)}</span>
            <button class="btn xs" onclick="j('/api/open?path='+encodeURIComponent('${esc(f)}'))">打开</button>
            <button class="btn xs" onclick="window.open(API+'/api/file?path='+encodeURIComponent('${esc(f)}'),'_blank')">预览</button></div>`:'');
      }).join('');
      const reason=msg.reasoning?`<details class="reason"><summary>推理过程</summary><pre>${esc(msg.reasoning)}</pre></details>`:'';
      box.insertAdjacentHTML('beforeend',`<div class="msg a" data-ci="${ci}"><div class="ai">${reason}${tools}${md(msg.content)}</div>${foot}</div>`);
    }
  });
  box.oncontextmenu=(e)=>{
    const el=e.target.closest('[data-ci]');
    chatCtxMenu(e, el?+el.dataset.ci:-1);
  };
  $('#view').scrollTop=$('#view').scrollHeight;
}
function chatCtxMenu(e,a){
  e.preventDefault();
  const old=document.querySelector('#chat_ctx'); if(old) old.remove();
  const d=document.createElement('div'); d.id='chat_ctx';
  d.style.cssText='position:fixed;z-index:10001;background:var(--bg-2,#222);border:1px solid var(--line,#444);border-radius:8px;padding:4px;min-width:150px;box-shadow:none';
  const item=(id,txt,color)=>`<div id="${id}" style="padding:7px 10px;font-size:12px;cursor:pointer;border-radius:6px;${color?'color:'+color:''}">${txt}</div>`;
  const isUser=a>=0&&a<CHAT.length&&CHAT[a].role==='user';
  d.innerHTML=(a>=0?item('cm_del','删除这条'):'')+(isUser?item('cm_rec','撤回（含后续回复）'):'')+item('cm_all','清空全部消息','#e06b6b');
  d.style.left=Math.min(e.clientX, window.innerWidth-170)+'px'; d.style.top=Math.min(e.clientY, window.innerHeight-150)+'px';
  document.body.appendChild(d);
  const close=()=>{ d.remove(); document.removeEventListener('click',close); };
  setTimeout(()=>document.addEventListener('click',close),0);
  const del=d.querySelector('#cm_del');
  if(del) del.onclick=()=>{ close(); CHAT.splice(a,1); renderChat(); persistSession(); };
  const rec=d.querySelector('#cm_rec');
  if(rec) rec.onclick=()=>{ close(); let end=a+1; while(end<CHAT.length&&CHAT[end].role!=='user') end++; const text=CHAT[a].content||''; CHAT.splice(a,end-a); const inp=$('#input'); if(inp){ inp.value=text; inp.focus(); inp.dispatchEvent(new Event('input')); } renderChat(); persistSession(); };
  d.querySelector('#cm_all').onclick=()=>{ close(); CHAT=[]; renderChat(); persistSession(); };
}
function md(t){
  let s=esc(t);
  s=s.replace(/```([\s\S]*?)```/g,(_,c)=>`<pre>${c.replace(/^\n/,'')}</pre>`);
  s=s.replace(/`([^`\n]+)`/g,'<code>$1</code>');
  return s;
}

/* ---------- 实例详情 / AI 调参顾问 ---------- */
const ADV = {open:false, target:"", msgs:[], busy:false, cloud:""};

function visionFields(prefix,val){
  const on = val && val!=='off';
  const dev = on ? val : 'dynamic';
  return `<label class="pf"><span>视觉</span><label class="ck" style="height:34px;display:flex;align-items:center;gap:7px"><input type="checkbox" id="${prefix}vision_on" ${on?'checked':''}><span>${on?'开启':'关闭'}</span></label></label>
  <label class="pf" id="${prefix}vision_dev_wrap" style="display:${on?'':'none'}"><span>视觉运行位置</span><select id="${prefix}vision_dev">
    <option value="dynamic" ${dev==='dynamic'?'selected':''}>自动（引擎决定）</option>
    <option value="cpu" ${dev==='cpu'?'selected':''}>CPU</option>
    <option value="gpu0" ${dev==='gpu0'?'selected':''}>GPU0</option>
    <option value="gpu1" ${dev==='gpu1'?'selected':''}>GPU1</option></select></label>`;
}
function bindVision(prefix){
  const on=document.querySelector('#'+prefix+'vision_on'), wrap=document.querySelector('#'+prefix+'vision_dev_wrap');
  if(!on||!wrap) return;
  on.onchange=()=>{ wrap.style.display=on.checked?'':'none'; const t=on.parentElement.querySelector('span'); if(t) t.textContent=on.checked?'开启':'关闭'; };
}
async function openInstance(id){
  ADV.target=id; ADV.msgs=[];
  openSheet(`<h3>实例参数 · ${esc(id)}</h3>
    <div class="sub">参数来自实例配置；建议先由规则引擎计算，再由 AI 顾问解释。</div>
    <div id="ins_body">${skeletonRows(7)}</div>
    <div class="sheet-foot"><button class="btn pri" id="ins_adv">${icon('i-spark')}AI 调参</button>
    <button class="btn" onclick="closeSheet()">关闭</button></div>`);
  let d={};
  try{ d=await j('/api/advisor/context?id='+encodeURIComponent(id)); }catch(e){ d={}; }
  const c=d.context||{}; const it=c.instance||{}; const facts=c.facts||{};
  const en=facts.engram||{};
  const gpu=facts.gpu||{}; const ram=facts.ram||{};
  const row=(k,v)=>`<div class="kv"><b>${k}</b><span>${v}</span></div>`;
  const vramRow=row('显存',`${gpu.vram_mib||0} MiB <span class="mut">（已用 ${gpu.used_mib||0}）</span>`);
  const ramRow=row('内存',`${ram.free_gib||0} / ${ram.total_gib||0} GiB 可用`);
  const sug=(c.suggest||[]).map(x=>`<div class="quant" data-k="${esc(x.key)}" data-v="${esc(x.value)}">
      <b>${esc(x.key)} = ${esc(x.value)}</b><span class="q-why">${esc(x.reason||'')}</span></div>`).join('');
  $('#ins_body').innerHTML = `
    <div class="grid-2">
      <div>${row('引擎',esc(it.engine||'—'))}${row('上下文',it.ctx??'—')}${row('KV 量化',esc(it.kv||'—'))}${row('ncmoe',it.ncmoe??'—')}${row('ubatch',it.ubatch??'—')}</div>
      <div>${row('线程',it.threads??'—')}${row('思考',it.thinking?'开':'关')}${row('视觉',esc(it.vision||'off'))}
        ${row('记忆表', en.present? `已内置 ${en.kind==='ple'?'PLE':(en.kind==='engram'?'Engram':'Engram/PLE')} · ${((en.bytes||0)/1073741824).toFixed(1)} GiB`
          : en.supported? '缺失（可补齐）' : '不支持')}${vramRow}${ramRow}</div>
    </div>
    <div class="panel-sec">参数（可改，保存后重启生效）
      <button class="btn sm" id="ins_expand" style="float:right;margin-top:-4px">展开 ▾</button></div>
    <div id="ins_params" hidden></div>
    <div class="panel-sec">规则引擎建议</div>
    <div class="quants">${sug||'<div class="empty-inline">当前没有可调项。</div>'}</div>
    <p class="panel-note">点一条 = 写入该实例配置（重启实例生效）。</p>`;
  // 展开参数表单（复刻右侧面板）
  const m0=INST.find(x=>x.id===id)||{};
  const f=(label,key,val,type,extra)=>`<label class="pf"><span>${label}</span><input id="ip_${key}" type="${type||'text'}" value="${esc(String(val??''))}" ${extra||''}></label>`;
  const sel=(label,key,val,opts)=>`<label class="pf"><span>${label}</span><select id="ip_${key}">${opts.map(o=>`<option value="${esc(o)}" ${String(val)===o?'selected':''}>${esc(o)}</option>`).join('')}</select></label>`;
  const box=document.querySelector('#ins_params');
  if(box){
    box.innerHTML=`<div class="pf-grid">
      ${f('上下文','ctx',m0.ctx?fmtSize(m0.ctx):'','text','placeholder="64k"')}
      ${f('最大输出','max_tokens',m0.max_tokens?fmtSize(m0.max_tokens):'','text','placeholder="8k"')}
      ${sel('KV 量化','kv',m0.kv||'int8',kvOptions(m0.engine,m0.name))}
      ${f('显卡','gpu',m0.gpu||'gpu0','text','placeholder="gpu0 / dual / 0,1"')}
      ${sel('显卡模式','gpu_mode',m0.gpu_mode||'peer',['peer','split','tensor'])}
      ${f('ncmoe','ncmoe',m0.ncmoe??-1,'number','min="-1"')}
      ${f('批大小 batch','batch',m0.batch||1024,'number','min="1"')}
      ${f('微批 ubatch','ubatch',m0.ubatch||256,'number','min="1"')}
      ${f('线程','threads',m0.threads||0,'number','min="0"')}
      ${f('留内存 G','ram_keep_gib',m0.ram_keep_gib||0,'number','min="0"')}
      ${f('常驻专家 G','resident_gib',m0.resident_gib||0,'number','min="0"')}
      ${visionFields('ip_',m0.vision||'off')}
      <label class="pf"><span>思考</span><label class="ck" style="height:34px;display:flex;align-items:center;gap:7px"><input type="checkbox" id="ip_thinking" ${m0.thinking?'checked':''}><span>开启思考（模型先推理再回答）</span></label></label>
      <label class="pf"><span>记忆表（Engram/PLE）</span><select id="ip_memory_table">
        <option value="auto" ${(m0.memory_table||'auto')==='auto'?'selected':''}>自动（有就用）</option>
        <option value="on" ${m0.memory_table==='on'?'selected':''}>必须启用（缺则阻止启动）</option>
        <option value="off" ${m0.memory_table==='off'?'selected':''}>不启用（不下载/不补齐）</option>
      </select></label>
    </div>
    <div class="mut" style="font-size:11px;margin-top:6px;line-height:1.6">记忆表是包内段：Qwen3.8 的 PLE 属架构必需项，引擎启动时总会读取；这里的开关只决定 MoeStrata 是否自动下载/合并补齐。</div>
    <div style="display:flex;gap:8px;margin-top:10px">
      <button class="btn sm" id="ip_auto">按硬件预设</button>
      <button class="btn sm pri" id="ip_save">保存</button>
      <button class="btn sm" id="ip_save_restart">保存并重启</button></div>`;
    bindSizeCombo(box.querySelector('#ip_ctx'), SIZE_CTX_PRESETS);
    bindSizeCombo(box.querySelector('#ip_max_tokens'), SIZE_OUT_PRESETS);
    const gg=k=>{ const el=box.querySelector('#ip_'+k); return el? el.value.trim():''; };
    const collect=()=>({ctx:parseSize(gg('ctx'),0)||undefined, max_tokens:parseSize(gg('max_tokens'),0)||undefined,
      kv:gg('kv'), gpu:gg('gpu'), gpu_mode:gg('gpu_mode')||'peer', ncmoe:+gg('ncmoe'), batch:+gg('batch')||undefined,
      ubatch:+gg('ubatch')||undefined, threads:+gg('threads')||undefined,
      ram_keep_gib:+gg('ram_keep_gib')||0, resident_gib:+gg('resident_gib')||0,
      vision:(document.querySelector('#ip_vision_on')?.checked? (document.querySelector('#ip_vision_dev')?.value||'dynamic'):'off'), thinking:!!document.querySelector('#ip_thinking')?.checked, memory_table:gg('memory_table')||'auto'});
    const doSave=async(restart)=>{
      const body={...collect()};
      const r=await j('/api/instances/'+encodeURIComponent(id),{method:'PATCH',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
      if(!r.ok){ toast(r.say||'保存失败','err'); return; }
      toast('已保存，重启实例后生效','ok');
      if(restart){
        try{ await j('/api/instances/'+encodeURIComponent(id)+'/stop',{method:'POST'}); }catch(e){}
        setTimeout(async()=>{ try{ await j('/api/instances/'+encodeURIComponent(id)+'/start',{method:'POST'}); toast('已重启','ok'); }catch(e){ toast('拉起失败','err'); } loadAll(); }, 800);
      } else loadAll();
    };
    bindVision('ip_');
    box.querySelector('#ip_save').onclick=()=>doSave(false);
    box.querySelector('#ip_save_restart').onclick=()=>doSave(true);
    box.querySelector('#ip_auto').onclick=async()=>{
      const r=await j('/api/guess/instance',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({model_file:m0.model||''})});
      if(!r.ok) return;
      const p=r.profile||{};
      const set=(k,v)=>{ const el=box.querySelector('#ip_'+k); if(el&&v!=null&&v!=='') el.value=v; };
      set('ctx', p.ctx? fmtSize(p.ctx):''); set('ncmoe',p.ncmoe); set('gpu',p.gpu); set('kv',p.kv); set('threads',p.threads);
      toast('已按硬件预设填好，保存后生效','ok');
    };
  }
  const ex=document.querySelector('#ins_expand');
  if(ex) ex.onclick=()=>{ const b=document.querySelector('#ins_params'); const on=b.hidden; b.hidden=!on; ex.textContent=on?'收起 ▴':'展开 ▾'; if(on){ b.scrollIntoView({block:'nearest'}); } };

  document.querySelectorAll('#ins_body .quant').forEach(el=>el.onclick=async()=>{
    const key=el.dataset.k, val=el.dataset.v;
    const cur=INST.find(x=>x.id===id)||{};
    const num=(key==='ncmoe'||key==='ubatch'||key==='threads');
    const patch={...cur,id,[key]: num?parseInt(val):(key==='thinking'? val==='true':val)};
    try{
      await j('/api/instances',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(patch)});
      el.style.opacity=.55; el.style.borderColor='var(--ok-line)';
      toast(`${key} = ${val} 已写入，重启实例后生效`,'ok');
    }catch(e){ toast('写入失败：'+e.message,'err'); }
  });
  $('#ins_adv').onclick=()=>advPanel(id);
}

function advMsg(text, who){
  return `<div class="msg${who==='u'?' u':''}"><div class="${who==='u'?'bub':'ai'}">${esc(text)}</div></div>`;
}

function advPanel(id){
  openSheet(`<h3>AI 调参顾问 · ${esc(id)}</h3>
    <div class="sub">和普通对话分开：这里只谈部署 / 参数；系统提示词是 MoeStrata 的优化指南，可以直接问「我该怎么调」。</div>
    <div id="adv_log" class="adv-log"></div>
    <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
      <input id="adv_in" placeholder="例如：32k 上下文下这卡怎么调？" style="flex:1;min-width:220px">
      <select id="adv_back" style="width:190px"><option value="">本机 · ${esc(id)}</option></select>
      <button class="btn pri" id="adv_send">发送</button></div>`);
  const log=$('#adv_log');
  const paint=()=>{
    log.innerHTML = ADV.msgs.map(m=>`<div class="msg${m.role==='user'?' u':''}"><div class="${m.role==='user'?'bub':'ai'}">${esc(m.content)}</div></div>`).join('') || '<div class="mut">先问一句，看看它怎么建议。</div>';
    log.scrollTop=log.scrollHeight;
  };
  paint();
  j('/api/cloud').then(d=>{ (d.providers||[]).forEach(c=>{
    const o=document.createElement('option'); o.value=c.id; o.textContent='云端 · '+(c.name||c.id); $('#adv_back').appendChild(o);
  }); }).catch(()=>{});
  const send=async()=>{
    const t=$('#adv_in').value.trim(); if(!t||ADV.busy) return;
    $('#adv_in').value=''; ADV.msgs.push({role:'user',content:t}); paint();
    ADV.busy=true; let acc='', think='';
    const holder=document.createElement('div');
    holder.innerHTML='<div class="thinking">顾问在算…</div>';
    log.appendChild(holder); log.scrollTop=log.scrollHeight;
    try{
      const cloudId=$('#adv_back').value;
      const r=await fetch(API+'/api/advisor/chat',{method:'POST',headers:{'Content-Type':'application/json'},
        body:JSON.stringify({target:id, cloud:cloudId, messages:ADV.msgs})});
      if(!r.ok) throw new Error('HTTP '+r.status+' '+(await r.text()).slice(0,160));
      const rd=r.body.getReader(), dec=new TextDecoder(); let buf='';
      while(true){ const {value,done}=await rd.read(); if(done) break;
        buf+=dec.decode(value,{stream:true});
        const parts=buf.split('\n\n'); buf=parts.pop()||'';
        for(const p of parts){
          const line=p.trim(); if(!line.startsWith('data:')) continue;
          const data=line.slice(5).trim(); if(!data||data==='[DONE]') continue;
          let jj; try{ jj=JSON.parse(data); }catch(e){ continue; }
          const dl=((jj.choices||[{}])[0].delta||{});
          if(dl.reasoning_content){ think+=dl.reasoning_content; holder.innerHTML=`<div class="thinking">思考中… ${esc(think.slice(-90))}</div>`; }
          if(dl.content){ acc+=dl.content; const stick=nearBottom(log); holder.innerHTML=`<div class="ai streaming">${esc(acc)}</div>`; if(stick) log.scrollTop=log.scrollHeight; }
        }
      }
    }catch(e){ acc+=(acc?'\n\n':'')+'⚠ '+e.message; }
    ADV.busy=false;
    if(!acc && think) acc='（模型只给了思考，没出正文）\n\n'+think;
    ADV.msgs.push({role:'assistant',content:acc||'（没有返回内容）'}); paint();
  };
  $('#adv_send').onclick=send;
  $('#adv_in').onkeydown=e=>{ if(e.key==='Enter') send(); };
}

/* ---------- 自检 ---------- */
async function _selftest(){
  const out=[];
  const dbg=(m)=>fetch('/api/debug?msg='+encodeURIComponent(m)).catch(()=>{});
  const t=async(name,fn)=>{ try{ await fn(); out.push('OK   '+name); }catch(e){ out.push('FAIL '+name+': '+e.message); dbg('FAIL '+name+' '+e.message); } };
  await t('renderSystem', ()=>renderSystem());
  await t('renderEngines', ()=>renderEngines());
  await t('openInstance', ()=>openInstance('bonsai25-27b'));
  await t('advPanel', ()=>{ closeSheet(); advPanel('bonsai25-27b'); });
  await t('renderMarket', ()=>renderMarket());
  await t('renderCloud', ()=>renderCloud());
  await t('renderModels', ()=>setView('models'));
  await t('renderDeploy', ()=>setView('deploy'));
  await t('openSettings', ()=>openSettings());
  closeSheet();
  const box=document.createElement('div');
  box.className='selftest';
  box.textContent='自检结果 · '+out.filter(x=>x.startsWith('OK')).length+'/'+out.length+'\n'+out.join('\n');
  document.body.appendChild(box);
  dbg('SELFTEST\n'+out.join('\n'));
}

/* ---------- 系统 ---------- */

async function renderDownloads(){
  $('#view').innerHTML=`<div class="page">${pageHead('下载','国内源优先 · 多连接 · 断点续传')}
    <div class="card dl-mini">
      <div class="dl-line"><span class="mut">存放位置</span><b class="mono" id="dls_cur">…</b>
        <button class="btn sm" id="dls_open">打开</button>
        <button class="btn sm" id="dls_change">更改</button>
        <button class="btn sm" id="dls_files">实例文件</button>
        <span style="flex:1"></span>
        <button class="btn sm" id="dls_set">设置</button></div>
      <div class="dl-sub" id="dls_meta"></div>
    </div>
    <div class="card" style="margin-top:12px"><div class="card-head"><h3>任务</h3>
      <div style="display:flex;gap:6px;align-items:center"><span class="tag" id="dls_cnt">—</span>
      <button class="btn sm" id="dls_refresh">刷新</button></div></div>
      <div id="dls_jobs">${skeletonRows(2)}</div></div>
  </div>`;
  dlsFill(); dlsJobs();
  const rf=document.querySelector('#dls_refresh'); if(rf) rf.onclick=()=>{ dlsFill(); dlsJobs(); };
  const op=document.querySelector('#dls_open'); if(op) op.onclick=()=>{ const p=document.querySelector('#dls_cur').textContent; if(p) fetch('/api/open?path='+encodeURIComponent(p)).catch(()=>{}); };
  const ch=document.querySelector('#dls_change'); if(ch) ch.onclick=dlsChange;
  const fi=document.querySelector('#dls_files'); if(fi) fi.onclick=dlsFiles;
  const st=document.querySelector('#dls_set'); if(st) st.onclick=dlsSettings;
}
async function dlsFill(){
  let d={}; try{ d=await j('/api/storage'); }catch(e){}
  window.__STORE=d;
  const cur=document.querySelector('#dls_cur'); if(cur) cur.textContent=d.models_dir||'—';
  const meta=document.querySelector('#dls_meta');
  const used=(d.instances||[]).reduce((a,x)=>a+(x.bytes||0),0);
  if(meta) meta.textContent = `下载目录 ${d.downloads_dir||''} · 已用 ${(used/1073741824).toFixed(1)} GiB`;
}
async function dlsChange(){
  let d=window.__STORE||{}; if(!d.candidates){ try{ d=await j('/api/storage'); }catch(e){} }
  const cs=d.candidates||[];
  openSheet(`<h3>更改存放位置</h3><div class="sub">下载的模型会落到所选目录下的 downloads/。</div>
    <div style="margin-top:10px">${cs.map(c=>`<div class="kv"><b>${esc(c.mount)} ${d.models_dir===c.path?'<span class="tag ok">当前</span>':''}</b>
      <span class="mut">${esc(c.device)} · ${c.nvme?'NVMe':(c.rotational?'HDD':'SSD')} · ${(c.free/1073741824).toFixed(0)} GiB 可用</span>
      <button class="btn sm" data-use="${esc(c.path)}">选择</button></div>`).join('')||'<div class="mut">没扫到磁盘</div>'}</div>
    <div style="display:flex;gap:8px;margin-top:12px"><input id="dc_path" placeholder="/data/models-moestrata" style="flex:1" value="${esc(d.models_dir||'')}">
      <button class="btn" id="dc_apply">用这个路径</button></div>`, 560);
  const use=async(p)=>{ const r=await j('/api/storage',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({models_dir:p})});
    toast(r.say||'',r.ok?'ok':'err'); if(r.ok){ closeSheet(); dlsFill(); } };
  document.querySelectorAll('[data-use]').forEach(b=>b.onclick=()=>use(b.dataset.use));
  const ap=document.querySelector('#dc_apply'); if(ap) ap.onclick=()=>{ const v=document.querySelector('#dc_path').value.trim(); if(v) use(v); };
}
async function dlsFiles(){
  let d=window.__STORE||{}; if(!d.instances){ try{ d=await j('/api/storage'); }catch(e){} }
  const rows=(d.instances||[]).map(x=>`<div class="kv"><b>${esc(x.name||x.id)}</b>
      <span class="mono" style="font-size:11px;word-break:break-all">${esc(x.path)}</span>
      <span class="mut">${(x.bytes/1073741824).toFixed(2)} GiB · ${esc(x.mount)}
        ${x.exists?`<button class="btn sm" data-mv="${esc(x.path)}" data-n="${esc(x.name||x.id)}">迁移</button>`:''}</span></div>`).join('');
  openSheet(`<h3>各实例的模型文件</h3><div class="sub">这里只是展示；迁移后记得在实例里改路径。</div>${rows||'<div class="mut">没有实例</div>'}`, 620);
  document.querySelectorAll('[data-mv]').forEach(b=>b.onclick=()=>moveDialog(b.dataset.mv, b.dataset.n));
}
async function dlsSettings(){
  const r=await j('/api/download/settings').catch(()=>({}));
  const c=(r&&r.cfg)||{};
  openSheet(`<h3>下载设置</h3>
    <div class="grid2" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:10px;margin-top:10px">
      <label class="field"><span>并发连接（最大 16）</span><input id="ds_conn" type="number" min="1" max="16" value="${c.threads||16}"></label>
      <label class="field"><span>分块大小（MiB）</span><input id="ds_chunk" type="number" min="1" max="64" value="${c.chunk_mb||16}"></label>
      <label class="field wide" style="display:flex;flex-direction:row;align-items:center;gap:8px">
        <input id="ds_auto" type="checkbox" ${c.auto!==false?'checked':''}> <span>自动测速选最快镜像</span></label>
      <label class="field wide"><span>代理（留空=直连；魔搭/hf-mirror 永远直连）</span><input id="ds_proxy" placeholder="http://127.0.0.1:7897" value="${esc(c.proxy||'')}"></label>
    </div>
    <div style="display:flex;gap:8px;margin-top:12px"><button class="btn pri" id="ds_save">保存</button>
      <button class="btn" onclick="closeSheet()">取消</button></div>`, 520);
  const sv=document.querySelector('#ds_save');
  if(sv) sv.onclick=async()=>{
    const body={threads:Number(document.querySelector('#ds_conn').value||16),
      chunk_mb:Number(document.querySelector('#ds_chunk').value||16),
      auto:document.querySelector('#ds_auto').checked,
      proxy:document.querySelector('#ds_proxy').value.trim()};
    const res=await j('/api/download/settings',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
    toast(res.ok?'已保存':'失败', res.ok?'ok':'err'); if(res.ok) closeSheet();
  };
}
async function dlsJobs(){
  const d=await j('/api/downloads'); const jobs=d.jobs||[];
  const cnt=document.querySelector('#dls_cnt'); if(cnt) cnt.textContent=jobs.length? jobs.length+' 个':'无';
  const box=document.querySelector('#dls_jobs'); if(!box) return;
  if(!jobs.length){ box.innerHTML='<div class="mut">还没有任务。去模型市场点「下载」。</div>'; return; }
  box.innerHTML=jobs.map(j=>{
    const pct=j.total?Math.round(j.done*100/j.total):(j.state==='done'?100:0);
    let host=''; try{ host=new URL(j.url).host; }catch(e){}
    const src = (j.mirror && j.mirror !== '直连') ? j.mirror
      : host.includes('hf-mirror') ? 'hf-mirror（国内镜像）'
      : host.includes('modelscope') ? '魔搭（国内镜像）'
      : host.includes('huggingface') ? 'HuggingFace'
      : '直连';
    return `<div class="dl-row">
      <div style="min-width:0">
        <div class="dl-nm" title="${esc(j.name)}">${esc(j.name)}</div>
        <div class="mut" style="font-size:10.5px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis" title="${esc(j.url||'')}">
          源：${esc(src)}${j.proxy?' · 代理':''} · <a href="${esc(j.url||'')}" target="_blank" rel="noreferrer" style="color:inherit;text-decoration:underline">${esc(j.url||'—')}</a>
        </div>
      </div>
      <div class="dl-pb"><i style="width:${pct}%"></i></div>
      <div class="dl-st">${j.total?`${pct}% · ${(j.done/1073741824).toFixed(2)}/${(j.total/1073741824).toFixed(2)} GiB`:`已下 ${(j.done/1073741824).toFixed(2)} GiB${j.state==='running'?'（大小未知）':''}`}
        ${j.speed_bps?(' · '+(j.speed_bps/1048576).toFixed(1)+' MiB/s'):''}
        ${j.state==='running'&&j.eta_s>1?(' · 剩 '+(j.eta_s<60?Math.round(j.eta_s)+' 秒':Math.round(j.eta_s/60)+' 分钟')):''}
        ${j.state==='done'?' · ✓ 完成':j.state==='cancelled'?' · 已取消':j.state==='paused'?' · 已暂停':j.state==='failed'?(' · 失败 · '+esc(j.say||'')):''}</div>
      <div class="dl-btns">
        ${j.state==='running'?`<button class="btn xs" data-p="${esc(j.id)}">暂停</button>`:''}
        ${j.state==='paused'?`<button class="btn xs" data-r="${esc(j.id)}">继续</button>`:''}
        ${j.engine==='models'&&(j.state==='running'||j.state==='paused')?`<button class="btn xs" data-sw="${esc(j.id)}" title="重新探测魔搭/hf-mirror 并切到更快的源">换源</button>`:''}
        ${(j.state==='running'||j.state==='paused')?`<button class="btn xs" data-c="${esc(j.id)}">取消</button>`:''}
        ${(()=>{ const dir=j.path? j.path.replace(/\/[^/]+$/,'') : (j.dest||'');
          return dir?`<button class="btn xs" data-opendir="${esc(dir)}">打开目录</button>`:''; })()}
        ${j.state==='done'?`<button class="btn xs" data-mv2="${esc(j.name)}">迁移</button>`:''}
        ${j.state!=='running'?`<button class="btn xs dan" data-d="${esc(j.id)}" data-n="${esc(j.name)}">移除</button>`:''}
      </div></div>`;
  }).join('');
  box.querySelectorAll('[data-p]').forEach(b=>b.onclick=()=>j('/api/downloads/pause',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.p})}).then(dlsJobs));
  box.querySelectorAll('[data-r]').forEach(b=>b.onclick=()=>j('/api/downloads/resume',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.r})}).then(dlsJobs));
  box.querySelectorAll('[data-c]').forEach(b=>b.onclick=()=>j('/api/downloads/cancel',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.c})}).then(dlsJobs));
  box.querySelectorAll('[data-sw]').forEach(b=>b.onclick=async()=>{
    b.disabled=true; b.textContent='换源中…';
    const r=await j('/api/downloads/switch_source',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.sw})}).catch(e=>({ok:false,say:e.message}));
    toast(r.say||(r.ok?'已切换':'切换失败'), r.ok?'ok':'err'); dlsJobs();
  });
  box.querySelectorAll('[data-mv2]').forEach(b=>b.onclick=()=>{ const job=jobs.find(x=>x.name===b.dataset.mv2); moveDialog(job?.path||'', b.dataset.mv2); });
  box.querySelectorAll('[data-d]').forEach(b=>b.onclick=()=>dlDelete(b.dataset.d, b.dataset.n));
  box.querySelectorAll('[data-opendir]').forEach(b=>b.onclick=()=>{
    j('/api/open?path='+encodeURIComponent(b.dataset.opendir)).then(d=>toast(d.ok?'已打开目录':'打开失败', d.ok?'ok':'err')).catch(e=>toast('打开失败：'+e.message,'err'));
  });
  if(jobs.some(x=>x.state==='running')) setTimeout(()=>{ if(document.querySelector('#dls_jobs')) dlsJobs(); }, 1500);
}
let SPD_LAST={};
function spdTargets(){
  const list=(INST||[]).filter(i=>i.alive);
  let order=[];
  try{ order=JSON.parse(localStorage.getItem('moe.spdOrder')||'[]'); }catch(e){}
  order=order.filter(id=>list.some(i=>i.id===id));
  list.forEach(i=>{ if(!order.includes(i.id)) order.push(i.id); });
  try{ localStorage.setItem('moe.spdOrder',JSON.stringify(order)); }catch(e){}
  // 先启动的排前面；拿不到进程启动时间的，回退到首次出现顺序
  list.sort((a,b)=>{
    const sa=Number(a.started||0), sb=Number(b.started||0);
    if(sa && sb && sa!==sb) return sa-sb;
    if(sa && !sb) return -1;
    if(!sa && sb) return 1;
    return order.indexOf(a.id)-order.indexOf(b.id);
  });
  return list;
}
function spdRing(k,label){
  return `<div class="ringbox"><svg viewBox="0 0 80 80" class="ring"><circle cx="40" cy="40" r="34" class="bg"/>
    <circle cx="40" cy="40" r="34" class="fg" data-ring="${k}" stroke-dasharray="213.6" stroke-dashoffset="213.6"/></svg>
    <div class="ringc"><b data-v="${k}">—</b><span>${label}</span></div></div>`;
}
function spdCard(inst){
  const id=inst? inst.id : '';
  const name=inst? (inst.name||inst.id) : '未选择实例';
  const eng=inst? (inst.engine||'') : '';
  const file=inst? (String(inst.model||'').split('/').pop()||'') : '';
  const c=SPD_LAST[id]||{};
  const txt=k=> c[k]? (k==='ttft'? Number(c[k]).toFixed(2) : (k==='pre'? Math.round(c[k]) : Number(c[k]).toFixed(1))) : '—';
  return `<div class="scard spd-card" data-pid="${esc(id)}" data-eng="${esc(eng)}">
    <div class="sc-head">模型速度 <span class="mut">最近一次</span></div>
    <div class="spd-name" data-k="model">${esc(name)}</div>
    <div class="spd-rings">
      <div class="spd-left"><span class="badge-ic" data-k="engic"></span><span class="badge-name" data-k="engname">${esc(eng||'引擎')}</span></div>
      <div class="spd-div"></div>
      ${spdRing('dec','解码 tok/s')}
      ${spdRing('pre','预填 tok/s')}
      ${spdRing('ttft','首字延迟 s')}
    </div>
    <div class="speed-note" data-k="note"><span class="mut">${esc(file||(inst?'等待生成':'未选择实例'))}</span></div>
  </div>`;
}
function renderSpeedCards(){
  const box=document.querySelector('#spdCards'); if(!box) return;
  const list=spdTargets();
  const sig=list.map(x=>x.id).join(',')||'none';
  if(box.dataset.sig===sig) return;
  box.dataset.sig=sig;
  box.innerHTML=list.length? list.map(spdCard).join('') : spdCard(null);
  box.querySelectorAll('.spd-card').forEach(card=>{
    const id=card.dataset.pid; if(!id) return;
    const inst=(INST||[]).find(x=>x.id===id)||{};
    const engName=(inst.engine||'').toLowerCase();
    const fam=(String(inst.model||inst.name||id||'').toLowerCase().match(/bonsai|qwen|deepseek|llama|gemma|inkling|glm|kimi|mistral|phi|yi|gigachat/)||[''])[0];
    const cands=['engines/'+engName+'.svg','engines/'+engName+'.png'];
    if(fam) cands.push('models/'+fam+'.svg','models/'+fam+'.png');
    cands.push('moestrata.png');
    const eic=card.querySelector('[data-k="engic"]');
    if(eic){
      let k=0;
      const tryNext=()=>{
        if(k>=cands.length){ eic.innerHTML=''; return; }
        const src=cands[k++]; const im=new Image();
        im.onload=()=>{ eic.innerHTML=`<img src="${src}" alt="${esc(engName)}">`; };
        im.onerror=tryNext; im.src=src;
      };
      tryNext();
    }
  });
}
function updateSpeedCards(d){
  const eng=d.engines||{};
  document.querySelectorAll('.spd-card').forEach(card=>{
    const id=card.dataset.pid; if(!id) return;
    const st=eng[id]; if(!st) return;
    const raw={dec:Number(st.decode_tps||0), pre:Number(st.prefill_tps||0), ttft:Number(st.ttft||0)};
    const prev=SPD_LAST[id]||{};
    const next={ dec: raw.dec>0?raw.dec:prev.dec, pre: raw.pre>0?raw.pre:prev.pre, ttft: raw.ttft>0?raw.ttft:prev.ttft };
    SPD_LAST[id]=next;
    const C=213.6, max={dec:300,pre:5000,ttft:10};
    const TIER=['#7c6cff','#4fd1ff','#3fd6a8','#e5b455','#e2686b'];
    ['dec','pre','ttft'].forEach(k=>{
      const v=next[k]||0;
      const b=card.querySelector(`[data-v="${k}"]`);
      if(b) b.textContent = v? (k==='ttft'? v.toFixed(2) : (k==='pre'? Math.round(v) : v.toFixed(1))) : '—';
      const ring=card.querySelector(`[data-ring="${k}"]`);
      if(ring){
        ring.setAttribute('stroke-dashoffset',(C*(1-Math.min(v/max[k],1))).toFixed(1));
        ring.style.stroke = k==='ttft' ? (v===0?'#3a3a46':(v<1?'#3fd6a8':v<3?'#4fd1ff':v<8?'#e5b455':'#e2686b')) : 'var(--ok)';
      }
    });
  });
}
async function refreshSysLive(){
  let d;
  try{ d=await j('/api/system/live'); }catch(e){ return; }
  const set=(id,txt)=>{ const el=document.querySelector('#'+id); if(el) el.textContent=txt; };
  const setW=(id,pct)=>{ const el=document.querySelector('#'+id); if(el) el.style.width=Math.max(0,Math.min(100,pct))+'%'; };
  const cu=d.cpu||{};
  set('cv_util', `${(cu.util||0).toFixed(1)}%`);
  set('cv_freq', cu.mhz? Math.round(cu.mhz)+' MHz':'—');
  setW('cpubar', cu.util||0);
  const grid=document.querySelector('#core_grid');
  if(grid){ const lit=Math.round((cu.util||0)/100*grid.children.length);
    [...grid.children].forEach((el,i)=>el.classList.toggle('on', i<lit)); }
  set('cv_load', `${(d.load?.['1m']||0).toFixed(2)} / ${(d.load?.['5m']||0).toFixed(2)} / ${(d.load?.['15m']||0).toFixed(2)}`);

  (d.gpu||[]).forEach((g,i)=>{
    setW(`gv${i}vramb`, g.vram_mib? g.used_mib/g.vram_mib*100 : 0);
    set(`gv${i}vram`, `${(g.used_mib/1024).toFixed(1)} / ${(g.vram_mib/1024).toFixed(0)} GiB`);
    set(`gv${i}util`, `${g.util_pct}%`);
    set(`gv${i}temp`, `${g.temp_c} °C`);
    set(`gv${i}pow`, g.power_w? g.power_w.toFixed(0)+' W':'—');
    set(`gv${i}clk`, g.clock_mhz? g.clock_mhz.toFixed(0)+' MHz':'—');
  });

  if(d.ram){
    const T=Math.max(d.ram.total_gib,1), u=d.ram.used_gib||0, c=d.ram.cached_gib||0;
    const su=document.querySelector('#mv_used'), sc=document.querySelector('#mv_cache');
    if(su) su.style.width=(u/T*100).toFixed(1)+'%';
    if(sc) sc.style.width=(c/T*100).toFixed(1)+'%';
    set('mv_u', u.toFixed(1)+' GiB');
    set('mv_c', c.toFixed(1)+' GiB');
    set('mv_a', (d.ram.avail_gib||0).toFixed(1)+' GiB');
    set('mv_pct', (u/T*100).toFixed(0)+'%（空闲 '+(d.ram.avail_gib||0).toFixed(1)+' GiB）');
  }
  if(d.swap){
    setW('mv_swapbar', d.swap.total_gib? d.swap.used_gib/d.swap.total_gib*100 : 0);
    set('mv_swap', `${d.swap.used_gib} / ${d.swap.total_gib} GiB`);
  }
  set('dk_free', d.models_disk? `${d.models_disk.avail_gb} GB 可用` : '—');

  renderSpeedCards();
  updateSpeedCards(d);
  const strip=document.querySelector('#sys_live_strip');
  if(strip) strip.textContent = '· 更新于 ' + new Date((d.ts||0)*1000).toLocaleTimeString('zh-CN',{hour12:false});
}
function scheduleSys(){
  clearTimeout(window.__sysT);
  if(VIEW!=='system' || localStorage.getItem('moe.sysLive')==='0') return;
  refreshSysLive();
  window.__sysT=setTimeout(()=>{ if(VIEW==='system') scheduleSys(); }, 3000);
}
function diskBrand(model){
  const raw=(model||'').trim();
  const m=raw.toUpperCase();
  if(!m) return '未知品牌';
  const wd=/^(WDC|WD)[\s_]/i.test(raw) || m.startsWith('WD');
  if(wd){
    if(m.includes('BLACK')) return '西部数据 · WD_BLACK';
    if(m.includes('GREEN')) return '西部数据 · 绿盘';
    if(m.includes('BLUE')) return '西部数据 · 蓝盘';
    if(/^WDC WD\d/.test(m)) return '西部数据 · 蓝盘';
    return '西部数据';
  }
  if(m.startsWith('ST') && /^ST\d/.test(m)) return '希捷';
  const pairs=[['SAMSUNG','三星'],['SEAGATE','希捷'],['KINGSTON','金士顿'],['CRUCIAL','英睿达'],['KIOXIA','铠侠'],
    ['TOSHIBA','东芝'],['SANDISK','闪迪'],['SK HYNIX','SK 海力士'],['HYNIX','SK 海力士'],['MICRON','美光'],
    ['INTEL','英特尔'],['LEXAR','雷克沙'],['ASGARD','阿斯加特'],['LENOVO','联想']];
  for(const [k,v] of pairs) if(m.includes(k)) return v;
  return raw.length>18? raw.slice(0,18)+'…' : raw;
  const map=[['WDC','西部数据'],['WD_','西部数据'],['WESTERN','西部数据'],['SEAGATE','希捷'],['ST','希捷'],
    ['SAMSUNG','三星'],['KINGSTON','金士顿'],['CRUCIAL','英睿达'],['KIOXIA','铠侠'],['TOSHIBA','东芝'],
    ['HINX','海力士'],['SANDISK','闪迪'],['INTEL','英特尔'],['MICRON','美光'],['LENOVO','联想'],['HP','惠普']];
  if(/^WD(\s|_|$)/.test(m) || m.startsWith('WD')) return '西部数据';
  for(const [k,v] of map){ if(k==='ST'){ if(/^ST\d/.test(m)) return v; continue; } if(m.includes(k)) return v; }
  return model||'未知品牌';
}
function diskType(kind){ return kind==='hdd'||kind==='rotational'? '机械硬盘（HDD）' : '固态硬盘（SSD）'; }
function spark(arr, w=120, h=28, max){
  const n=arr.length; if(!n) return '';
  const m=max||Math.max(...arr,1);
  return arr.map((v,i)=>`${(i? ' ':'')}${(i/(Math.max(n-1,1))*w).toFixed(1)},${(h - Math.min(v/m,1)*h).toFixed(1)}`).join('');
}
const SYS_HIST={gpu:[],load:[],mem:[]};

async function openDiagnostics(){
  const d=await j('/api/diagnostics').catch(()=>null);
  if(!d||!d.ok){ toast('诊断接口不可用','err'); return; }
  const data=d.data||{}; const errs=data.errors||[];
  const rows=errs.slice(-40).reverse().map(e=>`<div class="mut" style="font-size:11px;padding:3px 0;border-bottom:1px solid var(--line-soft)">
    <b>${esc(e.kind||'')}</b> · ${new Date((e.ts||0)*1000).toLocaleString('zh-CN')}<br><span style="color:var(--err)">${esc(e.msg||'')}</span></div>`).join('')||'<div class="mut">暂无错误记录</div>';
  openSheet(`<h3>诊断日志</h3>
    <div class="sub">版本 ${esc(data.version||'')} · ${esc(data.os||'')}/${esc(data.arch||'')} · 最近 ${errs.length} 条错误 · 调优报告 ${(data.tuning_reports||[]).length} 份</div>
    <div style="display:flex;gap:8px;margin-top:10px;flex-wrap:wrap">
      <button class="btn sm" id="diag_dl">导出 JSON</button>
      <input id="diag_ep" placeholder="收集端地址（可留空，仅本地）" style="flex:1;min-width:220px;height:28px;background:var(--bg-input);border:1px solid var(--line);border-radius:6px;color:var(--tx);padding:0 8px;font-size:12px">
      <button class="btn sm pri" id="diag_up">上传</button>
    </div>
    <div id="diag_log" style="max-height:420px;overflow:auto;margin-top:10px">${rows}</div>
    <div class="sheet-foot"><button class="btn" onclick="closeSheet()">关闭</button></div>`,760);
  document.querySelector('#diag_dl').onclick=()=>{ location.href='/api/diagnostics/export'; };
  document.querySelector('#diag_up').onclick=async()=>{
    const ep=(document.querySelector('#diag_ep').value||'').trim();
    const r=await j('/api/diagnostics/upload',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({endpoint:ep})});
    toast(r.ok?'诊断报告已上传':'上传失败：'+(r.say||''), r.ok?'ok':'err');
  };
}
async function renderSystem(){
  $('#view').innerHTML=`<div class="page">
    <div class="page-top">
      <div><h1>设备信息与硬件体检</h1>
        <div class="sub">硬件参数 + 模型运行状态；勾选「实时」后只刷新数值，不重排页面。</div></div>
      <div class="top-actions">
        <label class="ck"><input type="checkbox" id="sys_live"><span>实时（3 s）</span></label>
        <span class="live-dot" id="sys_live_strip"></span>
        <button class="btn sm" id="sys_diag">诊断日志</button><button class="btn sm" id="sys_recheck">重新检测</button></div>
    </div>
    <div id="sys_box" class="sysgrid">${skeletonRows(4)}</div></div>`;
  let d={};
  try{ d=await j('/api/system'); }catch(e){}
  const S=d.data||d;
  const cpu=S.cpu||{}, gpus=S.gpu||[], ram=S.ram||{}, sw=S.swap||{};
  const sticks=ram.sticks||[];
  const disks=((S.disk&&S.disk.disks)||S.disks||[])
    .filter(x=>!/^(loop|zram|ram)/.test(x.name||'') && (x.size_gb||0)>=100);
  const diskTotal=disks.reduce((a,x)=>a+(x.size_gb||0),0)||1;
  const phys=(()=>{ const p=sticks.reduce((a,x)=>a+(parseFloat(x.size)||0),0); return p? p : Math.round((ram.total_gib||0)*1.073741824); })();

  const gpuCards = gpus.length? gpus.map((g,i)=>`
    <div class="scard">
      <div class="sc-head">GPU${i} <span class="mut">${esc(g.name||'')}${g.fan_pct? ' · 风扇 '+g.fan_pct+'%':''}</span></div>
      <div class="sc-bar"><b id="gv${i}vramb" style="width:0%"></b></div>
      <div class="sc-row"><span>显存占用</span><b id="gv${i}vram">—</b></div>
      <div class="sc-row"><span>GPU 利用率</span><b id="gv${i}util">—</b></div>
      <div class="sc-row"><span>GPU 温度</span><b id="gv${i}temp">—</b></div>
      <div class="sc-row"><span>当前功耗</span><b id="gv${i}pow">—</b></div>
      <div class="sc-row"><span>核心频率</span><b id="gv${i}clk">—</b></div>
      <div class="sc-row"><span>PCIe 链路</span><b>${esc(g.pcie||'—')}</b></div>
    </div>`).join('') : '<div class="scard"><div class="sc-head">GPU</div><div class="mut">没有检测到 NVIDIA 显卡</div></div>';

  const diskRows = disks.map(x=>`<div class="disk-line">
      <div class="disk-k">${esc(diskBrand(x.model||x.name))}</div>
      <div class="disk-v">${Math.round(x.size_gb||0)} GB · ${diskType(x.kind)}</div>
      <div class="disk-m mut">${esc((x.model||'').slice(0,28))}</div></div>`).join('');

  const displays=(S.displays||[]);
  const osv=S.os||{};
  document.querySelector('#sys_box').innerHTML = `
    <div class="syscol">
      <div class="scard">
        <div class="sc-head">CPU <span class="mut">${esc(cpu.threads||'?')} 线程</span></div>
        <div class="sc-big">${esc((cpu.model||'—').replace('(R)','').replace('(TM)',''))}</div>
        <div class="core-grid" id="core_grid">${Array.from({length:Math.min(cpu.threads||0,32)}).map(()=>'<i></i>').join('')}</div>
        <div class="sc-row"><span>CPU 利用率</span><b id="cv_util">—</b></div>
        <div class="sc-bar"><b id="cpubar" style="width:0%"></b></div>
        <div class="sc-row"><span>当前频率</span><b id="cv_freq">—</b></div>
        <div class="sc-row"><span>物理核心</span><b>${esc(cpu.physical_cores||'?')} 核</b></div>
        <div class="sc-row"><span>逻辑线程</span><b>${esc(cpu.threads||'?')} 线程</b></div>
        <div class="sc-row"><span>系统负载（1/5/15 分钟）</span><b id="cv_load">—</b></div>
      </div>

      <div class="scard">
        <div class="sc-head">内存 <span class="mut">${phys} GB 物理 · ${esc(ram.total_gib||'?')} GiB 可用</span></div>
        <div class="mem-stack"><i id="mv_used" class="used"></i><i id="mv_cache" class="cache"></i></div>
        <div class="sc-row"><span>已用内存</span><b id="mv_u">—</b></div>
        <div class="sc-row"><span>文件缓存</span><b id="mv_c">—</b></div>
        <div class="sc-row"><span>可用内存</span><b id="mv_a">—</b></div>
        <div class="sc-row"><span>内存利用率</span><b id="mv_pct">—</b></div>
        <div class="sc-subhead">虚拟内存</div>
        <div class="sc-bar"><b id="mv_swapbar" style="width:0%"></b></div>
        <div class="sc-row"><span>交换分区</span><b id="mv_swap">—</b></div>
        <div class="sc-row"><span>zram 压缩内存盘</span><b>${(sw.zram&&sw.zram[0]?.size_gib)||'—'} GiB</b></div>
        <div class="sc-chips">${sticks.map(x=>`<span class="chip sm">${esc(x.size||'')} ${esc(x.type||'')} ${esc(x.speed||'')}</span>`).join('')}</div>
      </div>

    </div>

    <div class="sysright">
      <div class="gpu-grid">${gpuCards}</div>

      <div class="scard">
        <div class="sc-head">硬盘 <span class="mut">${disks.length} 块 · 合计 ${(diskTotal/1000).toFixed(1)} TB</span></div>
        <div class="disk-body">
          <div class="donut-wrap">
            <svg viewBox="0 0 120 120" class="donut">
              ${(()=>{ let off=0; return disks.map((x,i)=>{
                  const frac=(x.size_gb||0)/Math.max(diskTotal,1); const len=frac*301.6;
                  const seg=`<circle cx="60" cy="60" r="48" fill="none" stroke="hsl(${(i*57)%360} 70% 60%)" stroke-width="14"
                    stroke-dasharray="${len.toFixed(1)} 301.6" stroke-dashoffset="${(-off).toFixed(1)}" transform="rotate(-90 60 60)"/>`;
                  off+=len; return seg; }).join(''); })()}
            </svg>
            <div class="donut-c"><b>${(diskTotal/1000).toFixed(1)} TB</b><span>总容量</span></div>
          </div>
          <div class="disk-list">
            ${diskRows}
            <div class="disk-line"><div class="disk-k">模型盘剩余</div><div class="disk-v" id="dk_free">—</div></div>
          </div>
        </div>
        <div class="disk-foot">
          <div class="foot-block">
            <div class="foot-h">操作系统</div>
            <div class="foot-k">${esc(osv.pretty||osv.name||'Linux')}</div>
            <div class="foot-m">内核 ${esc(osv.kernel||'—')} · ${esc(osv.arch||'x86_64')}</div>
          </div>
          ${displays.map(dp=>`<div class="foot-block">
            <div class="foot-h">显示器</div>
            <div class="foot-k">${esc(dp.vendor||'')} ${esc(dp.model||'')}${dp.size_inch? ' · '+dp.size_inch+' 英寸':''}</div>
            <div class="foot-m">${esc(dp.resolution||'—')} · ${dp.refresh_hz? dp.refresh_hz+' Hz':''} · ${esc(dp.connector||'')}</div>
          </div>`).join('')}
        </div>
      </div>
    </div>
    <div id="spdCards" class="spd-cards"></div>
`;

  renderSpeedCards();
  const live=document.querySelector('#sys_live');
  if(live){
    live.checked = localStorage.getItem('moe.sysLive')!=='0';
    live.onchange=()=>{ localStorage.setItem('moe.sysLive', live.checked?'1':'0'); scheduleSys(); if(!live.checked) refreshSysLive(); };
  }
  const rc=document.querySelector('#sys_recheck'); if(rc) rc.onclick=()=>{ renderSystem(); toast('已重新检测','ok'); };
  const dg=document.querySelector('#sys_diag'); if(dg) dg.onclick=()=>openDiagnostics();
  refreshSysLive();
  scheduleSys();
}
async function renderStorage(){
  let d={};
  try{ d=await j('/api/storage'); }catch(e){}
  const cur=document.querySelector('#store_cur'), meta=document.querySelector('#store_meta');
  if(cur) cur.textContent=d.models_dir||'—';
  const op=document.querySelector('#store_open');
  if(op) op.onclick=()=>{ if(d.models_dir) fetch('/api/open?path='+encodeURIComponent(d.models_dir)).catch(()=>{}); };
  const insts=d.instances||[];
  const total=insts.reduce((a,x)=>a+(x.bytes||0),0);
  if(meta) meta.textContent = d.downloads_dir? ('下载目录：'+d.downloads_dir+' · 实例占用 '+(total/1073741824).toFixed(1)+' GiB') : '';
  const ib=document.querySelector('#store_insts');
  if(ib) ib.innerHTML = insts.length? insts.map(x=>`<div class="kv store-row">
      <b>${esc(x.name||x.id)}</b>
      <span class="store-file" title="${esc(x.path)}">${esc(x.path)}</span>
      <span class="mut">${(x.bytes/1073741824).toFixed(2)} GiB · ${esc(x.mount)}${x.exists?'':' · 文件不存在'}
        ${x.exists?`<button class="btn sm" data-mvi="${esc(x.path)}" data-mvn="${esc(x.name||x.id)}" style="margin-left:8px">迁移</button>`:''}</span></div>`).join('')
    : '<div class="mut">还没有登记实例</div>';
  ib.querySelectorAll('[data-mvi]').forEach(b=>b.onclick=()=>moveDialog(b.dataset.mvi, b.dataset.mvn));
  const cust=document.querySelector('#store_custom'); if(cust && d.models_dir) cust.value=d.models_dir;
  const list=document.querySelector('#store_list'); if(!list) return;
  const cs=d.candidates||[];
  list.innerHTML = cs.length? cs.map(c=>{
    const kind = c.nvme? 'NVMe' : (c.rotational? '机械硬盘 HDD' : 'SATA SSD');
    const on = (d.models_dir||'') === c.path;
    return `<div class="kv store-row"><b>${esc(c.mount)} ${on?'<span class="tag ok">正在用</span>':''}</b>
      <span class="mut">${esc(c.device)} · ${kind} · ${(c.free/1073741824).toFixed(0)} GiB 可用 · 评分 ${c.score}</span>
      ${on?'':`<button class="btn sm" data-use="${esc(c.path)}">换到这块</button>`}</div>`;
  }).join('') : '<div class="mut">没扫到可用磁盘</div>';
  list.querySelectorAll('[data-use]').forEach(b=>b.onclick=async()=>{
    const r=await j('/api/storage',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({models_dir:b.dataset.use})});
    toast(r.say||(r.ok?'已切换':'失败'), r.ok?'ok':'err'); if(r.ok) renderStorage();
  });
  const ap=document.querySelector('#store_apply');
  if(ap) ap.onclick=async()=>{
    const v=document.querySelector('#store_custom').value.trim(); if(!v) return;
    const r=await j('/api/storage',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({models_dir:v})});
    toast(r.say||(r.ok?'已切换':'失败'), r.ok?'ok':'err'); if(r.ok) renderStorage();
  };
}

function ramAuth(){
  const cmd = "sudo install -d -m 0755 /etc/sudoers.d && echo 'qianzhe ALL=(root) NOPASSWD: /usr/sbin/dmidecode -t memory' | sudo tee /etc/sudoers.d/moestrata-dmi >/dev/null && sudo chmod 0440 /etc/sudoers.d/moestrata-dmi";
  openSheet(`<h3>读取内存条信息</h3>
    <div class="sub">这条信息只需要读一次并会缓存；dmidecode 需要读 /dev/mem，所以要么授权一次免密，要么这次输入密码。</div>
    <div class="gt" style="margin-top:12px">推荐：一次性免密（以后永不弹窗）</div>
    <pre class="codeblock" style="user-select:all;white-space:pre-wrap">${esc(cmd)}</pre>
    <div style="display:flex;gap:8px;margin-top:8px"><button class="btn" id="ram_copy">复制命令</button>
      <span class="mut" style="align-self:center">在终端粘贴执行一次，之后点「重新读取」即可</span></div>
    <div class="gt" style="margin-top:16px">或者：这次输入密码</div>
    <input id="ram_pw" type="password" placeholder="这台机器的登录密码" style="width:100%;margin-top:6px">
    <div style="display:flex;gap:8px;margin-top:10px">
      <button class="btn" id="ram_go">读取</button>
      <button class="btn" id="ram_again">我已执行命令，重新读取</button>
      <button class="btn ghost" onclick="closeSheet()">取消</button></div>
    <div class="mut" id="ram_msg" style="margin-top:8px"></div>`);
  document.querySelector('#ram_copy').onclick=()=>{ navigator.clipboard?.writeText(cmd); toast('已复制'); };
  document.querySelector('#ram_again').onclick=async()=>{
    const d = await j('/api/system');
    if(d.data?.ram?.sticks?.length){ toast('已读到，刷新页面中'); closeSheet(); renderSystem(); }
    else toast('还没读到，确认命令执行成功','warn');
  };
  document.querySelector('#ram_go').onclick=async()=>{
    const pw=document.querySelector('#ram_pw').value; if(!pw) return;
    const d=await j('/api/system/memory',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({password:pw})});
    $('#ram_msg').textContent = d.ok? '已读取' : (d.say||'密码不对');
    if(d.ok){ closeSheet(); renderSystem(); }
  };
}

function ramAuthOld(){
  openSheet(`<h3>读取内存条信息</h3>
    <div class="sub">需要管理员权限执行 <code class="mono">dmidecode -t memory</code>。密码只通过本机 8788 传给 sudo，用后即弃，不写盘、不进日志。</div>
    <label class="field"><span>本机登录密码</span><input id="ram_pw" type="password" placeholder="输入密码" style="width:100%"></label>
    <div class="sheet-foot"><button class="btn pri" id="ram_go">读取</button>
      <button class="btn" onclick="closeSheet()">取消</button></div>
    <div class="mut" id="ram_msg" style="margin-top:10px"></div>`, 540);
  const go=async()=>{
    const pw=$('#ram_pw').value; if(!pw) return;
    $('#ram_msg').textContent='正在读取…';
    try{
      const d=await j('/api/system/memory',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({password:pw})});
      $('#ram_pw').value='';
      if(!d.ok){ $('#ram_msg').textContent=d.say||'读取失败'; return; }
      closeSheet(); toast('已读取内存条信息','ok'); renderSystem();
    }catch(e){ $('#ram_msg').textContent='读取失败：'+e.message; }
  };
  $('#ram_go').onclick=go;
  $('#ram_pw').onkeydown=e=>{ if(e.key==='Enter') go(); };
  setTimeout(()=>{ const el=document.querySelector('#ram_pw'); if(el) el.focus(); },60);
}

/* ---------- 云端 API ---------- */
async function renderCloud(){
  $('#view').innerHTML=`<div class="page">${pageHead('云端 API','接入 OpenAI 兼容服务：拉取模型 → 为每个模型设定能力（输入类型/上下文/最大输出/思考档）→ 对话里直接选。')}
    <div id="cloud_box">${skeleton(2)}</div></div>`;
  let list=[]; try{ list=((await j('/api/cloud')).providers)||[]; }catch(e){}
  const box=document.querySelector('#cloud_box'); if(!box) return;
  const mask=k=> k? (k.length>10? k.slice(0,3)+'••••'+k.slice(-4):'••••') : '未设置';
  const profOf=(c,m)=> (c.models&&c.models[m])||{};

  const cards=list.map(c=>{
    const p=profOf(c,c.model);
    const mod = p.modalities==='image'?'图片':(p.modalities==='text_image'?'文本+图片':'文本');
    return `<div class="card prov">
      <div class="prov-ava">${esc((c.name||c.id||'?').slice(0,1).toUpperCase())}</div>
      <div class="prov-main">
        <div class="prov-name">${esc(c.name||c.id)} <span class="tag">${esc(c.model||'—')}</span>
          <span class="tag">${mod}</span>${c.enabled===false?'<span class="tag no">对话中隐藏</span>':''}</div>
        <div class="prov-url" title="${esc(c.base_url||'')}">${esc(c.base_url||'')}</div>
        <div class="prov-meta">上下文 ${p.ctx||'未设'} · 最大输出 ${p.max_tokens||c.max_tokens||4096}
          ${p.reasoning?' · 思考 '+(p.effort||'medium'):' · 不思考'} · Key ${esc(mask(c.api_key))}</div></div>
      <div class="prov-actions">
        <button class="btn sm" data-test="${esc(c.id)}">测试</button>
        <button class="btn sm" data-edit="${esc(c.id)}">编辑</button>
        <button class="icon-btn danger" data-del="${esc(c.id)}" title="删除">${icon('i-trash')}</button></div></div>`;
  }).join('');

  box.innerHTML=`
    ${cards||emptyState('i-cloud','还没有云端 provider','填地址和 Key → 获取模型 → 选模型 → 保存。')}
    <div class="card" id="cloud_form" style="margin-top:12px">
      <div class="card-head"><h3 id="cf_title">新增 provider</h3>
        <button class="btn sm" id="c_reset">清空</button></div>
      <div class="form-grid">
        <label class="field wide"><span>厂商</span>
          <div style="display:flex;gap:8px;align-items:center">
            <select id="c_vendor" style="flex:1"><option value="custom">自定义</option></select>
            <span class="mut" id="c_vendor_note" style="font-size:11px"></span></div></label>
        <label class="field"><span>ID</span><input id="c_id" placeholder="deepseek"></label>
        <label class="field"><span>显示名</span><input id="c_name" placeholder="DeepSeek"></label>
        <label class="field wide"><span>Base URL</span><input id="c_url" placeholder="https://api.deepseek.com/v1"></label>
        <label class="field wide"><span>API Key</span><input id="c_key" type="password" placeholder="sk-…（编辑时留 *** 不改）"></label>
        <label class="field wide"><span>模型</span>
          <div style="display:flex;gap:6px"><input id="c_model" placeholder="先点右侧「获取模型」或直接输入" style="flex:1">
            <button class="btn sm" id="c_fetch">获取模型</button></div></label>
      </div>

      <div id="c_model_panel" style="display:none;margin-top:12px">
        <div class="card-sub">
          <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:8px">
            <div class="sub" style="margin:0">所选模型能力 <span class="mut" id="c_src" style="font-weight:400"></span></div>
            <div class="chips" style="margin:0">
              <button class="chip" data-pre="chat">通用对话</button>
              <button class="chip" data-pre="long">长上下文</button>
              <button class="chip" data-pre="code">代码</button>
              <button class="chip" data-pre="vision">视觉</button>
            </div></div>
          <div class="grid2" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:10px">
            <label class="field"><span>输入类型</span>
              <div style="display:flex;gap:14px;align-items:center;height:34px">
                <label class="ck"><input type="checkbox" id="c_mod_text" checked><span>文本</span></label>
                <label class="ck"><input type="checkbox" id="c_mod_image"><span>图片</span></label></div></label>
            <label class="field"><span>上下文窗口</span>
              <div class="combo-wrap"><input id="c_ctx" class="numk" placeholder="64k" autocomplete="off"></div></label>
            <label class="field"><span>最大输出</span>
              <div class="combo-wrap"><input id="c_maxtok" class="numk" placeholder="8k" autocomplete="off"></div></label>
            <label class="field"><span>思考</span>
              <div style="display:flex;gap:8px;align-items:center;height:34px">
                <label class="switchline"><input type="checkbox" id="c_reason"><span>启用思考</span></label></div></label>
          </div>
          <div id="c_efforts_box" style="margin-top:10px;display:none">
            <div class="sub" style="margin-bottom:6px">思考档位（可增删，默认选一个）</div>
            <div class="chips" id="c_efforts"></div>
            <div style="display:flex;gap:6px;margin-top:8px">
              <div class="combo-wrap" style="flex:1"><input id="c_effort_new" placeholder="点开选档，或自己输入" autocomplete="off"></div>
              <button class="btn sm" id="c_effort_add">添加档位</button></div>
          </div>
        </div>
      </div>

      <details class="adv" style="margin-top:12px"><summary>高级设置</summary>
        <div class="grid2" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:10px;margin-top:10px">
          <label class="field"><span>超时（秒）</span><input id="c_timeout" type="number" min="5" value="120"></label>
          <label class="field"><span>温度</span><input id="c_temp" type="number" step="0.05" min="0" max="2" value="0"></label>
          <label class="field"><span>代理</span><input id="c_proxy" placeholder="http://127.0.0.1:7897"></label>
          <label class="field"><span>在对话中可选</span>
            <select id="c_enabled"><option value="1">显示</option><option value="0">隐藏</option></select></label>
          <label class="field wide"><span>额外请求头（每行 Key: Value）</span>
            <textarea id="c_headers" rows="2" placeholder="X-Org-Id: xxx"></textarea></label>
        </div></details>

      <div id="c_models_box" class="chips" style="margin:10px 0 0"></div>
      <div class="form-foot"><span class="hint" id="c_hint">选模型前先「获取模型」；保存后对话选择器里就能选到。</span>
        <div style="display:flex;gap:8px">
          <button class="btn" id="c_test">测试连通</button>
          <button class="btn pri" id="c_save">保存 provider</button></div></div>
    </div>`;

  const q=sel=>box.querySelector(sel);
  let VENDORS=[];
  try{ VENDORS=((await j('/api/cloud/vendors')).vendors)||[]; }catch(e){}
  const vsel=q('#c_vendor');
  if(vsel){
    vsel.innerHTML=VENDORS.map(v=>`<option value="${esc(v.id)}">${esc(v.name)}</option>`).join('');
    vsel.value='custom';
  }
  let autoUrl='', autoName='', autoId='';
  const onVendor=()=>{
    const v=VENDORS.find(x=>x.id===vsel.value)||{};
    q('#c_vendor_note').textContent = v.note||'';
    const url=q('#c_url'), nm=q('#c_name'), idEl=q('#c_id'), md=q('#c_model');
    if(!url.value || url.value===autoUrl){ url.value=v.base_url||''; autoUrl=url.value; }
    if(!nm.value || nm.value===autoName){ nm.value=v.name||''; autoName=nm.value; }
    if(!idEl.value || idEl.value===autoId){ idEl.value=(v.id==='custom'?'':v.id); autoId=idEl.value; }
    if(md && !md.value) md.placeholder = v.model? ('如 '+v.model):'先点「获取模型」或直接输入';
  };
  if(vsel) vsel.onchange=onVendor;
  let editing=null, efforts=[], allModels=[];
  const paintEfforts=()=>{
    q('#c_efforts').innerHTML=efforts.map(e=>`<button class="chip ${e===curEffort?'on':''}" data-e="${esc(e)}">${esc(e)}<span class="x" data-ex="${esc(e)}">×</span></button>`).join('')||'<span class="mut">还没有档位</span>';
    q('#c_efforts').querySelectorAll('[data-e]').forEach(b=>b.onclick=(ev)=>{ if(ev.target.dataset.ex) return; curEffort=b.dataset.e; paintEfforts(); });
    q('#c_efforts').querySelectorAll('[data-ex]').forEach(x=>x.onclick=(ev)=>{ ev.stopPropagation(); efforts=efforts.filter(v=>v!==x.dataset.ex); if(curEffort===x.dataset.ex) curEffort=efforts[0]||''; paintEfforts(); });
  };
  let curEffort='medium';
  const applyProfile=(p, src)=>{
    const mod=p.modalities||'text';
    q('#c_mod_text').checked = mod!=='image';
    q('#c_mod_image').checked = (mod==='image'||mod==='text_image');
    q('#c_ctx').value=p.ctx? fmtSize(p.ctx):'';
    q('#c_maxtok').value=p.max_tokens? fmtSize(p.max_tokens):'';
    q('#c_reason').checked=!!p.reasoning;
    efforts=(p.efforts&&p.efforts.length)?p.efforts:['low','medium','high'];
    curEffort=p.effort||efforts[1]||efforts[0]||'medium';
    q('#c_efforts_box').style.display=p.reasoning?'block':'none';
    const srcEl=q('#c_src'); if(srcEl) srcEl.textContent=src? ('· '+src):'';
    paintEfforts();
  };
  let guessTimer=null;
  const syncProfile=()=>{
    const m=q('#c_model').value.trim();
    q('#c_model_panel').style.display = m? 'block':'none';
    if(!m) return;
    const c=editing? list.find(x=>x.id===editing):null;
    const saved=(c&&c.models&&c.models[m]);
    if(saved){ applyProfile(saved,'已保存的设置'); return; }
    applyProfile({modalities:'text',ctx:'',max_tokens:4096,reasoning:false}, '正在按模型名识别…');
    clearTimeout(guessTimer);
    guessTimer=setTimeout(async()=>{
      if(q('#c_model').value.trim()!==m) return;
      try{
        const r=await j('/api/cloud/guess',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({model:m})});
        if(r.ok && q('#c_model').value.trim()===m){ applyProfile(r.profile, r.profile.source||'自动识别'); }
      }catch(e){}
    }, 450);
  };
  const fill=(c)=>{
    editing=c?c.id:null;
    q('#cf_title').textContent=c? '编辑 '+(c.name||c.id):'新增 provider';
    q('#c_id').value=c?c.id:''; q('#c_id').disabled=!!c;
    q('#c_name').value=c?c.name||'':''; q('#c_url').value=c?c.base_url||'':'';
    q('#c_key').value=c?'***':''; q('#c_model').value=c?c.model||'':'';
    q('#c_timeout').value=c?(c.timeout_s||120):120;
    q('#c_temp').value=c?(c.temperature??0):0;
    q('#c_enabled').value=c?(c.enabled===false?'0':'1'):'1';
    q('#c_headers').value=c?c.headers||'':''; q('#c_proxy').value=c?c.proxy||'':'';
    const vv=c? (VENDORS.find(v=>v.base_url && v.base_url===c.base_url)||{id:c.vendor||'custom'}) : {id:'custom'};
    if(q('#c_vendor')){ q('#c_vendor').value=vv.id||'custom'; }
    if(q('#c_vendor_note')){ const v=VENDORS.find(x=>x.id===(vv.id||'custom'))||{}; q('#c_vendor_note').textContent=v.note||''; }
    autoUrl=c?c.base_url||'':''; autoName=c?c.name||'':''; autoId=c?c.id||'':'';
    q('#c_models_box').innerHTML=''; allModels=[];
    syncProfile();
  };

  bindSizeCombo(q('#c_ctx'), SIZE_CTX_PRESETS);
  bindSizeCombo(q('#c_maxtok'), SIZE_OUT_PRESETS);
  q('#c_model').addEventListener('input', syncProfile);
  q('#c_reason').addEventListener('change',()=>{ q('#c_efforts_box').style.display=q('#c_reason').checked?'block':'none'; });
  bindValueCombo(q('#c_effort_new'), ['minimal','low','medium','high','xhigh','max']);
  q('#c_effort_add').onclick=()=>{
    const v=q('#c_effort_new').value.trim(); if(!v) return;
    if(!efforts.includes(v)) efforts.push(v);
    curEffort=v; q('#c_effort_new').value=''; paintEfforts();
  };
  box.querySelectorAll('[data-pre]').forEach(b=>b.onclick=()=>{
    const cur={modalities:(q('#c_mod_text').checked&&q('#c_mod_image').checked)?'text_image':(q('#c_mod_image').checked?'image':'text'),
      ctx:parseSize(q('#c_ctx').value,0), max_tokens:parseSize(q('#c_maxtok').value,4096),
      reasoning:q('#c_reason').checked, efforts, effort:curEffort};
    const presets={
      chat:{ctx:32768,max_tokens:4096},
      long:{ctx:262144,max_tokens:8192},
      code:{ctx:131072,max_tokens:16384},
      vision:{ctx:131072,max_tokens:8192,modalities:'text_image'}
    };
    applyProfile({...cur, ...presets[b.dataset.pre]}, '预设：'+b.textContent);
    toast('已套用「'+b.textContent+'」预设','ok');
  });
  q('#c_reset').onclick=()=>fill(null);

  q('#c_fetch').onclick=async()=>{
    const body={id:q('#c_id').value.trim(), base_url:q('#c_url').value.trim(), api_key:q('#c_key').value.trim()};
    q('#c_hint').textContent='正在拉取模型列表…';
    const r=await j('/api/cloud/models',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
    if(!r.ok){ q('#c_hint').textContent='获取失败：'+(r.say||''); toast('获取模型失败','err'); return; }
    allModels=r.models||[];
    q('#c_hint').textContent='共 '+r.count+' 个模型';
    openSheet(`<h3>选择模型</h3><div class="sub">共 ${r.count} 个；可搜索，列表可滚动。</div>
      <input id="mm_q" placeholder="搜索模型名…" style="width:100%;margin:10px 0 8px">
      <div id="mm_list" class="mm-list"></div>`, 640);
    const paint=(kw)=>{
      const arr=allModels.filter(m=>!kw||m.toLowerCase().includes(kw.toLowerCase()));
      document.querySelector('#mm_list').innerHTML = arr.map(m=>`<button class="mm-row" data-mm="${esc(m)}">${esc(m)}</button>`).join('')||'<div class="mut">没有匹配</div>';
      document.querySelectorAll('[data-mm]').forEach(b=>b.onclick=()=>{ q('#c_model').value=b.dataset.mm; closeSheet(); syncProfile(); });
    };
    paint('');
    document.querySelector('#mm_q').oninput=e=>paint(e.target.value);
  };

  q('#c_save').onclick=async()=>{
    const vend=q('#c_vendor').value;
    const vd=VENDORS.find(x=>x.id===vend)||{};
    const id=q('#c_id').value.trim() || (vend!=='custom'? vend:''), url=q('#c_url').value.trim() || (vd.base_url||''), model=q('#c_model').value.trim() || (vd.model||'');
    if(!id||!url||!model){ toast('选厂商或填 ID / Base URL / 模型','warn'); return; }
    const old=editing? list.find(x=>x.id===editing):null;
    const models=(old&&old.models)? {...old.models}:{};
    const mt=q('#c_mod_text').checked, mi=q('#c_mod_image').checked;
    const mod = mt&&mi? 'text_image' : (mi? 'image':'text');
    const ctx = parseSize(q('#c_ctx').value, 0);
    const maxTok = parseSize(q('#c_maxtok').value, 4096);
    models[model]={modalities:mod, ctx, max_tokens:maxTok, reasoning:q('#c_reason').checked,
      efforts:efforts, effort:curEffort};
    const body={id, name:q('#c_name').value.trim(), base_url:url, api_key:q('#c_key').value.trim(),
      model, enabled:q('#c_enabled').value==='1', timeout_s:Number(q('#c_timeout').value||120),
      max_tokens:maxTok, temperature:Number(q('#c_temp').value||0),
      headers:q('#c_headers').value, proxy:q('#c_proxy').value.trim(), vendor:vend, models};
    const r=await j('/api/cloud',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
    if(r.ok){ toast('已保存 '+id,'ok'); renderCloud(); } else toast(r.say||'保存失败','err');
  };

  q('#c_test').onclick=async()=>{
    const id=q('#c_id').value.trim(); if(!id){ toast('先填 ID 并保存一次','warn'); return; }
    q('#c_hint').textContent='测试中…';
    const r=await j('/api/cloud/test',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id, model:q('#c_model').value.trim()})});
    q('#c_hint').textContent = r.ok? `连通 ✓ ${r.ms} ms · 返回：${r.reply||'(空)'}` : `失败：${r.say||''}`;
    toast(r.ok?'连通正常':'连通失败', r.ok?'ok':'err');
  };

  box.querySelectorAll('[data-edit]').forEach(b=>b.onclick=()=>{ fill(list.find(x=>x.id===b.dataset.edit)); box.scrollIntoView({behavior:'smooth'}); });
  box.querySelectorAll('[data-test]').forEach(b=>b.onclick=async()=>{
    b.disabled=true; b.textContent='测试中…';
    const r=await j('/api/cloud/test',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.test})});
    b.disabled=false; b.textContent='测试';
    toast(r.ok? `连通 ✓ ${r.ms} ms` : ('失败：'+(r.say||'')), r.ok?'ok':'err');
  });
  box.querySelectorAll('[data-del]').forEach(b=>b.onclick=async()=>{
    const p=list.find(x=>x.id===b.dataset.del)||{};
    const ok=await askConfirm({title:'删除云端 provider？',body:`${p.name||p.id} 与它的模型配置都会移除。`,ok:'删除',danger:true});
    if(!ok) return;
    await j('/api/cloud/delete',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.del})});
    toast('已删除 '+(p.name||p.id),'ok'); renderCloud();
  });
  fill(null);
  if(window.__EFFORT){ setTimeout(()=>{ const e=document.querySelector('#c_effort_new'); if(e){ e.focus(); e.click(); } }, 1400); }
  if(window.__COMBO){ setTimeout(()=>{ const el=document.querySelector('#c_ctx'); if(el){ el.value='327k'; el.dispatchEvent(new Event('input')); el.focus(); el.click(); } }, 1400); }
  if(window.__VENDOR){ const v=document.querySelector('#c_vendor'); if(v){ v.value=window.__VENDOR; onVendor(); } }
  if(window.__PRE_MODEL){ q('#c_model').value=window.__PRE_MODEL; syncProfile(); }
  if(window.__EDIT_CLOUD){ const c=list.find(x=>x.id===window.__EDIT_CLOUD); if(c){ fill(c); } }
}

/* ---------- 本地模型 ---------- */
function renderTeamRail(){
  const box=document.querySelector('#teamList'); if(!box) return;
  const sig=TEAMS.map(t=>(t.id+'|'+(t.name||'')+'|'+(t.members||[]).map(m=>(m.name||'')+':'+(m.avatar||'')).join('~')+'|'+(CUR==='team:'+t.id))).join(',');
  if(box.dataset.sig===sig){
    box.querySelectorAll('[data-tid]').forEach(el=>el.classList.toggle('on',el.dataset.tid===String(CUR||'').replace('team:','')));
    const c=document.querySelector('#teamCount'); if(c) c.textContent=TEAMS.length;
    return;
  }
  box.dataset.sig=sig;
  box.innerHTML=TEAMS.map(t=>{
    const ms=t.members||[];
    const cells=ms.slice(0,4).map(m=>`<i>${esc(m.avatar||'🤖')}</i>`).join('')||'<i>🤖</i>';
    return `<div class="team-item${CUR==='team:'+t.id?' on':''}" data-tid="${esc(t.id)}" title="${esc(ms.map(m=>(m.name||m.source)+' · '+(m.roles||[]).map(roleLabel).join('/')).join('\n'))}">
      <span class="team-collage ${ms.length<=1?'one':(ms.length===2?'two':'')}">${cells}</span><span class="tt">${esc(t.name||'未命名团队')}</span>
      <span class="team-n">${ms.length?ms.length+' 人':''}</span></div>`;
  }).join('') || '<div class="rail-empty">还没有团队，点 AI 团队页创建</div>';
  const c=document.querySelector('#teamCount'); if(c) c.textContent=TEAMS.length;
  box.querySelectorAll('[data-tid]').forEach(el=>el.onclick=()=>useTeam(el.dataset.tid));
}
async function loadTeams(){
  try{ const d=await j('/api/teams'); TEAMS=d.teams||[]; renderTeamRail(); if(VIEW==='teams' && document.querySelector('#view .page')) renderTeams(); }catch(e){}
}
async function useTeam(id){
  const t=TEAMS.find(x=>x.id===id); if(!t) return;
  CUR='team:'+id; SESS.active=null; CHAT=[];
  if(!CLOUD.length){ try{ CLOUD=((await j('/api/cloud')).providers||[]); }catch(e){} }
  await openCollab(id);
  const cur=COLLAB.sessions.find(x=>x.id===COLLAB.sid);
  if(!cur || (cur.log||[]).length){ await newCollabSession(); }
}
function teamSources(){
  const opts=[];
  (INST||[]).forEach(i=>opts.push([`local:${i.id}`,`本地 · ${i.name||i.id}`]));
  (CLOUD||[]).forEach(c=>opts.push([`cloud:${c.id}`,`云端 · ${c.name||c.id}${c.enabled===false?'（对话隐藏）':''}`]));
  return opts;
}
let TM_MEMBERS=[], TM_ID=null;
function wxNormalizeWeights(){
  const n=TM_MEMBERS.length; if(!n) return;
  const total=TM_MEMBERS.reduce((a,m)=>a+(typeof m.weight==='number'?m.weight:50),0)||n;
  let acc=0;
  TM_MEMBERS.forEach((m,i)=>{
    const raw=(typeof m.weight==='number'?m.weight:50);
    if(i===n-1){ m.weight=Math.max(0,100-acc); }
    else { m.weight=Math.max(1,Math.round(raw*100/total)); acc+=m.weight; }
  });
}
function wxDistribute(idx,val){
  const n=TM_MEMBERS.length; if(!n) return;
  val=Math.max(0,Math.min(100,Math.round(val)));
  if(n===1){ TM_MEMBERS[0].weight=100; return; }
  TM_MEMBERS[idx].weight=val;
  const others=TM_MEMBERS.map((_,i)=>i).filter(i=>i!==idx);
  const rest=100-val;
  const oldSum=others.reduce((a,i)=>a+Math.max(1,TM_MEMBERS[i].weight||0),0)||others.length;
  let acc=0;
  others.forEach((i,k)=>{
    let w = (k===others.length-1) ? (rest-acc) : Math.round(rest*Math.max(1,TM_MEMBERS[i].weight||0)/oldSum);
    w=Math.max(0,w); TM_MEMBERS[i].weight=w; acc+=w;
  });
}
const TEAM_ROLES=[['','不选择'],['planner','规划者（拆任务）'],['worker','工作成员（执行）'],['verifier','校验者（合并/审稿）'],['vision','视觉（看图/OCR）'],['nsfw','NSFW 内容'],['research','研究 / 检索'],['coding','编码'],['summarizer','摘要 / 压缩'],['router','路由（只分派）']];
function roleLabel(k){ return ({planner:'规划',worker:'工作',verifier:'校验',vision:'视觉',nsfw:'NSFW',research:'研究',coding:'编码',summarizer:'摘要',router:'路由'})[k]||k; }
function roleMenu(i, anchor){
  document.querySelectorAll('.ms-pop').forEach(x=>x.remove());
  const m=TM_MEMBERS[i], roles=m.roles||[];
  const pop=document.createElement('div'); pop.className='ms-pop';
  pop.innerHTML=TEAM_ROLES.filter(([k])=>k).map(([k,n])=>`<label><input type="checkbox" value="${k}" ${roles.includes(k)?'checked':''}><span>${esc(n)}</span></label>`).join('');
  document.body.appendChild(pop);
  const r=anchor.getBoundingClientRect(); pop.style.left=Math.min(window.innerWidth-240,r.left)+'px'; pop.style.top=(r.bottom+4)+'px';
  pop.querySelectorAll('input').forEach(cb=>cb.onchange=()=>{
    const k=cb.value; const arr=m.roles||[];
    const p=arr.indexOf(k); if(cb.checked&&p<0) arr.push(k); if(!cb.checked&&p>=0) arr.splice(p,1);
    m.roles=arr;
    const btn=anchor; btn.textContent=arr.length?arr.map(roleLabel).join(' / '):'选择分工（可多选）';
    const tags=document.querySelector('#tm_tags_'+i); if(tags) tags.innerHTML=arr.length?arr.map(r=>`<span class="role-tag">${roleLabel(r)}</span>`).join(''):'<span class="mut" style="font-size:10.5px">未分工</span>';
  });
  setTimeout(()=>document.addEventListener('click',function close(ev){ if(!pop.contains(ev.target)&&ev.target!==anchor){pop.remove();document.removeEventListener('click',close);} }),0);
}
function avatarPicker(i, anchor, AV, paint){
  document.querySelectorAll('.avatar-pop').forEach(x=>x.remove());
  const pop=document.createElement('div'); pop.className='avatar-pop';
  pop.innerHTML=AV.map(a=>`<button data-a="${a}">${a}</button>`).join('');
  document.body.appendChild(pop);
  const r=anchor.getBoundingClientRect();
  pop.style.left=Math.min(window.innerWidth-190, r.left)+'px';
  pop.style.top=(r.bottom+6)+'px';
  pop.querySelectorAll('[data-a]').forEach(b=>b.onclick=()=>{ TM_MEMBERS[i].avatar=b.dataset.a; pop.remove(); paint(); });
  setTimeout(()=>document.addEventListener('click',function close(ev){
    if(!pop.contains(ev.target)){ pop.remove(); document.removeEventListener('click',close); }
  }),0);
}
function wxApplySheetTheme(){
  const list=document.querySelectorAll('#modal .sheet, .sheet-layer .sheet');
  const sh=list[list.length-1]; if(!sh) return;
  sh.classList.add('wx-themed'); sh.dataset.theme=wxTheme();
}
function teamSheet(id){
  const t=TEAMS.find(x=>x.id===id)||{name:'',members:[]};
  TM_ID=id||null; TM_MEMBERS=(t.members||[]).map(m=>({source:m.source, roles:m.roles||(m.role?[m.role]:[]), name:m.name||'', avatar:m.avatar||'', multi:!!m.multi, mode:m.mode||'both', effort:m.effort||'auto', weight:(typeof m.weight==='number'?m.weight:50), tags:m.tags||[], leader:!!m.leader}));
  wxNormalizeWeights();

  openSheet(`<h3>AI 智能体团队</h3>
    <div class="sub">成员可以任意加/删，每个成员单独选分工；本地实例和云端 API 可混排。</div>
    <label class="field"><span>团队名称</span><input id="tm_name" value="${esc(t.name||'')}" placeholder="例如：推理+视觉特攻队"></label>
    <div style="display:flex;align-items:center;justify-content:space-between;margin:14px 0 6px">
      <div class="sub" style="margin:0">成员与分工</div>
      <div style="display:flex;gap:6px"><button class="btn sm" id="tm_add">＋ 添加成员</button><button class="btn sm" id="tm_cloud">＋ 云端 API</button></div>
    </div>
    <div id="tm_rows"></div>
    <div class="mut sm" style="margin-top:6px">「不选择」的成员不参与编排；分工占比按成员归一化，合计 100%。</div>
    <div class="sheet-foot"><button class="btn pri" id="tm_save">保存团队</button>
      ${id?`<button class="btn dan" id="tm_del">删除</button>`:''}
      <button class="btn" onclick="closeSheet()">取消</button></div>`, 720);
  wxApplySheetTheme();
  const AV=['🦊','🐼','🐯','🐧','🦉','🤖','🐬','🦄','🐱','🐶','🦁','🐨'];
  const paint=()=>{
    const box=document.querySelector('#tm_rows'); if(!box) return;
    const srcs=teamSources();
    const roleName=k=>({planner:'规划',worker:'工作',verifier:'校验',vision:'视觉',nsfw:'NSFW',research:'研究',coding:'编码',summarizer:'摘要',router:'路由'})[k]||k;
    const commonFor=(i)=>{ const me=TM_MEMBERS[i].roles||[]; return me.filter(r=>TM_MEMBERS.some((m,j)=>j!==i && (m.roles||[]).includes(r))); };
    box.innerHTML=TM_MEMBERS.map((m,i)=>{
      m.multi=!!m.multi; m.open=m.open!==false; m.avatar=m.avatar||AV[i%AV.length];
      const roles=m.roles||[];
      const wt=(typeof m.weight==='number'?m.weight:50);
      const share=Math.max(1,Math.round(wt));
      const tags=roles.map(r=>`<span class="role-tag">${roleName(r)}</span>`).join('')||'<span class="mut" style="font-size:10.5px">未分工</span>';
      const body=m.multi
        ? `<div class="ms-wrap"><button class="ms-btn" data-ms="${i}">${roles.length?roles.map(roleName).join(' / '):'选择分工（可多选）'}</button></div>`
        : `<select data-role="${i}" style="flex:1">${TEAM_ROLES.map(([k,n])=>`<option value="${k}" ${roles[0]===k?'selected':''}>${esc(n)}</option>`).join('')}</select>`;
      return `<div class="tm-card" data-i="${i}">
        <div class="tm-head">
          <button class="tm-ava" data-av="${i}" title="点一下换头像">${m.avatar}</button>
          <input class="tm-name" data-name="${i}" value="${esc(m.name||'')}" placeholder="员工名字（例如 小理）">
          <span class="tm-tags" id="tm_tags_${i}">${tags}</span>
          <button class="btn xs" data-fold="${i}">${m.open?'收起':'展开'}</button>
          <button class="btn xs dan" data-rm="${i}">移除</button>
        </div>
        ${m.open?`<div class="tm-body">
          <select data-src="${i}" style="flex:1.3">${srcs.map(([k,n])=>`<option value="${esc(k)}" ${m.source===k?'selected':''}>${esc(n)}</option>`).join('')}
            <option value="__newcloud__" ${m.source==='__newcloud__'?'selected':''}>＋ 添加云端 API…</option></select>
          <label class="ck" style="font-size:11px;white-space:nowrap"><input type="checkbox" data-multi="${i}" ${m.multi?'checked':''}><span>多选</span></label>
          ${body}
          <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;width:100%;margin-top:8px">
            <button class="btn xs ${m.leader?'pri':''}" data-leader="${i}" title="设为团队领导（默认规划/主编）">★ 领导</button>
            <select data-mode="${i}" title="思考/执行偏好" style="height:26px;font-size:11px">
              <option value="both" ${m.mode==='both'?'selected':''}>思考 + 执行</option>
              <option value="think" ${m.mode==='think'?'selected':''}>偏思考</option>
              <option value="execute" ${m.mode==='execute'?'selected':''}>偏执行</option>
            </select>
            <select data-effort="${i}" title="常驻思考强度" style="height:26px;font-size:11px">
              <option value="auto" ${m.effort==='auto'?'selected':''}>思考·自动</option>
              <option value="off" ${m.effort==='off'?'selected':''}>思考·关</option>
              <option value="low" ${m.effort==='low'?'selected':''}>思考·低</option>
              <option value="medium" ${m.effort==='medium'?'selected':''}>思考·中</option>
              <option value="high" ${m.effort==='high'?'selected':''}>思考·高</option>
              <option value="xhigh" ${m.effort==='xhigh'?'selected':''}>思考·极高</option>
              <option value="max" ${m.effort==='max'?'selected':''}>思考·最大</option>
            </select>
            <label style="display:flex;align-items:center;gap:6px;font-size:11px;color:var(--wx-sub)">分工占比
              <input type="range" min="0" max="100" step="5" data-weight="${i}" value="${wt}" class="wx-range" style="width:96px;--p:${wt}%">
              <b data-share="${i}" title="点击直接输入百分比" style="color:var(--wx-text);font-variant-numeric:tabular-nums;cursor:pointer">${share}%</b></label>
            <span style="display:flex;align-items:center;gap:4px;flex-wrap:wrap;font-size:11px;color:var(--wx-sub)">共同标签 ${(()=>{const c=commonFor(i); return c.length?c.map(r=>`<span class="role-tag">${roleName(r)}</span>`).join(''):'<span style="color:var(--wx-3)">无</span>';})()}</span>
          </div>
        </div>`:''}
      </div>`;
    }).join('') || '<div class="mut sm">还没有成员</div>';
    box.querySelectorAll('[data-av]').forEach(b=>{
      b.onclick=()=>{
        const i=+b.dataset.av; const cur=TM_MEMBERS[i].avatar||AV[0];
        TM_MEMBERS[i].avatar=AV[(AV.indexOf(cur)+1)%AV.length]; paint();
      };
      b.oncontextmenu=e=>{ e.preventDefault(); avatarPicker(+b.dataset.av, b, AV, paint); };
    });
    box.querySelectorAll('[data-name]').forEach(el=>el.oninput=()=>{ TM_MEMBERS[+el.dataset.name].name=el.value; });
    box.querySelectorAll('[data-fold]').forEach(b=>b.onclick=()=>{ const i=+b.dataset.fold; TM_MEMBERS[i].open=!TM_MEMBERS[i].open; paint(); });
    box.querySelectorAll('[data-multi]').forEach(el=>el.onchange=()=>{ TM_MEMBERS[+el.dataset.multi].multi=el.checked; paint(); });
    box.querySelectorAll('[data-role]').forEach(sel=>sel.onchange=()=>{ const i=+sel.dataset.role; TM_MEMBERS[i].roles=sel.value?[sel.value]:[]; paint(); });
    box.querySelectorAll('[data-src]').forEach(sel=>sel.onchange=()=>{
      const i=+sel.dataset.src;
      if(sel.value==='__newcloud__'){ quickCloud(i); return; }
      TM_MEMBERS[i].source=sel.value;
    });
    box.querySelectorAll('[data-ms]').forEach(b=>b.onclick=e=>{ e.stopPropagation(); roleMenu(+b.dataset.ms, b); });
    box.querySelectorAll('[data-share]').forEach(b=>{
      b.onclick=()=>{
        const i=+b.dataset.share;
        const inp=document.createElement('input');
        inp.type='number'; inp.min='0'; inp.max='100'; inp.step='1'; inp.value=TM_MEMBERS[i].weight;
        inp.className='share-inp';
        b.replaceWith(inp); inp.focus(); inp.select();
        let done=false;
        const commit=()=>{ if(done) return; done=true; const v=Number(inp.value); if(Number.isFinite(v)) wxDistribute(i,v); paint(); };
        inp.onblur=commit;
        inp.onkeydown=e=>{ if(e.key==='Enter'){ e.preventDefault(); inp.blur(); } if(e.key==='Escape'){ done=true; paint(); } };
      };
    });
    box.querySelectorAll('[data-leader]').forEach(b=>b.onclick=()=>{ const i=+b.dataset.leader; TM_MEMBERS.forEach((x,j)=>x.leader=(j===i)?!TM_MEMBERS[i].leader:false); paint(); });
    box.querySelectorAll('[data-mode]').forEach(sel=>sel.onchange=()=>{ TM_MEMBERS[+sel.dataset.mode].mode=sel.value; });
    box.querySelectorAll('[data-effort]').forEach(sel=>sel.onchange=()=>{ TM_MEMBERS[+sel.dataset.effort].effort=sel.value; });
    box.querySelectorAll('[data-weight]').forEach(el=>{
      el.oninput=()=>{
        const idx=+el.dataset.weight;
        wxDistribute(idx,+el.value);
        TM_MEMBERS.forEach((m,j)=>{
          const sl=box.querySelector(`[data-weight="${j}"]`);
          if(sl){ sl.value=m.weight; sl.style.setProperty('--p', m.weight+'%'); }
          const lab=box.querySelector(`[data-share="${j}"]`);
          if(lab) lab.textContent=m.weight+'%';
        });
      };
      el.style.setProperty('--p', el.value+'%');
    });
    box.querySelectorAll('[data-rm]').forEach(b=>b.onclick=()=>{ TM_MEMBERS.splice(+b.dataset.rm,1); paint(); });
  };
  paint();
  (async()=>{ try{ CLOUD=((await j('/api/cloud')).providers||[]); paint(); }catch(e){} })();
  document.querySelector('#tm_add').onclick=()=>{ TM_MEMBERS.push({source:'',roles:[],weight:50,mode:'both'}); wxNormalizeWeights(); paint(); };
  document.querySelector('#tm_cloud').onclick=()=>quickCloud(-1);
  document.querySelector('#tm_save').onclick=async()=>{
    const name=document.querySelector('#tm_name').value.trim(); if(!name){ toast('先起个名字','warn'); return; }
    const sharedFor=(m)=>(m.roles||[]).filter(r=>TM_MEMBERS.some(o=>o!==m && o.source && (o.roles||[]).includes(r)));
    const members=TM_MEMBERS.filter(m=>m.source).map(m=>({source:m.source, roles:m.roles||[], name:m.name||'', avatar:m.avatar||'', mode:m.mode||'both', effort:m.effort||'auto', weight:(typeof m.weight==='number'?m.weight:50), tags:sharedFor(m), leader:!!m.leader}));
    if(!members.length){ toast('至少加一个成员','warn'); return; }
    const r=await j('/api/teams',{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({team:{id:TM_ID||('t'+Date.now()),name,members}})});
    if(!r.ok){ toast(r.say||'保存失败','err'); return; }
    closeSheet(); await loadTeams(); if(VIEW==='teams') renderTeams();
  };
  const del=document.querySelector('#tm_del');
  if(del) del.onclick=async()=>{ await j('/api/teams/delete',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id})}); closeSheet(); await loadTeams(); if(VIEW==='teams') renderTeams(); };
}
async function quickCloud(setRow){
  openSheet(`<h3>添加云端 API</h3><div class="sub">和云端 API 页相同的接入方式；保存后自动出现在团队成员里。</div>
    <div class="form-grid"><label class="field"><span>ID</span><input id="qc_id" placeholder="deepseek"></label>
      <label class="field"><span>名称</span><input id="qc_name" placeholder="DeepSeek"></label>
      <label class="field wide"><span>Base URL</span><input id="qc_url" placeholder="https://api.deepseek.com/v1"></label>
      <label class="field wide"><span>API Key</span><input id="qc_key" type="password" placeholder="sk-…"></label>
      <label class="field wide"><span>模型</span><input id="qc_model" placeholder="deepseek-chat"></label></div>
    <div class="sheet-foot"><button class="btn pri" id="qc_save">保存并加入</button>
      <button class="btn" onclick="closeSheet()">取消</button></div>`, 600);
  document.querySelector('#qc_save').onclick=async()=>{
    const body={id:document.querySelector('#qc_id').value.trim(), name:document.querySelector('#qc_name').value.trim(),
      base_url:document.querySelector('#qc_url').value.trim(), api_key:document.querySelector('#qc_key').value.trim(),
      model:document.querySelector('#qc_model').value.trim(), enabled:true};
    if(!body.base_url||!body.model){ toast('地址和模型必填','warn'); return; }
    if(!body.id) body.id='cloud'+Date.now();
    const r=await j('/api/cloud',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
    if(!r.ok){ toast(r.say||'保存失败','err'); return; }
    closeSheet();
    try{ CLOUD=((await j('/api/cloud')).providers||[]); }catch(e){}
    if(setRow>=0 && TM_MEMBERS[setRow]) TM_MEMBERS[setRow].source='cloud:'+body.id;
    else { TM_MEMBERS.push({source:'cloud:'+body.id,roles:[],weight:50,mode:'both'}); wxNormalizeWeights(); }
    teamSheet(TM_ID); // 重开团队窗口，保留当前成员
    toast('云端 API 已加入团队','ok');
  };
}
let COLLAB={team:null, log:[], busy:false, tab:'chat', graph:[], sessions:[], sid:null, wfiles:[], ws:'默认工作区', wslist:[], es:null, fold:{s:false,f:false}, collapsed:{}, showArchived:false};
const WS_DEFAULT='默认工作区';
function dispTitle(t){
  t=(t||'').trim();
  if(!t || /^<acp/.test(t) || /^m\d+/.test(t) || /^Attached image/i.test(t) || /^Tool result/i.test(t) || /^Current runtime context/i.test(t)) return '外部会话';
  return t.length>30?t.slice(0,30)+'…':t;
}
function collabGraphKey(id){ return 'moe.collab.graph.'+id; }
function collabLogToMsgs(log){ return (log||[]).map(x=>({role:x.kind==='user'?'user':'assistant',name:x.name||'',kind:x.kind||'content',content:x.text||'',at:x.at||null,ms:x.ms||null})); }
function collabMsgsToLog(msgs){
  const out=[];
  for(const m of (msgs||[])){
    const e={name:m.name||'系统',kind:m.kind||(m.role==='user'?'user':'content'),text:m.content||'',at:m.at||null,ms:m.ms||null};
    if(e.kind==='tool'){
      e.text=(e.text||'').replace(/^调用工具：/,'');
      const last=out[out.length-1];
      if(last && last.kind==='tool' && last.name===e.name){ last.text+='、'+(e.text||''); last.count=(last.count||1)+1; continue; }
      e.count=1;
    }
    out.push(e);
  }
  return out;
}
async function collabSaveTo(sid, log){
  if(!COLLAB.team||!sid) return;
  const s=COLLAB.sessions.find(x=>x.id===sid); if(!s) return;
  s.log=log; s.graph=COLLAB.graph; s.updated=Date.now();
  try{ localStorage.setItem(collabGraphKey(s.id),JSON.stringify(COLLAB.graph||[])); }catch(e){}
  if(s.ext) return;
  try{ await j('/api/sessions/'+encodeURIComponent(sid),{method:'PATCH',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({title:s.name,workspace:COLLAB.ws,messages:collabLogToMsgs(log),archived:!!s.archived})}); }catch(e){}
}
async function collabSave(){ if(COLLAB.sid) await collabSaveTo(COLLAB.sid, COLLAB.log); }
async function collabLoadSessions(){
  const d=await j('/api/sessions');
  let list=(d.sessions||[]).filter(s=>s.model===('team:'+COLLAB.team.id) && s.workspace===COLLAB.ws)
    .filter(s=>!((s.title||'').indexOf('<acp')===0));
  if(!list.length){
    const c=await j('/api/sessions',{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({title:'协作 1',workspace:COLLAB.ws,model:'team:'+COLLAB.team.id})});
    if(c.ok&&c.session) list=[c.session];
  }
  const full=[];
  for(const s of list){
    let ms=[]; let fs=[]; try{ const g=await j('/api/sessions/'+encodeURIComponent(s.id)); ms=(g.session&&g.session.messages)||[]; fs=(g.session&&g.session.files)||[]; }catch(e){}
    let gh=[]; try{ gh=JSON.parse(localStorage.getItem(collabGraphKey(s.id))||'[]'); }catch(e){}
    full.push({id:s.id,name:dispTitle(s.title)||'协作',ext:s.id.indexOf('ext-')===0,log:collabMsgsToLog(ms),graph:gh,files:fs,updated:s.updated,archived:!!s.archived});
  }
  COLLAB.sessions=full;
  if(!full.find(x=>x.id===COLLAB.sid)) COLLAB.sid=full.length?full[0].id:null;
  const cur=full.find(x=>x.id===COLLAB.sid);
  COLLAB.log=cur?cur.log:[]; COLLAB.graph=cur?(cur.graph||[]):[]; COLLAB.files=cur?(cur.files||[]):[];
}
async function openCollab(id){
  const t=TEAMS.find(x=>x.id===id)||{name:'团队',members:[],id:id};
  COLLAB={team:t,log:[],busy:false,tab:'chat',graph:[],sessions:[],sid:null,wfiles:[],files:[],wslist:[],es:null,drawer:false,
    ws:localStorage.getItem('moe.ws.'+id)||WS_DEFAULT,fold:{s:false,f:false},collapsed:{}};
  setView('collab');
  // 旧版 localStorage 协作会话迁移到后端（只迁一次）
  try{
    const mk='moe.collab.'+id, flag='moe.collab.migrated.'+id;
    if(!localStorage.getItem(flag)){
      const old=JSON.parse(localStorage.getItem(mk)||'[]');
      for(const os of old){
        if(!os || !os.log || !os.log.length) continue;
        const c=await j('/api/sessions',{method:'POST',headers:{'Content-Type':'application/json'},
          body:JSON.stringify({title:os.name||'旧协作',workspace:WS_DEFAULT,model:'team:'+id})});
        if(c.ok&&c.session){ await j('/api/sessions/'+encodeURIComponent(c.session.id),{method:'PATCH',headers:{'Content-Type':'application/json'},
          body:JSON.stringify({messages:collabLogToMsgs(os.log)})}); }
      }
      localStorage.setItem(flag,'1');
    }
  }catch(e){}
  try{ const w=await j('/api/workspaces'); COLLAB.wslist=(w.workspaces||[]).map(x=>x.name); COLLAB.wsroot=w.root||''; }catch(e){}
  try{ const m=await j('/api/team/ws'); if(m&&m[id]) COLLAB.ws=m[id]; }catch(e){}
  if(COLLAB.wslist.indexOf(COLLAB.ws)<0) COLLAB.ws=WS_DEFAULT;
  try{ await collabLoadSessions(); }catch(e){}
  COLLAB.forceScroll=true; renderCollab(); renderSessionFiles(); if(!new URLSearchParams(location.search).has('nolive')) collabLiveStart(id);
}
async function collabSwitchWs(name){
  if(!name) name=WS_DEFAULT;
  if(COLLAB.wslist.indexOf(name)<0){
    try{ await j('/api/workspace/create',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({name:name})});
      const w=await j('/api/workspaces'); COLLAB.wslist=(w.workspaces||[]).map(x=>x.name); COLLAB.wsroot=w.root||''; }catch(e){}
  }
  COLLAB.ws=name; try{ localStorage.setItem('moe.ws.'+COLLAB.team.id,name); }catch(e){}
  try{ await j('/api/team/ws',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({team:COLLAB.team.id,ws:name})}); }catch(e){}
  await collabLoadSessions(); renderCollab(); renderSessionFiles();
}
let WSB={path:'',sel:null,name:''};
async function workspaceSheet(){
  openSheet(`<h3>新建工作区</h3><div class="sub">选择一个文件夹作为工作区；工作区名称就是文件夹名，选好后点确定。</div>
    <div style="display:flex;align-items:center;gap:8px;margin:4px 0 10px">
      <button class="btn sm" id="wsb_up">上一级</button>
      <code id="wsb_path" style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:11px;color:var(--wx-sub)"></code>
      <button class="btn sm" id="wsb_newdir">新建文件夹</button>
    </div>
    <div id="wsb_newdir_box" style="display:none;align-items:center;gap:8px;margin-bottom:10px">
      <input id="wsb_newdir_name" placeholder="文件夹名" style="flex:1;height:30px;font-size:12px">
      <button class="btn sm pri" id="wsb_newdir_ok">创建</button>
    </div>
    <div id="wsb_list" style="height:44vh;overflow:auto;border:1px solid var(--wx-line);border-radius:10px;background:var(--wx-surface)"></div>
    <div class="sheet-foot"><button class="btn pri" id="wsb_ok">使用此文件夹</button><span id="wsb_name" style="font-size:11px;color:var(--wx-sub)"></span><button class="btn" onclick="closeSheet()">取消</button></div>`, 640);
  wxApplySheetTheme();
  const paint=async(path)=>{
    const d=await j('/api/fs/browse'+(path?'?path='+encodeURIComponent(path):''));
    if(!d.ok){ toast(d.say||'读取失败','err'); return; }
    WSB.path=d.path; WSB.sel=null; WSB.name=d.name;
    const bar=document.querySelector('#wsb_path'); if(bar) bar.textContent=d.path;
    const nm=document.querySelector('#wsb_name'); if(nm) nm.textContent='工作区名：'+d.name;
    const box=document.querySelector('#wsb_list');
    box.innerHTML=(d.dirs||[]).map(x=>`<div data-p="${esc(x.path)}" data-n="${esc(x.name)}" style="display:flex;align-items:center;gap:8px;padding:8px 12px;cursor:pointer;border-bottom:1px solid var(--wx-line);font-size:13px;color:var(--wx-text)">${icon('i-folder')}<span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(x.name)}</span><span style="font-size:10px;color:var(--wx-3)">双击进入</span></div>`).join('')||'<div style="padding:14px;color:var(--wx-sub);font-size:12px">没有子文件夹</div>';
    box.querySelectorAll('[data-p]').forEach(el=>{
      el.onclick=()=>{ box.querySelectorAll('[data-p]').forEach(x=>x.style.background=''); el.style.background='var(--wx-soft)'; WSB.sel=el.dataset.p;
        const b=document.querySelector('#wsb_ok'); if(b) b.textContent='使用「'+el.dataset.n+'」';
        const n2=document.querySelector('#wsb_name'); if(n2) n2.textContent='工作区名：'+el.dataset.n; };
      el.ondblclick=()=>paint(el.dataset.p);
    });
    const up=document.querySelector('#wsb_up'); if(up) up.onclick=()=>{ if(d.parent && d.parent!==d.path) paint(d.parent); };
    const ok=document.querySelector('#wsb_ok'); if(ok) ok.onclick=()=>createLink(WSB.sel||WSB.path);
    const nd=document.querySelector('#wsb_newdir'); if(nd) nd.onclick=()=>{ const b=document.querySelector('#wsb_newdir_box'); if(b){ b.style.display='flex'; const inp=document.querySelector('#wsb_newdir_name'); if(inp){ inp.value=''; inp.focus(); } } };
    const ndok=document.querySelector('#wsb_newdir_ok'); if(ndok) ndok.onclick=async()=>{
      const inp=document.querySelector('#wsb_newdir_name'); const name=(inp&&inp.value||'').trim(); if(!name) return;
      const r=await j('/api/fs/mkdir',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({parent:WSB.path,name})});
      if(!r.ok){ toast(r.say||'创建失败','err'); return; }
      const b=document.querySelector('#wsb_newdir_box'); if(b) b.style.display='none';
      await paint(r.path);
    };
    const inp2=document.querySelector('#wsb_newdir_name'); if(inp2) inp2.onkeydown=e=>{ if(e.key==='Enter'){ e.preventDefault(); if(ndok) ndok.click(); } };
  };
  const createLink=async(path)=>{
    const r=await j('/api/workspace/link',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({path})});
    if(!r.ok){ toast(r.say||'创建失败','err'); return; }
    closeSheet();
    try{ const w=await j('/api/workspaces'); COLLAB.wslist=(w.workspaces||[]).map(x=>x.name); }catch(e){}
    await collabSwitchWs(r.name);
    toast('工作区「'+r.name+'」已就绪','ok');
  };
  await paint('');
}
async function newCollabSession(){
  if(!COLLAB.team || COLLAB.busy) return;
  COLLAB.busy=true;
  try{
    const c=await j('/api/sessions',{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({title:'新会话',workspace:COLLAB.ws,model:'team:'+COLLAB.team.id})});
    if(!c.ok){ toast('新建会话失败','err'); return; }
    const s={id:c.session.id,name:c.session.title,ext:false,log:[],graph:[],updated:Date.now(),archived:false};
    COLLAB.sessions.unshift(s); COLLAB.sid=s.id; COLLAB.log=[]; COLLAB.graph=[]; COLLAB.files=[];
    renderCollab();
  } finally { COLLAB.busy=false; }
}
async function deleteCollabSession(id,ev){
  if(ev){ ev.preventDefault(); ev.stopPropagation(); }
  if(COLLAB.busy){ toast('回复中，先不要删除会话','warn'); return; }
  try{ if(document.querySelector('#sn_ctx')) document.querySelector('#sn_ctx').remove(); }catch(e){}
  const s=COLLAB.sessions.find(x=>x.id===id);
  openSheet(`<h3>删除会话</h3>
    <p class="sub" style="margin:6px 0 4px">「${esc((s&&s.name)||'这个会话')}」及其消息记录会被移除，不可恢复。</p>
    <div class="sheet-foot"><button class="btn dan" id="del_ok">删除</button>
      <button class="btn" onclick="closeSheet()">取消</button></div>`,560);
  document.querySelector('#del_ok').onclick=async()=>{
    closeSheet();
    try{ await j('/api/sessions/'+encodeURIComponent(id),{method:'DELETE'}); }catch(e){}
    COLLAB.sessions=COLLAB.sessions.filter(x=>x.id!==id);
    if(COLLAB.sid===id){ COLLAB.sid=COLLAB.sessions.length?COLLAB.sessions[0].id:null; const c=COLLAB.sessions[0]; COLLAB.log=c?c.log:[]; COLLAB.graph=c?(c.graph||[]):[]; COLLAB.files=c?(c.files||[]):[]; renderSessionFiles(); }
    renderCollab();
    toast('会话已删除','ok');
  };
}
function renameCollabSession(id){
  const s=COLLAB.sessions.find(x=>x.id===id); if(!s) return;
  const row=document.querySelector(`[data-sn="${id}"]`);
  const el=row&&row.querySelector('.wx-srow-name');
  if(!row||!el){ return; }
  const inp=document.createElement('input');
  inp.className='sn-rename'; inp.value=s.name||'';
  el.replaceWith(inp); inp.focus(); inp.select();
  let done=false;
  const commit=()=>{ if(done) return; done=true; const v=inp.value.trim(); if(v) s.name=v; collabSave(); renderCollab(); };
  inp.onblur=commit;
  inp.onkeydown=e=>{ if(e.key==='Enter'){ e.preventDefault(); inp.blur(); } if(e.key==='Escape'){ done=true; renderCollab(); } };
}
function snMenu(e,id){
  e.preventDefault();
  const old=document.querySelector('#sn_ctx'); if(old) old.remove();
  const d=document.createElement('div'); d.id='sn_ctx';
  d.style.cssText='position:fixed;z-index:9999;background:var(--wx-surface,#222);border:1px solid var(--wx-line,#444);border-radius:8px;padding:4px;box-shadow:none;min-width:110px';
  const ss=COLLAB.sessions.find(x=>x.id===id)||{};
  d.innerHTML=`<div id="sn_rn" style="padding:7px 10px;font-size:12px;cursor:pointer;border-radius:6px">重命名</div>
    <div id="sn_arc" style="padding:7px 10px;font-size:12px;cursor:pointer;border-radius:6px">${ss.archived?'取消归档':'归档'}</div>
    <div id="sn_del" style="padding:7px 10px;font-size:12px;cursor:pointer;border-radius:6px;color:#e06b6b">删除会话</div>`;
  d.style.left=Math.min(e.clientX, window.innerWidth-130)+'px'; d.style.top=Math.min(e.clientY, window.innerHeight-90)+'px';
  document.body.appendChild(d);
  const close=()=>{ d.remove(); document.removeEventListener('click',close); };
  setTimeout(()=>document.addEventListener('click',close),0);
  d.querySelector('#sn_rn').onclick=(ev2)=>{ ev2.stopPropagation(); d.remove(); renameCollabSession(id); };
  d.querySelector('#sn_arc').onclick=async(ev2)=>{ ev2.stopPropagation(); d.remove(); const ss=COLLAB.sessions.find(x=>x.id===id); if(!ss) return; ss.archived=!ss.archived; await collabSaveTo(id, ss.log||[]); renderCollab(); toast(ss.archived?'已归档':'已取消归档','ok'); };
  d.querySelector('#sn_del').onclick=(ev2)=>deleteCollabSession(id,ev2);
}
function cbDrawer(on){
  COLLAB.drawer=!!on;
  const d=document.querySelector('#cb_drawer'), sc=document.querySelector('#cb_scrim');
  if(d) d.classList.toggle('on',!!on); if(sc) sc.classList.toggle('on',!!on);
}
function wxTime(ts){
  if(!ts) return '';
  const d=new Date(ts*1000), now=new Date();
  const p=n=>String(n).padStart(2,'0');
  const same=d.toDateString()===now.toDateString();
  if(same) return p(d.getHours())+':'+p(d.getMinutes());
  return (d.getMonth()+1)+'月'+(d.getDate())+'日';
}
function collabPollStart(){
  clearInterval(COLLAB.poll);
  COLLAB.poll=setInterval(async()=>{
    if(VIEW!=='collab'||!COLLAB.team||COLLAB.busy) return;
    try{
      const w=await j('/api/workspaces');
      const names=(w.workspaces||[]).map(x=>x.name);
      if(names.join('|')!==(COLLAB.wslist||[]).join('|')){
        COLLAB.wslist=names;
        const wp=document.querySelector('#ws_pick');
        if(wp) wp.innerHTML=names.map(x=>`<option ${x===COLLAB.ws?'selected':''}>${esc(x)}</option>`).join('');
      }
      const m=await j('/api/team/ws');
      if(m && m[COLLAB.team.id] && m[COLLAB.team.id]!==COLLAB.ws){ await collabSwitchWs(m[COLLAB.team.id]); return; }
      const d=await j('/api/sessions');
      const list=(d.sessions||[]).filter(s=>s.model===('team:'+COLLAB.team.id) && s.workspace===COLLAB.ws)
        .filter(s=>s.count>0 || s.id===COLLAB.sid);
      if(list.map(s=>s.id).join(',')!==COLLAB.sessions.map(x=>x.id).join(',')){ await collabLoadSessions(); collabPaint(); renderSessionFiles(); }
    }catch(e){}
  },5000);
}
function renderCollab(){
  const t=COLLAB.team;
  if(!t){ $('#view').innerHTML=`<div class="page wx-page"><div class="wx"><div class="wx-empty"><b>先选择一个团队</b></div></div></div>`; return; }
  const wsOpts=[...new Set(COLLAB.wslist.length?COLLAB.wslist:[WS_DEFAULT])].map(x=>`<option ${x===COLLAB.ws?'selected':''}>${esc(x)}</option>`).join('');
  $('#view').innerHTML=`<div class="page wx-page wx-wide"><div class="wx" data-theme="${wxTheme()}">
    <div class="wx-chat-head">
      <button class="wx-iconbtn" id="cb_back" title="返回团队">${icon('i-chevron-left')}</button>
      <div class="wx-chat-title"><b>${esc(t.name)}</b><span>${(t.members||[]).length} 名成员</span></div>
      ${wxThemeBtn()}
      <button class="wx-iconbtn" id="cb_menu" title="成员、工作区、会话与文件">${icon('i-sidebar')}</button>
    </div>
    <div class="wx-tabs">
      <button class="wx-tab ${COLLAB.tab==='chat'?'on':''}" id="cb_tab_chat">群聊</button>
      <button class="wx-tab ${COLLAB.tab==='grid'?'on':''}" id="cb_tab_grid">编队</button>
    </div>
    <div class="wx-chat-body" id="cb_log"></div>
    <div class="wx-grid" id="cb_grid"></div>
    <div class="wx-compose" id="cb_compose"><input id="cb_in" placeholder="发消息…" autocomplete="off"><button class="wx-send" id="cb_send">发送</button></div>
    <div class="wx-scrim ${COLLAB.drawer?'on':''}" id="cb_scrim"></div>
    <aside class="wx-drawer ${COLLAB.drawer?'on':''}" id="cb_drawer">
      <div class="wx-drawer-head">团队详情<span style="flex:1"></span><button class="wx-iconbtn" id="cb_close">${icon('i-close')}</button></div>
      <div class="wx-drawer-body">
        <div class="wx-sec"><div class="wx-sec-h">成员</div><div id="cb_roster"></div></div>
        <div class="wx-sec"><div class="wx-sec-h">工作区<span class="sp"></span><button class="wx-iconbtn" id="ws_new" title="新建工作区">${icon('i-plus')}</button></div>
          <div class="wx-ws"><select id="ws_pick">${wsOpts}</select>
            <button class="wx-iconbtn" id="ws_open" title="打开工作区文件夹">📂</button></div>
          <div class="wx-ws-path" id="ws_path"></div></div>
        <div class="wx-sec"><div class="wx-sec-h">会话<span class="sp"></span><button class="wx-iconbtn" id="sn_arch" title="显示已归档">🗄</button><button class="wx-iconbtn" id="sn_new" title="新建会话">${icon('i-plus')}</button></div><div id="sn_list"></div></div>
        <div class="wx-sec"><div class="wx-sec-h">本会话文件<span class="sp"></span>
          <button class="wx-iconbtn" id="wsf_fold" title="收起/展开">${icon(COLLAB.fold&&COLLAB.fold.f?'i-chevron-right':'i-chevron-down')}</button>
          <button class="wx-iconbtn" id="ws_refresh" title="刷新">${icon('i-refresh')}</button></div>
          <div id="ws_files" style="${COLLAB.fold&&COLLAB.fold.f?'display:none':''}"></div></div>
      </div>
    </aside>
  </div></div>`;
  document.querySelector('#cb_back').onclick=()=>{ try{ if(COLLAB.es) COLLAB.es.close(); clearInterval(COLLAB.poll); }catch(e){} setView('teams'); };
  const wtb=document.querySelector('[data-wxtheme]'); if(wtb) wtb.onclick=wxThemeToggle;
  document.querySelector('#cb_menu').onclick=()=>cbDrawer(true);
  document.querySelector('#cb_close').onclick=()=>cbDrawer(false);
  document.querySelector('#cb_scrim').onclick=()=>cbDrawer(false);
  document.querySelector('#ws_refresh').onclick=()=>refreshSessionFiles();
  const wff=document.querySelector('#wsf_fold'); if(wff) wff.onclick=()=>{ COLLAB.fold.f=!COLLAB.fold.f; const box=document.querySelector('#ws_files'); if(box) box.style.display=COLLAB.fold.f?'none':''; wff.innerHTML=icon(COLLAB.fold.f?'i-chevron-right':'i-chevron-down'); };
  document.querySelector('#ws_new').onclick=()=>workspaceSheet();
  document.querySelector('#sn_new').onclick=(e)=>{ e.stopPropagation(); newCollabSession(); };
  const sarch=document.querySelector('#sn_arch'); if(sarch) sarch.onclick=(e)=>{ e.stopPropagation(); COLLAB.showArchived=!COLLAB.showArchived; renderCollab(); };
  const wp=document.querySelector('#ws_pick'); if(wp) wp.onchange=()=>collabSwitchWs(wp.value);
  const wop=document.querySelector('#ws_open'); if(wop) wop.onclick=()=>{ const base=(COLLAB.wsroot||'/data/apps/moestrata/workspace').replace(/\/$/,''); const p=(COLLAB.ws==='默认工作区'||!COLLAB.ws)?base:base+'/'+COLLAB.ws; nativeOpen(p); };
  const wsp=document.querySelector('#ws_path'); if(wsp){ const base=(COLLAB.wsroot||'/data/apps/moestrata/workspace').replace(/\/$/,''); wsp.textContent=(COLLAB.ws==='默认工作区'||!COLLAB.ws)?base:base+'/'+COLLAB.ws; }
  document.querySelector('#cb_tab_chat').onclick=()=>{ COLLAB.tab='chat'; collabPaint(); };
  document.querySelector('#cb_tab_grid').onclick=()=>{ COLLAB.tab='grid'; collabPaint(); };
  const send=document.querySelector('#cb_send'), inp=document.querySelector('#cb_in');
  const go=()=>{ const v=inp.value.trim(); if(v){ inp.value=''; collabSend(v); } };
  send.onclick=go; inp.onkeydown=e=>{ if(e.key==='Enter'&&!e.isComposing){ e.preventDefault(); go(); } };
  collabPaint(); renderSessionFiles(); if(!new URLSearchParams(location.search).has('nolive')) collabPollStart();
}
async function loadWorkspaceFiles(){
  const box=document.querySelector('#ws_files'); if(!box) return;
  try{
    const d=await j('/api/workspace/list?ws='+encodeURIComponent(COLLAB.ws||WS_DEFAULT));
    COLLAB.wfiles=(d.items||[]);
    renderWsFiles();
  }catch(e){ box.innerHTML='<div class="mut">读取失败</div>'; }
}
function renderWsFiles(){
  const box=document.querySelector('#ws_files'); if(!box) return;
  const rows=(COLLAB.wfiles||[]).filter(x=>{
    for(const h in (COLLAB.collapsed||{})){ if(COLLAB.collapsed[h] && x.rel.indexOf(h+'/')===0) return false; }
    return true;
  }).slice().sort((a,b)=>a.rel.localeCompare(b.rel,'zh'));
  box.innerHTML=rows.length?rows.map(x=>{
    const depth=(x.rel.match(/\//g)||[]).length;
    const isDir=!!x.dir;
    const iconId=isDir?(COLLAB.collapsed&&COLLAB.collapsed[x.rel]?'i-chevron-right':'i-chevron-down'):'i-file';
    const pad=16+depth*14;
    return `<div class="wx-file ${isDir?'wx-dir':''}" data-rel="${esc(x.rel)}" data-path="${esc(x.path)}" data-name="${esc(x.name)}" data-dir="${isDir?1:0}" style="padding-left:${pad}px">
      <svg class="ic"><use href="#${iconId}"/></svg><span style="min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(x.name)}</span></div>`;
  }).join(''):'<div style="padding:2px 16px 8px;font-size:11.5px;color:#b0b0b0">这个工作区还是空的</div>';
  box.querySelectorAll('[data-rel]').forEach(el=>el.onclick=()=>{
    const rel=el.dataset.rel;
    if(el.dataset.dir==='1'){ COLLAB.collapsed=COLLAB.collapsed||{}; COLLAB.collapsed[rel]=!COLLAB.collapsed[rel]; renderWsFiles(); }
    else previewFile(el.dataset.path, el.dataset.name);
  });
}
function nativeOpen(path){ fetch('/api/open?path='+encodeURIComponent(path)).catch(()=>{}); }
function fileMoreMenu(ev,path,name){
  ev.preventDefault(); ev.stopPropagation();
  const old=document.querySelector('#file_menu'); if(old) old.remove();
  const d=document.createElement('div'); d.id='file_menu';
  d.style.cssText='position:fixed;z-index:10000;background:var(--wx-surface,#222);border:1px solid var(--wx-line,#444);border-radius:8px;padding:4px;min-width:150px;box-shadow:none';
  const item=(id,txt)=>`<div id="${id}" style="padding:7px 10px;font-size:12px;cursor:pointer;border-radius:6px;color:var(--wx-text,#eee)">${txt}</div>`;
  d.innerHTML=item('fm_default','用默认程序打开')+item('fm_browser','在浏览器打开')+item('fm_dir','打开所在文件夹')+item('fm_copy','复制路径');
  d.style.left=Math.min(ev.clientX, window.innerWidth-170)+'px'; d.style.top=Math.min(ev.clientY, window.innerHeight-160)+'px';
  document.body.appendChild(d);
  const close=()=>{ d.remove(); document.removeEventListener('click',close); };
  setTimeout(()=>document.addEventListener('click',close),0);
  d.querySelector('#fm_default').onclick=()=>{ nativeOpen(path); close(); };
  d.querySelector('#fm_browser').onclick=()=>{ window.open(API+'/api/preview?path='+encodeURIComponent(path),'_blank'); close(); };
  d.querySelector('#fm_dir').onclick=()=>{ const dir=path.slice(0,path.lastIndexOf('/')); nativeOpen(dir); close(); };
  d.querySelector('#fm_copy').onclick=()=>{ try{ navigator.clipboard.writeText(path); toast('路径已复制','ok'); }catch(e){} close(); };
}
async function previewFile(path,name){
  const ext=(name.split('.').pop()||'').toLowerCase();
  const url=API+'/api/file?path='+encodeURIComponent(path);
  const purl=API+'/api/preview?path='+encodeURIComponent(path);
  const nativeBtn=`<button class="btn" id="pf_native">打开</button><button class="btn" id="pf_more" title="其他打开方式">⌄</button>`;
  const bindNative=()=>{ const b=document.querySelector('#pf_native'); if(b) b.onclick=()=>nativeOpen(path); const m=document.querySelector('#pf_more'); if(m) m.onclick=(e)=>fileMoreMenu(e,path,name); };
  if(['html','htm'].includes(ext)){
    openSheet(`<h3>${esc(name)}</h3>
      <iframe src="${purl}" sandbox="allow-scripts" style="width:100%;height:62vh;border:1px solid var(--line);border-radius:8px;background:#fff;margin-top:8px"></iframe>
      <div class="sheet-foot">${nativeBtn}<button class="btn" onclick="closeSheet()">关闭</button></div>`, 1000);
    bindNative(); return;
  }
  if(['png','jpg','jpeg','webp','gif','mp4','webm','mp3','wav','pdf'].includes(ext)){
    openSheet(`<h3>${esc(name)}</h3><div style="text-align:center;margin-top:10px">${['mp4','webm'].includes(ext)?`<video src="${url}" controls style="max-width:100%;max-height:60vh"></video>`:(['mp3','wav'].includes(ext)?`<audio src="${url}" controls style="width:100%"></audio>`:(ext==='pdf'?`<iframe src="${API}/api/preview?path=${encodeURIComponent(path)}" style="width:100%;height:60vh;border:1px solid var(--line);border-radius:8px;background:#fff"></iframe>`:`<img src="${url}" style="max-width:100%;max-height:60vh">`))}</div>
      <div class="sheet-foot">${nativeBtn}<button class="btn" onclick="closeSheet()">关闭</button></div>`);
    bindNative();
  } else {
    const r=await fetch(url); const t=await r.text();
    openSheet(`<h3>${esc(name)}</h3><pre style="max-height:60vh;overflow:auto;white-space:pre-wrap;font-size:12px">${esc(t.slice(0,20000))}</pre>
      <div class="sheet-foot">${nativeBtn}<button class="btn" onclick="closeSheet()">关闭</button></div>`);
    bindNative();
  }
}
function renderSessionFiles(){
  const s=COLLAB.sessions.find(x=>x.id===COLLAB.sid);
  const files=(s&&s.files)||COLLAB.files||[];
  COLLAB.files=files;
  COLLAB.wfiles=files.map(p=>({path:p,name:p.split('/').pop(),rel:p.split('/').slice(-2).join('/'),dir:false}));
  renderWsFiles();
}
async function refreshSessionFiles(){
  try{ await collabLoadSessions(); }catch(e){}
  renderSessionFiles(); collabPaint();
}
function wsFilePath(rel){
  const root=(COLLAB.wsroot||'/data/apps/moestrata/workspace').replace(/\/$/,'');
  const base=(COLLAB.ws==='默认工作区'||!COLLAB.ws)? root : root+'/'+COLLAB.ws;
  return rel.startsWith('/')? rel : base+'/'+rel.replace(/^\//,'');
}
function linkifyTeamText(raw){
  const re=/(\/[\w\-\u4e00-\u9fa5.\/]+|[\w\-\u4e00-\u9fa5.]+\.(?:html?|md|txt|json|py|js|css|png|jpe?g|webp|gif|mp4|webm|pdf|zip))/g;
  let out='', last=0, m;
  while((m=re.exec(raw))){
    out+=esc(raw.slice(last,m.index));
    const tok=m[0];
    const isDir=tok.endsWith('/');
    const path=wsFilePath(tok);
    const name=tok.split('/').filter(Boolean).pop()||tok;
    out+=`<a class="flink" data-path="${esc(path)}" data-name="${esc(name)}" data-dir="${isDir?1:0}">${esc(tok)}</a>`;
    last=m.index+tok.length;
  }
  out+=esc(raw.slice(last));
  return out;
}
function nearBottom(el, margin=56){ return !el || (el.scrollHeight - el.scrollTop - el.clientHeight) < margin; }
let collabPaintRaf=0;
function collabPaintSoon(){ if(collabPaintRaf) return; collabPaintRaf=requestAnimationFrame(()=>{ collabPaintRaf=0; collabPaint(); }); }
function logCtxMenu(e,a,b){
  e.preventDefault();
  const old=document.querySelector('#log_ctx'); if(old) old.remove();
  const d=document.createElement('div'); d.id='log_ctx';
  d.style.cssText='position:fixed;z-index:10001;background:var(--wx-surface,#222);border:1px solid var(--wx-line,#444);border-radius:8px;padding:4px;min-width:150px;box-shadow:none';
  const item=(id,txt,color)=>`<div id="${id}" style="padding:7px 10px;font-size:12px;cursor:pointer;border-radius:6px;${color?'color:'+color:''}">${txt}</div>`;
  const isUser=a>=0&&a<COLLAB.log.length&&COLLAB.log[a].kind==='user';
  d.innerHTML=(a>=0?item('lm_del','删除这条'):'')+(isUser?item('lm_rec','撤回（含后续回复）'):'')+item('lm_all','清空全部消息','#e06b6b');
  d.style.left=Math.min(e.clientX, window.innerWidth-170)+'px'; d.style.top=Math.min(e.clientY, window.innerHeight-150)+'px';
  document.body.appendChild(d);
  const close=()=>{ d.remove(); document.removeEventListener('click',close); };
  setTimeout(()=>document.addEventListener('click',close),0);
  const del=d.querySelector('#lm_del');
  if(del) del.onclick=()=>{ close(); COLLAB.log.splice(a,b-a); collabSave(); collabPaint(); };
  const rec=d.querySelector('#lm_rec');
  if(rec) rec.onclick=()=>{ close(); let end=a+1; while(end<COLLAB.log.length&&COLLAB.log[end].kind!=='user') end++; const text=COLLAB.log[a].text||''; COLLAB.log.splice(a,end-a); const inp=document.querySelector('#cb_in'); if(inp){ inp.value=text; inp.focus(); } collabSave(); collabPaint(); };
  d.querySelector('#lm_all').onclick=()=>{ close(); COLLAB.log=[]; COLLAB.graph=[]; collabSave(); collabPaint(); };
}

function collabPaint(){
  const t=COLLAB.team; if(!t) return;
  const snl=document.querySelector('#sn_list');
  if(snl){
    snl.innerHTML=COLLAB.sessions.filter(x=>COLLAB.showArchived?x.archived:!x.archived).map(x=>`<div class="wx-srow ${x.id===COLLAB.sid?'on':''}" data-sn="${esc(x.id)}">
      <span class="wx-srow-name">${esc(x.name)}</span><span class="wx-srow-time">${wxTime(x.updated)}</span></div>`).join('')||'<div style="padding:2px 16px 8px;font-size:11.5px;color:#b0b0b0">暂无会话</div>';
    snl.querySelectorAll('[data-sn]').forEach(el=>{
      el.onclick=()=>{ if(COLLAB.busy){ toast('回复还没结束，先不要切换会话','warn'); return; } const x=COLLAB.sessions.find(y=>y.id===el.dataset.sn); if(!x) return; COLLAB.sid=x.id; COLLAB.log=x.log||[]; COLLAB.graph=x.graph||[]; COLLAB.files=x.files||[]; COLLAB.forceScroll=true; renderSessionFiles(); collabPaint(); };
      el.oncontextmenu=(ev)=>snMenu(ev,el.dataset.sn);
      el.ondblclick=(ev)=>{ ev.preventDefault(); renameCollabSession(el.dataset.sn); };
    });
  }
  const roster=document.querySelector('#cb_roster');
  if(roster) roster.innerHTML=(t.members||[]).map((m,i)=>{
    const nm=m.name||('成员'+(i+1)); const rs=(m.roles||[]).map(roleLabel).join(' / ')||'未分工';
    const md=m.mode==='think'?'偏思考':m.mode==='execute'?'偏执行':'思考+执行';
    const wt=(typeof m.weight==='number'?m.weight:50);
    const dot=COLLAB.busy?'var(--wx-green)':'var(--wx-line)';
    const lead=m.leader?'★ ':'';
    return `<div class="wx-mrow"><span class="wx-ava">${esc(m.avatar||'🤖')}</span>
      <div style="flex:1;min-width:0"><div class="wx-mrow-n">${lead}${esc(nm)}</div><div class="wx-mrow-r">${esc(rs)} · ${md} ${wt}%</div></div>
      <span class="wx-dot" style="background:${dot}"></span></div>`;
  }).join('');
  const isGrid=COLLAB.tab==='grid';
  const log=document.querySelector('#cb_log'), grid=document.querySelector('#cb_grid'), comp=document.querySelector('#cb_compose');
  if(log) log.style.display=isGrid?'none':'';
  if(comp) comp.style.display=isGrid?'none':'';
  if(grid) grid.classList.toggle('on',isGrid);
  const tc=document.querySelector('#cb_tab_chat'), tg=document.querySelector('#cb_tab_grid');
  if(tc) tc.classList.toggle('on',!isGrid); if(tg) tg.classList.toggle('on',isGrid);
  if(isGrid){
    if(!grid) return;
    grid.innerHTML=(t.members||[]).map((m,i)=>{
      const nm=m.name||('成员'+(i+1)); const rs=(m.roles||[]).map(roleLabel).join(' / ')||'未分工';
      const mine=(COLLAB.graph||[]).filter(x=>(x.worker||'')===nm);
      const tasks=mine.map(x=>`<div class="wx-task ${x.done?'done':''}"><i></i><span>${esc(x.title||'任务')}</span></div>`).join('');
      return `<div class="wx-agent"><div class="wx-agent-h"><span class="wx-ava">${esc(m.avatar||'🤖')}</span>
        <div><div class="wx-agent-n">${esc(nm)}</div><div class="wx-agent-r">${esc(rs)}</div></div>
        <span style="flex:1"></span><i style="width:7px;height:7px;border-radius:50%;background:${COLLAB.busy?'var(--wx-green)':'var(--wx-line)'}"></i></div>
        <div class="wx-agent-tasks">${tasks||'<span style="color:#b0b0b0">待命</span>'}</div></div>`;
    }).join('');
    return;
  }
  if(!log) return;
  const avaOf=(nm)=>{ const mm=(t.members||[]).find(x=>(x.name||'')===nm); return mm?mm.avatar:'🤖'; };
  const empty=`<div class="wx-empty" style="height:100%"><div style="font-size:34px;opacity:.55">🤝</div><b>开始一段团队协作</b><span>成员会拆解任务、并行执行、校验合并</span></div>`;
  const L=COLLAB.log;
  let html='';
  for(let i=0;i<L.length;){
    const x=L[i];
    if(x.kind==='user'){
      html+=`<div class="wx-msg me" data-mi="${i}"><div class="wx-ava-s">🙂</div><div class="wx-msg-main"><div class="wx-bub">${linkifyTeamText(x.text)}</div></div></div>`;
      i++; continue;
    }
    if(x.kind==='reason'||x.kind==='tool'){
      const name=x.name||'团队';
      let j=i; const items=[];
      while(j<L.length && (L[j].kind==='reason'||L[j].kind==='tool') && (L[j].name||'团队')===name){ items.push({...L[j],idx:j}); j++; }
      const toolN=items.filter(t=>t.kind==='tool').reduce((a,t)=>a+(t.count||1),0);
      const running=items.some(t=>t.kind==='tool'&&t.status==='run');
      const failed=items.some(t=>t.kind==='tool'&&t.status==='fail');
      const label=['思考过程', toolN?('工具 '+toolN+' 次'):'', failed?'有失败':''].filter(Boolean).join(' · ');
      const open = COLLAB.busy && j>=L.length;
      const ico=t=> t.kind!=='tool'? '' : (t.status==='run'? '<i class="tool-spin"></i>' : (t.status==='fail'? '<i class="tool-err">✕</i>' : '<i class="tool-ok"></i>'));
      html+=`<div class="wx-work" data-mi="${i}" data-mj="${j}"><details ${open?'open':''}><summary>${running?'<i class="tool-spin"></i>':''}${esc(avaOf(name))} ${esc(name)} · ${esc(label)}</summary>
        <div class="wx-work-body">${items.map(t=>`<div class="w-line${t.kind==='tool'?' tool-line':''}">${ico(t)}${esc(t.kind==='tool'?(t.text||''):t.text)}</div>`).join('')}</div></details></div>`;
      i=j; continue;
    }
    html+=`<div class="wx-msg" data-mi="${i}"><div class="wx-ava-s">${esc(avaOf(x.name))}</div><div class="wx-msg-main">
      <div class="wx-name">${esc(x.name||'团队')}</div>
      <div class="wx-bub">${linkifyTeamText(x.text)}</div>
      ${x.at? `<div class="wx-meta">${new Date(x.at).toLocaleTimeString('zh-CN',{hour:'2-digit',minute:'2-digit'})}${x.ms?(' · 耗时 '+(x.ms>=60000? Math.floor(x.ms/60000)+' 分 '+Math.round((x.ms%60000)/1000)+' 秒' : (x.ms/1000).toFixed(1)+' 秒')):''}</div>`:''}</div></div>`;
    i++;
  }
  const files=(COLLAB.files||[]);
  if(files.length){
    html+=`<div class="wx-outputs"><div class="wx-outputs-h">生成的文件 · ${files.length}</div>
      ${files.map(f=>{ const n=f.split('/').pop(); const ext=(n.split('.').pop()||'').toLowerCase();
        const ic=['png','jpg','jpeg','webp','gif'].includes(ext)?'🖼':(['mp4','webm'].includes(ext)?'🎬':'📄');
        const rel=f.split('/').slice(-2).join('/');
        const isImg=['png','jpg','jpeg','webp','gif'].includes(ext);
        return `<div class="wx-out" data-file="${esc(f)}" data-name="${esc(n)}" title="${esc(f)}">
          ${isImg? `<img class="wx-out-thumb" src="${API}/api/file?path=${encodeURIComponent(f)}" alt="">` : `<span class="wx-out-ic">${ic}</span>`}
          <span style="flex:1;min-width:0"><div class="wx-out-n">${esc(n)}</div><div class="wx-out-p">${esc(rel)}</div></span>
          <button class="wx-out-open" data-prevf="${esc(f)}" data-n="${esc(n)}">预览</button>
          <button class="wx-out-open" data-openf="${esc(f)}">打开</button>
          <button class="wx-out-more" data-moref="${esc(f)}" data-n="${esc(n)}" title="其他打开方式">⌄</button></div>`; }).join('')}
    </div>`;
  }
  const prevTop=log.scrollTop;
  const stick=nearBottom(log) || COLLAB.forceScroll;
  log.innerHTML=html||empty;
  log.querySelectorAll('[data-delidx]').forEach(b=>b.onclick=()=>{ COLLAB.log.splice(+b.dataset.delidx,1); collabSave(); collabPaint(); });
  log.querySelectorAll('.flink').forEach(a=>a.onclick=(e)=>{ e.preventDefault(); const p=a.dataset.path; if(a.dataset.dir==='1') fetch('/api/open?path='+encodeURIComponent(p)).catch(()=>{}); else previewFile(p, a.dataset.name); });
  log.querySelectorAll('[data-file]').forEach(el=>el.onclick=(e)=>{ if(e.target.closest('[data-openf]')||e.target.closest('[data-moref]')||e.target.closest('[data-prevf]')) return; previewFile(el.dataset.file, el.dataset.name); });
  log.querySelectorAll('[data-prevf]').forEach(b=>b.onclick=(e)=>{ e.stopPropagation(); previewFile(b.dataset.prevf, b.dataset.n); });
  log.querySelectorAll('[data-openf]').forEach(b=>b.onclick=(e)=>{ e.stopPropagation(); nativeOpen(b.dataset.openf); });
  log.querySelectorAll('[data-moref]').forEach(b=>b.onclick=(e)=>fileMoreMenu(e,b.dataset.moref,b.dataset.n));
  log.oncontextmenu=(e)=>{
    const w=e.target.closest('.wx-work'), m=e.target.closest('.wx-msg');
    if(w) logCtxMenu(e,+w.dataset.mi,+w.dataset.mj);
    else if(m) logCtxMenu(e,+m.dataset.mi,+m.dataset.mi+1);
    else logCtxMenu(e,-1,0);
  };
  if(stick) log.scrollTop=log.scrollHeight; else log.scrollTop=prevTop;
  COLLAB.forceScroll=false;
}
async function collabSend(text){
  if(COLLAB.busy||!COLLAB.team||!COLLAB.sid) return; COLLAB.busy=true;
  const sendSid=COLLAB.sid; COLLAB.forceScroll=true;
  { const s=COLLAB.sessions.find(x=>x.id===COLLAB.sid);
    if(s && (/^(新会话|协作\s*\d*)$/.test((s.name||'').trim()))){ s.name=text.slice(0,24); } }
  COLLAB.log.push({name:'我',text,kind:'user'}); collabPaint();
  const t=COLLAB.team;
  try{
    const r=await fetch(API+'/api/chat',{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({instance:'team:'+t.id,messages:[{role:'user',content:text}],stream:true})});
    if(!r.ok) throw new Error('HTTP '+r.status);
    const rd=r.body.getReader(), dec=new TextDecoder(); let buf='';
    while(true){ const {value,done}=await rd.read(); if(done) break;
      buf+=dec.decode(value,{stream:true});
      const parts=buf.split('\n\n'); buf=parts.pop()||'';
      for(const p of parts){ const line=p.trim(); if(!line.startsWith('data:')) continue;
        const d=line.slice(5).trim(); if(!d||d==='[DONE]') continue;
        let jj; try{ jj=JSON.parse(d); }catch(e){ continue; }
        if(jj.moestrata_stats){
          let t=null;
          for(let k=COLLAB.log.length-1;k>=0;k--){ if(COLLAB.log[k].kind==='content'){ t=COLLAB.log[k]; break; } }
          if(t){ t.at=Date.now(); t.ms=Number(jj.moestrata_stats.predicted_ms||0); collabPaint(); }
          continue;
        }
        if(jj.moestrata_team){
          const ev=jj.moestrata_team;
          if(ev.phase==='graph'&&Array.isArray(ev.tasks)) COLLAB.graph=ev.tasks;
          if(ev.phase==='node_done') COLLAB.graph=COLLAB.graph.map(x=>x.title===ev.title?Object.assign({},x,{done:true}):x);
          if(ev.phase==='member_start'){
            COLLAB.log.push({name:ev.member||'成员',kind:'reason',text:'开始执行：'+((ev.title)||'任务')});
          }
          if(ev.phase==='tool_start'){
            const args=String(ev.args||'').replace(/\s+/g,' ').slice(0,120);
            COLLAB.log.push({name:ev.member||'成员',kind:'tool',count:1,status:'run',callId:ev.call_id||'',text:`${ev.tool||'工具'} ${args}`});
          }
          if(ev.phase==='tool'){
            const args=String(ev.args||'').replace(/\s+/g,' ').slice(0,120);
            const res=String(ev.summary||ev.result||'').replace(/\s+/g,' ').slice(0,120);
            let t=null;
            for(let k=COLLAB.log.length-1;k>=0;k--){ const x=COLLAB.log[k]; if(x.kind==='tool'&&x.status==='run'&&(!ev.call_id||x.callId===ev.call_id)){ t=x; break; } }
            if(t){ t.status=ev.ok===false?'fail':'ok'; t.text=`${ev.tool||'工具'} ${args}${res?' → '+res:''}`; }
            else COLLAB.log.push({name:ev.member||'成员',kind:'tool',count:1,status:ev.ok===false?'fail':'ok',callId:ev.call_id||'',text:`${ev.tool||'工具'} ${args}${res?' → '+res:''}`});
          }
          collabPaint(); continue;
        }
        const name=jj.member||'团队'; const delta=(jj.choices&&jj.choices[0]&&jj.choices[0].delta)||{};
        const pushTok=(kind,txt)=>{
          const last=COLLAB.log[COLLAB.log.length-1];
          if(last && last.name===name && last.kind===kind){ last.text+=txt; }
          else COLLAB.log.push({name,text:txt,kind});
        };
        if(delta.reasoning_content){ pushTok('reason',delta.reasoning_content); }
        if(delta.content){ pushTok('content',delta.content); }
        if(delta.reasoning_content||delta.content) collabPaintSoon();
      }
    }
  }catch(e){ COLLAB.log.push({name:'系统',text:'失败：'+e.message}); }
  COLLAB.busy=false;
  if(COLLAB.sid===sendSid){ await collabSaveTo(sendSid, COLLAB.log); }
  try{ await refreshSessionFiles(); }catch(e){}
  collabPaint();
}
function collabLiveStart(teamId){
  try{ if(COLLAB.es) COLLAB.es.close(); }catch(e){}
  if(!window.EventSource) return;
  const es=new EventSource(API+'/api/team/live'); COLLAB.es=es;
  es.onmessage=(e)=>{
    let j; try{ j=JSON.parse(e.data); }catch(err){ return; }
    if(!j || j.kind==='hello') return;
    if(!COLLAB.team || j.team_id!==COLLAB.team.id) return;
    if(j.kind==='session'){
      if(j.ws && j.ws!==COLLAB.ws){ collabSwitchWs(j.ws); return; }
      let s=COLLAB.sessions.find(x=>x.id===j.session);
      if(!s && COLLAB.ws===WS_DEFAULT){
        s={id:j.session,name:dispTitle(j.title),ext:true,log:[],graph:[],updated:Date.now()};
        COLLAB.sessions.unshift(s);
      }
      collabPaint(); return;
    }
    let s=COLLAB.sessions.find(x=>x.id===j.session);
    if(!s) return;
    if(j.kind==='delta'){
      const last=s.log[s.log.length-1];
      if(last && last.name===j.member && last.kind==='content') last.text+=j.text;
      else s.log.push({name:j.member,text:j.text,kind:'content'});
    } else if(j.kind==='tool'){
      const names=(j.calls||[]).map(c=>(c.function&&c.function.name)||c.name||'').filter(Boolean).join(', ');
      if(names){
        const last=s.log[s.log.length-1];
        if(last && last.kind==='tool' && last.name===j.member){ last.text+='、'+names; last.count=(last.count||1)+1; }
        else s.log.push({name:j.member,text:names,kind:'tool',count:1});
      }
      setTimeout(refreshSessionFiles,900);
    } else if(j.kind==='member_start'){
      COLLAB.busy=true;
    } else if(j.kind==='member_offline'){
      s.log.push({name:'系统',text:(j.member||'成员')+' 实例不可用',kind:'reason'});
    } else if(j.kind==='graph' && Array.isArray(j.tasks)){
      const g=s.graph||[];
      for(const tk of j.tasks){ const i=g.findIndex(x=>x.worker===tk.worker); if(i>=0) g[i]=Object.assign({},g[i],tk); else g.push(Object.assign({},tk)); }
      s.graph=g;
    } else if(j.kind==='done'){
      COLLAB.busy=false;
      s.graph=(s.graph||[]).map(tk=>Object.assign({},tk,{done:true}));
      setTimeout(refreshSessionFiles,900);
    }
    s.updated=Date.now();
    if(COLLAB.sid===s.id){ COLLAB.log=s.log; COLLAB.graph=s.graph||[]; }
    if(j.kind==='delta'){ if(!COLLAB._liveT){ COLLAB._liveT=setTimeout(()=>{COLLAB._liveT=null; collabPaint();},120); } }
    else collabPaint();
  };
}
const WX_THEME_KEY='moe.wx.theme';
function wxTheme(){ try{ const q=new URLSearchParams(location.search).get('wx'); if(q==='light'||q==='dark') return q; }catch(e){} try{ return localStorage.getItem(WX_THEME_KEY)||'dark'; }catch(e){ return 'dark'; } }
function wxThemeToggle(){ try{ localStorage.setItem(WX_THEME_KEY, wxTheme()==='dark'?'light':'dark'); }catch(e){} if(VIEW==='collab') renderCollab(); else renderTeams(); }
function wxThemeBtn(){ return `<button class="wx-iconbtn" data-wxtheme title="切换深浅色">${icon(wxTheme()==='dark'?'i-sun':'i-moon')}</button>`; }
function wxMemberMeta(m){
  const rs=(m.roles||[]).map(roleLabel).join(' / ')||'未分工';
  const md=m.mode==='think'?'偏思考':m.mode==='execute'?'偏执行':'思考+执行';
  const wt=(typeof m.weight==='number'?m.weight:50);
  const tags=(m.tags||[]).join('、');
  return `${rs} · ${md} · ${wt}%${tags?' · '+tags:''}`;
}
let TEAM_SEL=null;
function renderTeams(){
  const T=TEAMS||[];
  if(!TEAM_SEL || !T.find(x=>x.id===TEAM_SEL)) TEAM_SEL=T.length?T[0].id:null;
  const sel=T.find(x=>x.id===TEAM_SEL);
  const rows=T.map(t=>{
    const ms=t.members||[];
    const avas=ms.slice(0,3).map(m=>`<span class="wx-ava">${esc(m.avatar||'🤖')}</span>`).join('');
    const lead=(ms.find(m=>m.leader)||{}).name;
    const sub=ms.length?`${ms.length} 人${lead?' · 领导 '+lead:''}`:'还没有成员';
    return `<div class="wx-row ${t.id===TEAM_SEL?'on':''}" data-sel="${esc(t.id)}">
      <div class="wx-ava-stack">${avas||'<span class="wx-ava">🤖</span>'}</div>
      <div class="wx-row-main"><div class="wx-row-name">${esc(t.name)}</div><div class="wx-row-sub">${esc(sub)}</div></div>
      <svg class="ic wx-chev"><use href="#i-chevron-right"/></svg></div>`;
  }).join('');
  let detail='';
  if(sel){
    const ms=sel.members||[];
    const lead=ms.find(m=>m.leader);
    detail=`<div class="wx-detail">
      <button class="wx-iconbtn" id="team_edit_top" title="编辑团队" style="position:absolute;top:12px;right:12px">${icon('i-sliders')}</button>
      <div class="wx-ava-stack" style="gap:0">${ms.slice(0,3).map(m=>`<span class="wx-ava" style="width:64px;height:64px;font-size:32px;border:3px solid var(--wx-bg);border-radius:12px;margin-left:-16px">${esc(m.avatar||'🤖')}</span>`).join('')||'<span class="wx-ava">🤖</span>'}</div>
      <h2>${esc(sel.name)}</h2>
      <div class="wx-sub2">${ms.length} 名成员${lead?' · 领导 '+esc(lead.name||''):''}</div>
      <div class="wx-member-list">${ms.map(m=>`<div class="wx-member-row"><span class="wx-ava">${esc(m.avatar||'🤖')}</span>
        <div style="flex:1;min-width:0"><div>${m.leader?'<span style="color:var(--wx-green)">★</span> ':''}${esc(m.name||m.source)}</div><div class="wx-member-meta">${esc(wxMemberMeta(m))}</div></div></div>`).join('')||'<div class="wx-member-row" style="color:var(--wx-sub)">还没有成员</div>'}</div>
      <div class="wx-detail-actions">
        <button class="wx-btn" data-collab="${esc(sel.id)}">进入工作站</button>
      </div>
    </div>`;
  } else {
    detail=`<div class="wx-detail"><div class="wx-empty" style="height:auto"><b>还没有团队</b><span>把本地实例和云端 API 组成一个团队</span><span class="wx-link" id="team_new2">新建团队</span></div></div>`;
  }
  $('#view').innerHTML=`<div class="page wx-page"><div class="wx wx-split" data-theme="${wxTheme()}">
    <aside class="wx-side">
      <div class="wx-side-head"><h1>AI 团队</h1>${wxThemeBtn()}<button class="wx-iconbtn" id="team_new" title="新建团队">${icon('i-plus')}</button></div>
      <div class="wx-list">${rows||'<div class="wx-empty" style="height:auto;padding:40px 0"><b>还没有团队</b><span class="wx-link" id="team_new3">新建团队</span></div>'}</div>
    </aside>
    ${detail}
  </div></div>`;
  const nb=document.querySelector('#team_new'); if(nb) nb.onclick=()=>teamSheet();
  ['#team_new2','#team_new3'].forEach(q=>{ const b=document.querySelector(q); if(b) b.onclick=()=>teamSheet(); });
  const tb=document.querySelector('[data-wxtheme]'); if(tb) tb.onclick=wxThemeToggle;
  document.querySelectorAll('[data-sel]').forEach(el=>el.onclick=()=>{ TEAM_SEL=el.dataset.sel; renderTeams(); });
  const cb=document.querySelector('.wx-detail [data-collab]'); if(cb) cb.onclick=()=>openCollab(cb.dataset.collab);
  const et=document.querySelector('#team_edit_top'); if(et) et.onclick=()=>teamSheet(sel.id);
}
function renderModels(){
  const cards=INST.map(m=>{
    const modelPath=m.model||'';
    return `<div class="card">
      <div class="card-head"><div class="title-row"><span class="dot ${m.alive?'on':'off'}"></span>
        <h3>${esc(m.name||m.id)}</h3><span class="tag">${esc(m.engine||'—')}</span>
        ${m.alive?'<span class="tag ok">在线</span>':'<span class="tag no">离线</span>'}</div>
        <code class="id-chip" title="${esc(m.id)}">${esc(m.id)}</code></div>
      <div class="meta-grid">
        <span><i>地址</i><b>${esc(m.url||'—')}</b></span>
        <span><i>上下文</i><b>${ctxText(m.ctx)}</b></span>
        <span><i>KV</i><b>${esc(m.kv||'—')}</b></span>
        <span><i>显卡</i><b>${esc(m.gpu||'—')}</b></span>
      </div>
      <div class="model-path">${esc(modelPath||'没有记录权重路径')}</div>
      <div class="btn-row">
        <button class="btn sm pri" data-tune="${esc(m.id)}">${icon('i-spark')}一键优化</button>
        <button class="btn sm" data-deep="${esc(m.id)}">${icon('i-cpu')}深度调优</button>
        <button class="btn sm" data-detail="${esc(m.id)}">${icon('i-sliders')}详情 / 调参</button>
        <button class="btn sm" data-prev="${esc(m.id)}">预览命令</button>
        <button class="btn sm" data-start="${esc(m.id)}">${icon('i-play')}拉起</button>
        <button class="btn sm" data-stop="${esc(m.id)}">停止</button>
        <span class="sp"></span>
        <button class="btn sm dan" data-rm="${esc(m.id)}">${icon('i-trash')}删除</button>
      </div>
      <pre class="cmd" id="pv_${esc(m.id)}" style="display:none"></pre></div>`;
  }).join('');
  $('#view').innerHTML=`<div class="page">
    ${pageHead('本地模型','实例由 MoeStrata 直接托管：参数在这里生成，拉起后等 /health 就绪。')}
    <div class="card card-accent">
      <div class="hero-row"><div class="hero-ic">${icon('i-rocket')}</div>
        <div style="min-width:0;flex:1"><h3>一键部署</h3>
          <p class="mut sm" style="margin-top:3px">不想看参数就点这里：自动挑引擎、自动算参数、自动拉起。</p></div></div>
      <div class="inline-form"><input id="qd_path" placeholder="模型文件路径，例如 /data/models-gguf/xxx.gguf" style="flex:1;min-width:260px">
        <button class="btn pri" id="qd_go">${icon('i-bolt')}一键部署</button>
        <button class="btn" id="qd_hint">不知道填什么？</button></div>
      <div class="mut sm" id="qd_msg" style="margin-top:8px"></div>
    </div>
    <div class="sec-head">已登记实例<span class="count">${INST.length}</span></div>
    ${cards||emptyState('i-layers','还没有实例','用上面的一键部署登记第一个模型，或到「部署」页手动填写引擎地址。')}
    <div class="card" style="margin-top:14px"><div class="card-head"><h3>网关 · /v1</h3><span class="tag ac">OpenAI 兼容</span></div>
      <p class="mut sm" style="margin-top:6px">把 DSH 或任意 OpenAI 客户端指到 <span class="mono">http://127.0.0.1:8788/v1</span>；模型名用实例 id，网关会自动换成引擎真实模型名，并补 prompt_cache_key。</p>
      <div class="btn-row"><button class="btn" id="dshPrev">看 provider 片段</button><button class="btn pri" id="dshApply">写进 DSH 配置</button></div></div>
    <div style="margin:16px 2px 0;font-size:11px"><a href="#" id="tune_report_cfg" class="mut" style="text-decoration:underline">调优报告设置</a></div>
  </div>`;

  const qd=$('#qd_go');
  if(qd) qd.onclick=async()=>{
    const f=$('#qd_path').value.trim(); if(!f){ toast('先填模型文件路径','warn'); return; }
    qd.disabled=true; $('#qd_msg').textContent='正在登记并拉起，最长等 3 分钟…';
    try{
      const d=await j('/api/quickdeploy',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({model_file:f})});
      $('#qd_msg').textContent=d.say||(d.ok?'完成':'失败');
      toast(d.say||(d.ok?'部署完成':'部署失败'), d.ok===false?'err':'ok');
      await loadAll(); setView('models',document.querySelector('[data-v="models"]'));
    }catch(e){ $('#qd_msg').textContent='失败：'+e.message; toast('部署失败：'+e.message,'err'); qd.disabled=false; }
  };
  const qh=$('#qd_hint');
  if(qh) qh.onclick=()=>{
    openSheet(`<h3>不知道填什么？</h3><div class="sub">任选一个已登记实例的权重路径，或把新下载的模型路径粘进来。</div>
      ${INST.filter(m=>m.model).map(m=>`<div class="mrow"><div style="min-width:0"><div class="nm">${esc(m.model.split('/').pop())}</div>
        <div class="mi">${esc(m.model)}</div></div><div class="sp"></div>
        <button class="btn sm" data-fill="${esc(m.model)}">用这个</button></div>`).join('')||'<div class="empty-inline">还没有记录过权重路径</div>'}
      <div class="sheet-foot"><button class="btn" onclick="closeSheet()">关闭</button></div>`);
    document.querySelectorAll('[data-fill]').forEach(b=>b.onclick=()=>{ $('#qd_path').value=b.dataset.fill; closeSheet(); toast('已填入路径','ok'); });
  };

  const trc=$('#tune_report_cfg'); if(trc) trc.onclick=(e)=>{e.preventDefault(); openTuneReportSettings();};

  document.querySelectorAll('[data-tune]').forEach(b=>b.onclick=()=>autotune(b.dataset.tune));
  document.querySelectorAll('[data-deep]').forEach(b=>b.onclick=()=>deepTune(b.dataset.deep));
  document.querySelectorAll('[data-detail]').forEach(b=>b.onclick=()=>openInstance(b.dataset.detail));
  // 详情面板：按硬件预设参数
  bindSizeCombo(document.querySelector('#pf_ctx'), SIZE_CTX_PRESETS);
  bindSizeCombo(document.querySelector('#pf_max_tokens'), SIZE_OUT_PRESETS);
  const autoBtn=document.querySelector('#pf_auto');
  if(autoBtn) autoBtn.onclick=async()=>{
    autoBtn.disabled=true; autoBtn.textContent='估算中…';
    const r=await j('/api/guess/instance',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({model_file:(INST.find(x=>x.id===ADV.target)||{}).model||''})});
    autoBtn.disabled=false; autoBtn.textContent='按硬件预设';
    if(!r.ok){ toast('估算失败','err'); return; }
    const p=r.profile||{};
    const set=(k,v)=>{ const el=document.querySelector('#pf_'+k); if(el&&v!=null&&v!=='') el.value=v; };
    set('ctx',p.ctx); set('ncmoe',p.ncmoe); set('gpu',p.gpu); set('kv',p.kv); set('threads',p.threads);
    toast(`已按 ${r.size_gb? r.size_gb.toFixed(1)+' GB 权重、可用 '+p.free_gb.toFixed(1)+' GB 显存' : '硬件'} 填好，保存后生效`,'ok');
  };
  document.querySelectorAll('[data-rm]').forEach(b=>b.onclick=()=>{
    const id=b.dataset.rm, m=INST.find(x=>x.id===id)||{};
    const path=m.model||'';
    openSheet(`<h3>删除实例：${esc(id)}</h3>
      <div class="sub">从 MoeStrata 的实例列表里移除这条配置。模型文件默认保留。</div>
      <div class="kv"><b>模型文件</b><span style="word-break:break-all">${esc(path||'（没有记录路径）')}</span></div>
      <label style="display:flex;gap:9px;align-items:center;margin-top:14px;font-size:13px">
        <input type="checkbox" id="rm_file" ${path?'':'disabled'}>
        <span>同时删除模型文件（不可恢复${path?'，'+esc(path.split('/').pop()||''):''}）</span></label>
      <p class="mut sm" style="margin-top:6px">只删除上面这一个文件 / 目录；同目录的其它权重、日志、配置不会动。</p>
      <div class="sheet-foot"><button class="btn dan" id="rm_go">删除实例</button>
        <button class="btn" onclick="closeSheet()">取消</button></div>
      <div class="mut" id="rm_msg" style="margin-top:8px"></div>`, 640);
    $('#rm_go').onclick=async()=>{
      const purge=$('#rm_file').checked;
      $('#rm_go').disabled=true; $('#rm_msg').textContent= purge?'删除实例与模型文件…':'删除实例…';
      try{
        const d=await j('/api/instances/'+encodeURIComponent(id)+(purge?'?purge=1':''),{method:'DELETE'});
        $('#rm_msg').textContent=d.say||(d.ok?'已删除':'失败');
        if(d.ok){
          toast(d.say||'已删除实例','ok');
          await loadAll();
          setTimeout(()=>{ closeSheet(); setView('models',document.querySelector('[data-v="models"]')); }, 600);
        } else $('#rm_go').disabled=false;
      }catch(e){ $('#rm_msg').textContent='失败：'+e.message; $('#rm_go').disabled=false; }
    };
  });
  document.querySelectorAll('[data-prev]').forEach(b=>b.onclick=async()=>{
    const id=b.dataset.prev, pre=document.querySelector('#pv_'+CSS.escape(id));
    if(!pre) return;
    try{
      const d=await j('/api/instances/'+id+'/preview');
      pre.style.display='block'; pre.textContent = d.ok? d.cmdline : ('失败：'+d.say);
    }catch(e){ pre.style.display='block'; pre.textContent='失败：'+e.message; }
  });
  document.querySelectorAll('[data-start]').forEach(b=>b.onclick=()=>{
    b.disabled=true; b.textContent='拉起中…';
    j('/api/instances/'+b.dataset.start+'/start',{method:'POST'}).then(d=>{
      toast(d.say||('已拉起'+(d.pid?' · pid '+d.pid:'')), d.ok===false?'err':'ok');
      loadAll(); setView('models',document.querySelector('[data-v="models"]'));
    }).catch(e=>{ toast('拉起失败：'+e.message,'err'); b.disabled=false; b.textContent='拉起'; });
  });
  document.querySelectorAll('[data-stop]').forEach(b=>b.onclick=()=>{
    j('/api/instances/'+b.dataset.stop+'/stop',{method:'POST'}).then(d=>{
      toast(d.say||'已停止', d.ok===false?'err':'ok'); loadAll();
    }).catch(e=>toast('停止失败：'+e.message,'err'));
  });
  const dp=$('#dshPrev');
  if(dp) dp.onclick=async()=>{
    try{
      const d=await j('/api/dsh/provider');
      openSheet(`<h3>DSH provider 片段</h3><div class="sub">${esc(d.note||'')}</div>
        <pre class="cmd" style="font-size:12px">${esc(d.yaml)}</pre>
        <div class="sheet-foot"><button class="btn" onclick="closeSheet()">关闭</button></div>`);
    }catch(e){ toast('读取失败：'+e.message,'err'); }
  };
  const da=$('#dshApply');
  if(da) da.onclick=async()=>{
    const ok=await askConfirm({title:'写入 DSH 配置？',body:'会先备份，再写入 ~/.dsh/profiles/desktop/cordis.patch.yml；重启 DSH 生效。',ok:'写入'});
    if(!ok) return;
    try{
      const d=await j('/api/dsh/apply',{method:'POST'});
      toast(d.say||d.note||'已写入','ok');
    }catch(e){ toast('写入失败：'+e.message,'err'); }
  };
}

/* ---------- 推理引擎 ---------- */
const ENG_OS = [["all","全部"],["linux","Linux"],["win","Windows"],["macos","macOS"]];
const ENG_KIND = [["all","全部类型"],["runtime","运行时"],["cache","缓存/加速"],["frontend","前端/入口"]];
const ENG_STATE = {os:"linux", kind:"all", arch:"x64", open:{}, assets:{}, jobs:[], polling:false};

async function dlBind(){
  $('#dl_cfg').onclick=async()=>{
    let d={}; try{ d=await j('/api/engines/storage'); }catch(e){}
    const gb=((d.bytes||0)/1073741824).toFixed(2);
    openSheet(`<h3>引擎存放目录</h3>
      <div class="sub">下载的安装包与解包后的 current/ 都在这里；迁移会把已有内容整体复制到新位置。</div>
      <div class="kv" style="margin-top:10px"><b>当前目录</b><span style="word-break:break-all">${esc(d.root||'—')}</span></div>
      <div class="kv"><b>占用</b><span>${gb} GiB · ${(d.engines||[]).length} 个引擎</span></div>
      <label class="pf" style="margin-top:10px"><span>新目录</span><input id="eng_root" value="${esc(d.root||'')}" placeholder="留空=默认引擎目录"></label>
      <div class="mut" style="font-size:11px;margin-top:6px">迁移时会先完整复制，成功后才删除旧目录。</div>
      <div class="sheet-foot"><button class="btn pri" id="eng_root_save">迁移并保存</button>
        <button class="btn" onclick="closeSheet()">取消</button></div>`, 560);
    const sv=document.querySelector('#eng_root_save');
    if(sv) sv.onclick=async()=>{
      const root=(document.querySelector('#eng_root').value||'').trim();
      if(!root){ toast('先填目录','warn'); return; }
      sv.disabled=true; sv.textContent='迁移中…';
      const r=await j('/api/engines/storage',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({root})});
      toast(r.say||(r.ok?'已迁移':'失败'), r.ok?'ok':'err');
      if(r.ok){ closeSheet(); ENG_STATE.assets={}; renderEngines(); }
      else { sv.disabled=false; sv.textContent='迁移并保存'; }
    };
  };
  $('#dl_probe').onclick=async()=>{
    const b=$('#dl_probe'); b.disabled=true; b.textContent='测速中…';
    openSheet(`<h3>镜像测速</h3><div class="sub">同一文件、每条源拉 2 MB；下载时会自动用最快的。</div>
      <div id="probe_body" style="margin-top:10px"><div class="job-head"><span class="job-name"><span class="spinner" style="display:inline-block;vertical-align:-2px;margin-right:6px"></span>准备测速…</span><span id="probe_elapsed">0s</span></div></div>
      <div class="sheet-foot"><button class="btn" onclick="closeSheet()">关闭</button></div>`,560);
    const body=document.querySelector('#probe_body'), el=document.querySelector('#probe_elapsed');
    const t0=Date.now(); const iv=setInterval(()=>{ if(el) el.textContent=Math.round((Date.now()-t0)/1000)+'s'; },500);
    const rows=[];
    const paint=()=>{
      if(!body) return;
      rows.sort((a,b)=>(b.mbps||0)-(a.mbps||0));
      const best=rows.length?rows[0].mbps:0;
      body.innerHTML=`<div class="plan" style="margin-top:0"><div class="plan-k">当前最快</div>
        <div class="plan-v"><b>${best?(best*1.048576).toFixed(2):'0'}</b> MB/s</div></div>
        ${rows.map(x=>`<div class="kv"><b>${esc(x.label||x.mirror||'直连')}</b><span>${x.mbps? (x.mbps*1.048576).toFixed(2)+' MB/s':'不可用'}</span></div>`).join('')}`;
    };
    let url='https://github.com/ggml-org/llama.cpp/releases/download/b13043/llama-b13043-bin-macos-x64.tar.gz';
    try{
      const list=ENG.filter(e=>e.installed);
      const any=list[0];
      if(any){ const d=await j(`/api/engines/${any.id}/assets`); const a=(d.assets||[]).find(x=>x.os==='linux'); if(a) url=a.url; }
    }catch(e){}
    try{
      const resp=await fetch('/api/download/probe/stream',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({url})});
      if(!resp.ok || !resp.body) throw new Error('HTTP '+resp.status);
      const rd=resp.body.getReader(), dec=new TextDecoder(); let buf='';
      while(true){
        const {value,done}=await rd.read(); if(done) break;
        buf+=dec.decode(value,{stream:true});
        let i;
        while((i=buf.indexOf('\n'))>=0){
          const line=buf.slice(0,i).trim(); buf=buf.slice(i+1);
          if(!line) continue;
          try{ const d=JSON.parse(line); if(d.done) break; rows.push(d); paint(); }catch(e){}
        }
      }
    }catch(e){
      if(body) body.innerHTML=`<div class="mut" style="color:var(--err)">测速失败：${esc(e.message)}</div>`;
    }
    clearInterval(iv);
    b.disabled=false; b.textContent='测速当前源';
  };
}

async function nativeEngineUpdate(id){
  const r=await j('/api/engines/native/update',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id})});
  if(!r.ok){ toast(r.say||'启动失败','err'); return; }
  openSheet(`<h3>官方引擎更新 · ${esc(id)}</h3>
    <div class="sub">调用 Strata 官方更新器：下载签名引擎、停止模型、测试启动后切换，再拉起模型。</div>
    <div class="dt-line" style="margin-top:10px"><span class="spinner"></span><b id="nv_cur">更新中…</b><span class="mut" id="nv_eta"></span></div>
    <pre id="nv_log" style="max-height:260px;overflow:auto;white-space:pre-wrap;font-size:11px;margin-top:10px"></pre>
    <div class="sheet-foot"><button class="btn" onclick="closeSheet()">后台运行，关闭</button></div>`,680);
  const t0=Date.now(); let done=false;
  const tick=async()=>{
    if(done) return;
    const st=await j('/api/engines/native/status?id='+encodeURIComponent(id)).catch(()=>null);
    if(!st) return;
    const cur=document.querySelector('#nv_cur'), eta=document.querySelector('#nv_eta'), log=document.querySelector('#nv_log');
    if(eta) eta.textContent='已用 '+Math.round((Date.now()-t0)/1000)+'s';
    if(cur) cur.textContent=st.status?.say||'更新中…';
    if(log) log.textContent=st.log_tail||'';
    if(st.status?.phase==='done'||st.status?.phase==='failed'){
      done=true; const sp=document.querySelector('.sheet .spinner'); if(sp) sp.remove();
      toast(st.status.phase==='done'?'官方引擎更新完成':'官方更新失败', st.status.phase==='done'?'ok':'err');
      setTimeout(async()=>{ try{ await loadAll(); }catch(e){} if(VIEW==='engines') renderEngines(); },800);
      return;
    }
    setTimeout(tick,1500);
  };
  setTimeout(tick,800);
}
async function buildEngineSource(id){
  const r=await j('/api/engines/source/build',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id})});
  if(!r.ok){ toast(r.say||'启动失败','err'); return; }
  openSheet(`<h3>拉源码并编译 · ${esc(id)}</h3>
    <div class="sub">后台执行 git clone/pull + cmake/pip 构建；关闭窗口不会中断。</div>
    <div class="dt-line" style="margin-top:10px"><span class="spinner"></span><b id="bd_cur">构建中…</b><span class="mut" id="bd_eta"></span></div>
    <pre id="bd_log" style="max-height:260px;overflow:auto;white-space:pre-wrap;font-size:11px;margin-top:10px"></pre>
    <div class="sheet-foot"><button class="btn" onclick="closeSheet()">后台运行，关闭</button></div>`,680);
  const t0=Date.now(); let done=false;
  const tick=async()=>{
    if(done) return;
    const st=await j('/api/engines/source/build/status?id='+encodeURIComponent(id)).catch(()=>null);
    if(!st) return;
    const cur=document.querySelector('#bd_cur'), eta=document.querySelector('#bd_eta'), log=document.querySelector('#bd_log');
    if(eta) eta.textContent='已用 '+Math.round((Date.now()-t0)/1000)+'s';
    if(cur) cur.textContent=st.status?.say||'构建中…';
    if(log) log.textContent=st.log_tail||'';
    if(st.status?.phase==='done'||st.status?.phase==='failed'){
      done=true; const sp=document.querySelector('.sheet .spinner'); if(sp) sp.remove();
      toast(st.status.phase==='done'?'编译完成':'编译失败', st.status.phase==='done'?'ok':'err'); return;
    }
    setTimeout(tick,1500);
  };
  setTimeout(tick,800);
}
async function engAssets(id){
  if(ENG_STATE.assets[id]) return ENG_STATE.assets[id];
  const d = await j('/api/engines/'+id+'/assets');
  if(d.ok) ENG_STATE.assets[id]=d;
  return d;
}
function osTag(os){ return {linux:"Linux",win:"Windows",macos:"macOS",android:"Android",ios:"iOS",other:"其它"}[os]||os; }

function retryEngineDownload(id){
  const b=document.querySelector(`[data-dlu="${CSS.escape(id)}"]`)||document.querySelector(`[data-dl="${CSS.escape(id)}"]`);
  if(!b){ toast('找不到下载按钮，请在下载页重试','warn'); return; }
  b.click();
}
function installWatch(id){
  let n=0;
  const t0=Date.now(); let lastPhase='';
  const box=document.querySelector('#eng_inst_'+CSS.escape(id));
  if(box) box.innerHTML=`<div class="job" style="margin-top:8px"><div class="job-head"><span class="job-name"><span class="spinner" style="display:inline-block;vertical-align:-2px;margin-right:6px"></span>安装/更新 · ${esc(id)}</span><span>准备中…</span></div></div>`;
  const tick=async()=>{
    const st=await j('/api/engines/install/status?id='+encodeURIComponent(id)).catch(()=>null);
    const ds=await j('/api/downloads').catch(()=>({jobs:[]}));
    const job=(ds.jobs||[]).find(j=>j.engine===id);
    if(!st) return;
    if(st.phase && st.phase!==lastPhase){ lastPhase=st.phase; if(st.phase==='stopping') toast(st.say||'正在停止相关实例…','warn'); }
    const el=document.querySelector('#eng_inst_'+CSS.escape(id));
    if(el){
      let html='';
      const installing = ['extracting','installing'].includes(st.phase);
      if(installing){
        const pct=st.pct||0;
        html=`<div class="job" style="margin-top:8px"><div class="job-head">
          <span class="job-name"><span class="spinner" style="display:inline-block;vertical-align:-2px;margin-right:6px"></span>${esc(st.say||'安装/更新中')} · ${esc(id)}</span>
          <span>${pct}% · 已等待 ${Math.round((Date.now()-t0)/1000)}s</span></div><div class="bar"><i style="width:${pct}%"></i></div></div>`;
      } else if(job && ['running','queued','paused'].includes(job.state)){
        const pct=job.total?Math.round(job.done*100/job.total):0;
        const size=job.total?`${(job.done/1048576).toFixed(1)} / ${(job.total/1048576).toFixed(1)} MB`:`${(job.done/1048576).toFixed(1)} MB`;
        html=`<div class="job" style="margin-top:8px"><div class="job-head">
          <span class="job-name"><span class="spinner" style="display:inline-block;vertical-align:-2px;margin-right:6px"></span>下载 · ${esc(id)}</span>
          <span>${esc(job.state)} · ${size} · 已等待 ${Math.round((Date.now()-t0)/1000)}s</span></div><div class="bar"><i style="width:${pct}%"></i></div></div>`;
      } else if(st.phase==='stopping'){
        html=`<div class="job" style="margin-top:8px"><div class="job-head"><span class="job-name"><span class="spinner" style="display:inline-block;vertical-align:-2px;margin-right:6px"></span>${esc(st.say||'正在停止实例…')} · ${esc(id)}</span><span>已等待 ${Math.round((Date.now()-t0)/1000)}s</span></div></div>`;
      } else if(job && job.state==='done' && st.phase!=='done'){
        html=`<div class="job" style="margin-top:8px"><div class="job-head"><span class="job-name"><span class="spinner" style="display:inline-block;vertical-align:-2px;margin-right:6px"></span>下载完成，准备解包 · ${esc(id)}</span><span>已等待 ${Math.round((Date.now()-t0)/1000)}s</span></div></div>`;
      } else if(st.phase==='done'){
        html=`<div class="job" style="margin-top:8px"><div class="job-head"><span class="job-name">✓ 安装/更新完成 · ${esc(id)}</span><span>100%</span></div><div class="bar"><i style="width:100%"></i></div></div>`;
      } else if(st.phase==='failed'){
        html=`<div class="job" style="margin-top:8px"><div class="job-head"><span class="job-name" style="color:var(--err)">✕ 安装失败 · ${esc(id)}</span><span>${esc(st.say||'')}</span></div></div>`;
      } else if(job && job.state==='failed'){
        html=`<div class="job" style="margin-top:8px"><div class="job-head"><span class="job-name" style="color:var(--err)">✕ 下载失败 · ${esc(id)}</span><span>${esc(job.say||'部分分片失败')}</span></div>
          <button class="btn sm" style="margin-top:6px" onclick="retryEngineDownload('${esc(id)}')">重试更新</button></div>`;
      } else {
        html=`<div class="job" style="margin-top:8px"><div class="job-head"><span class="job-name"><span class="spinner" style="display:inline-block;vertical-align:-2px;margin-right:6px"></span>准备安装/更新 · ${esc(id)}</span><span>${esc(st.say||'排队中…')} · 已等待 ${Math.round((Date.now()-t0)/1000)}s</span></div></div>`;
      }
      el.innerHTML=html;
    }
    if(st.phase==='done'||st.phase==='failed'){
      toast(st.phase==='done'?`${id} 安装/更新完成`:`${id} 安装失败：${st.say||''}`, st.phase==='done'?'ok':'err');
      ENG_STATE.assets={};
      setTimeout(async()=>{ try{ await loadAll(); }catch(e){} if(VIEW==='engines') renderEngines(); }, 600);
      return;
    }
    if(++n<1200) setTimeout(tick, 1000);
  };
  setTimeout(tick, 400);
}

async function engPoll(){
  try{ const d=await j('/api/downloads'); ENG_STATE.jobs=d.jobs||[]; }catch(e){}
  const oid=ENG_STATE.openId;
  if(oid){
    const p=document.querySelector('#eng_prog_'+CSS.escape(oid));
    if(p){
      const mine=(ENG_STATE.jobs||[]).filter(j=>j.engine===oid);
      p.innerHTML=mine.length? mine.map(j=>{
        const pct=j.total? Math.round(j.done*100/j.total):(j.state==='done'?100:0);
        const sz=j.total? `${(j.done/1048576).toFixed(1)} / ${(j.total/1048576).toFixed(1)} MB` : `${(j.done/1048576).toFixed(1)} MB`;
        return `<div class="job" style="margin-top:8px"><div class="job-head"><span class="job-name">${esc(j.name)}</span>
          <span>${esc(j.state)} · ${sz}${j.say?' · '+esc(j.say):''}</span></div>
          <div class="bar"><i style="width:${pct}%"></i></div></div>`;
      }).join('') : '';
    }
  }
  if(ENG_STATE.jobs.some(x=>x.state==='running') && !ENG_STATE.polling){
    ENG_STATE.polling=true;
    setTimeout(()=>{ ENG_STATE.polling=false; engPoll(); }, 1200);
  }
}

async function renderEngines(){
  const list = ENG.filter(e=>ENG_STATE.kind==='all'||e.kind===ENG_STATE.kind)
    .filter(e=>ENG_STATE.os==='all' || (e.platforms||[]).includes(ENG_STATE.os));
  const kindWord={runtime:'运行时',cache:'缓存/加速',frontend:'前端/入口'};
  $('#view').innerHTML = `<div class="page">
    ${pageHead('推理引擎','运行时 / 缓存加速 / 前端入口三类；按系统、架构、加速器标注，选对再下载，也可直接拉源码编译。', `<span class="tag">${list.length} / ${ENG.length}</span>`)}
    <div class="filter-bar">
      <div class="filter-grp"><span class="filter-k">类型</span><div class="lxmk-chips" id="eng_kind">${ENG_KIND.map(([id,w])=>`<button class="lxmk-chip${ENG_STATE.kind===id?' is-on':''}" data-kind="${id}">${w}</button>`).join('')}</div></div>
      <div class="filter-grp"><span class="filter-k">系统</span><div class="lxmk-chips" id="eng_os">${ENG_OS.map(([id,w])=>`<button class="lxmk-chip${ENG_STATE.os===id?' is-on':''}" data-os="${id}">${w}</button>`).join('')}</div></div>
      <div class="filter-grp"><span class="filter-k">架构</span>
        <select id="eng_arch" class="select-sm" style="width:118px">
          <option value="x64" ${ENG_STATE.arch==='x64'?'selected':''}>x64</option>
          <option value="arm64" ${ENG_STATE.arch==='arm64'?'selected':''}>arm64</option>
          <option value="any" ${ENG_STATE.arch==='any'?'selected':''}>不限</option></select></div>
    </div>
    <div class="toolbar-row" style="display:flex;gap:8px;margin:0 0 12px;flex-wrap:wrap">
      <button class="btn" id="dl_cfg">引擎目录</button>
      <button class="btn" id="dl_probe">测速当前源</button>
      <span class="mut" id="dl_hint" style="align-self:center"></span></div>
    <div id="eng_list">${list.map(e=>`<div class="card eng-card">
      <div class="card-head"><div class="title-row">
        <h3>${esc(e.name)}</h3>
        <span class="tag">${esc(kindWord[e.kind]||e.kind||'—')}</span>
        ${e.installed
          ? (e.latest && e.version && String(e.version).includes(String(e.latest).replace(/^v/,''))
              ? '<span class="tag ok">最新</span>'
              : '<span class="tag ok">已装</span>')
          : '<span class="tag no">未装</span>'}
        ${e.supported===false?'<span class="tag warn">本平台不支持</span>':''}
        ${e.installed && e.latest && e.version && !String(e.version).includes(String(e.latest).replace(/^v/,''))?`<span class="tag ac">可更新 ${esc(e.latest)}</span>`:''}
      </div><span class="eng-ver" title="${esc(e.version||'')}">${esc((e.version||'—').slice(0,30))}</span></div>
      <p class="eng-note">${esc(e.note||'')}</p>
      <div class="eng-meta">
        <span>平台 ${(e.platforms||[]).map(osTag).join(' / ')||'—'}</span>
        <span>加速 ${(e.accel||[]).join(' / ')||'—'}</span>
        <span>最新 ${esc(e.latest||'—')}${e.published?' · '+esc(e.published.slice(0,10)):''}</span>
        ${e.metric?`<span>参考 ${esc(e.metric)}</span>`:''}
      </div>
      <div class="btn-row">
        <button class="btn sm" data-toggle="${esc(e.id)}">${icon('i-download')}安装包</button>
        <button class="btn sm" data-src="${esc(e.id)}">拉源码</button>
        <a class="btn sm ghost" href="${esc(e.release_url||e.homepage||'#')}" target="_blank" rel="noreferrer">发布页 ↗</a>
        ${e.repo?`<a class="btn sm ghost" href="https://github.com/${esc(e.repo)}" target="_blank" rel="noreferrer">仓库 ↗</a>`:''}
      </div>
      <div id="eng_a_${esc(e.id)}" class="eng-assets" style="display:none"></div>
    </div>`).join('')||emptyState('i-cpu','没有匹配的引擎','换个类型或系统再看。')}</div>
    </div>`;

  const $kind=$('#eng_kind');
  if($kind) $kind.querySelectorAll('[data-kind]').forEach(b=>b.onclick=()=>{ ENG_STATE.kind=b.dataset.kind; renderEngines(); });
  const $os=$('#eng_os');
  if($os) $os.querySelectorAll('[data-os]').forEach(b=>b.onclick=()=>{ ENG_STATE.os=b.dataset.os; renderEngines(); });
  const $arch=$('#eng_arch');
  if($arch) $arch.onchange=e=>{ ENG_STATE.arch=e.target.value; renderEngines(); };

  document.querySelectorAll('[data-src]').forEach(b=>b.onclick=async()=>{
    b.disabled=true; b.textContent='克隆中…';
    try{
      const d=await j('/api/engines/source',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.src})});
      b.textContent = d.ok? '已开始' : '失败';
      toast(d.say||(d.ok?'已开始拉取源码':'拉取失败'), d.ok?'ok':'err');
      if(d.ok) setTimeout(async()=>{
        try{ const st=await j('/api/engines/source/status?id='+b.dataset.src);
          b.textContent = st.cloned? '源码就绪' : '克隆中…'; if(st.cloned) b.title=st.path; }catch(e){}
      }, 8000);
    }catch(e){ b.textContent='失败'; b.disabled=false; toast('拉取失败：'+e.message,'err'); }
  });

  document.querySelectorAll('[data-toggle]').forEach(b=>b.onclick=async()=>{
    const id=b.dataset.toggle, box=document.querySelector('#eng_a_'+CSS.escape(id));
    if(!box) return;
    if(box.style.display!=='none'){ box.style.display='none'; b.classList.remove('is-open'); if(ENG_STATE.openId===id) ENG_STATE.openId=null; return; }
    ENG_STATE.openId=id;
    box.style.display='block'; b.classList.add('is-open');
    box.innerHTML=skeletonRows(2);
    try{
      const d=await engAssets(id);
      if(!d.ok){ box.innerHTML=`<div class="empty-inline">${esc(d.say||'没有拿到发布清单')}</div>`; return; }
      const rows=d.assets.filter(a=>ENG_STATE.os==='all'||a.os===ENG_STATE.os)
        .filter(a=>ENG_STATE.arch==='any'||a.arch===ENG_STATE.arch||a.arch==='any');
      const ent=(ENG||[]).find(x=>x.id===id)||{};
      const installed=!!ent.installed;
      const hasUpdate=installed && ent.latest && ent.version && !String(ent.version).includes(String(ent.latest).replace(/^v/,''));
      box.innerHTML = `<div class="assets-head"><span>${esc(d.tag)} · ${rows.length}/${d.count} 个包</span>
        <span>${ENG_STATE.os==='all'?'全部系统':osTag(ENG_STATE.os)}${ENG_STATE.arch==='any'?'':' / '+ENG_STATE.arch}</span></div>
        ${rows.length?`<table><thead><tr><th>文件</th><th>体积</th><th></th></tr></thead><tbody>
          ${rows.map(a=>`<tr><td style="word-break:break-all">${esc(a.name)}${a.name===d.installed_file?' <span class="tag ok" style="margin-left:6px">已安装</span>':''}<div class="mut sm">${osTag(a.os)} · ${esc(a.arch)} · ${esc(a.accel)}</div></td>
            <td class="mut" style="white-space:nowrap">${esc(a.size||'—')}</td>
            <td style="text-align:right;white-space:nowrap">
              <button class="btn sm" data-dl="${esc(id)}" data-url="${esc(a.url)}" data-name="${esc(a.name)}">下载</button>
              ${hasUpdate?`<button class="btn sm pri" data-dlu="${esc(id)}" data-url="${esc(a.url)}" data-name="${esc(a.name)}" style="margin-left:6px">更新</button>`:''}
            </td></tr>`).join('')}</tbody></table>`
: (d.source_only ? `<div class="empty-inline">该版本上游只发布源码，没有预编译二进制包。<br><a class="btn sm" style="margin-top:8px" href="${esc(d.source_url||'')}" target="_blank" rel="noreferrer">下载源码包</a> ${d.native_update?`<button class="btn sm" style="margin-left:8px" onclick="nativeEngineUpdate('${esc(id)}')">官方引擎更新</button>`:(d.build_supported?`<button class="btn sm" style="margin-left:8px" onclick="buildEngineSource('${esc(id)}')">拉源码并编译</button>`:'<span class="mut" style="margin-left:8px">该引擎暂不支持内置构建</span>')}</div>` : '<div class="empty-inline">这个平台没有对应包，换个系统或架构看看。</div>')}
        <div id="eng_prog_${esc(id)}"></div>
        <div id="eng_inst_${esc(id)}"></div>`;
      box.querySelectorAll('[data-dl]').forEach(b2=>b2.onclick=async()=>{
        b2.disabled=true; b2.textContent='开始…';
        try{
          const d=await j('/api/engines/download',{method:'POST',headers:{'Content-Type':'application/json'},
            body:JSON.stringify({engine:b2.dataset.dl,name:b2.dataset.name,url:b2.dataset.url})});
          if(d.cached){ b2.textContent='已存在'; b2.disabled=false; toast(d.say||'安装包已存在','warn'); engPoll(); return; }
          b2.textContent='下载中'; toast('已加入下载队列','ok'); engPoll();
        }catch(e){ b2.textContent='失败'; b2.disabled=false; toast('下载失败：'+e.message,'err'); }
      });
      box.querySelectorAll('[data-dlu]').forEach(b2=>b2.onclick=async()=>{
        const running=(INST||[]).filter(x=>x.engine===b2.dataset.dlu && x.alive);
        if(running.length && !window.confirm(`更新 ${b2.dataset.dlu} 需要停止 ${running.length} 个正在运行的实例：\n${running.map(x=>x.name||x.id).join('、')}\n\n继续会先停止这些实例，再下载/解包/替换引擎。`)) return;
        b2.disabled=true; b2.textContent='开始…';
        try{
          const d=await j('/api/engines/download',{method:'POST',headers:{'Content-Type':'application/json'},
            body:JSON.stringify({engine:b2.dataset.dlu,name:b2.dataset.name,url:b2.dataset.url,update:true})});
          if(d.cached){ b2.textContent='安装中'; b2.disabled=false;
            toast(d.say||'', d.ok?'ok':'err');
            installWatch(b2.dataset.dlu); engPoll(); return; }
          b2.textContent='更新中'; toast('已加入下载队列，完成后自动解包更新','ok'); installWatch(b2.dataset.dlu); engPoll();
        }catch(e){ b2.textContent='失败'; b2.disabled=false; toast('下载失败：'+e.message,'err'); }
      });
    }catch(e){ box.innerHTML=`<div class="empty-inline">读取失败：${esc(e.message)}</div>`; }
  });
  ENG_STATE.jobs = ENG_STATE.jobs||[];
  dlBind();
  engPoll();
  if(ENG_STATE.autoOpen){
    const id=ENG_STATE.autoOpen;
    const b=document.querySelector(`[data-toggle="${CSS.escape(id)}"]`);
    if(b){ ENG_STATE.autoOpen=null; b.click(); }
  }
}
/* ---------- 模型市场 ---------- */
async function convertQuickPick(toolId, key, input){
  const isDir = ['src_dir','checkpoint'].includes(key);
  const label = input.closest('label')?.querySelector('span')?.textContent || key;
  let paths = [];
  try{
    const d = await j('/api/downloads');
    (d.jobs||[]).forEach(x=>{ if(x.path) paths.push(x.path); });
  }catch(e){}
  try{
    const d = await j('/api/instances');
    (d.instances||[]).forEach(x=>{ if(x.model_file) paths.push(x.model_file); });
  }catch(e){}
  if(isDir){ paths = paths.map(p=>p.replace(/\/[^/]+$/,'')); paths.push('/data/models-moestrata/downloads/models'); }
  paths = [...new Set(paths)].filter(p=>p && p.startsWith('/data/'));
  paths.sort().reverse();
  openSheet(`<h3>选择${isDir?'目录':'文件'} · ${esc(label)}</h3>
    <div class="sub">双击下面一行直接填入；也可单击选中后再点关闭。</div>
    <div style="max-height:52vh;overflow:auto;margin-top:10px">
      ${paths.map(p=>`<div class="cv-pick" data-p="${esc(p)}" style="padding:8px 10px;border-bottom:1px solid var(--line-soft);cursor:pointer">
        <div style="font-size:12px;color:var(--wx-text);word-break:break-all">${esc(p.split('/').pop()||p)}</div>
        <div class="mut" style="font-size:10px;word-break:break-all">${esc(p)}</div></div>`).join('')||'<div class="mut" style="padding:12px">没有最近下载的模型，请先去模型市场/下载页。</div>'}
    </div>
    <div class="sheet-foot"><button class="btn" onclick="closeSheet()">关闭</button></div>`, 700);
  document.querySelectorAll('.cv-pick').forEach(el=>{
    el.onclick=()=>{ input.value=el.dataset.p; input.dispatchEvent(new Event('input',{bubbles:true})); document.querySelectorAll('.cv-pick').forEach(x=>x.style.background=''); el.style.background='var(--wx-soft)'; };
    el.ondblclick=()=>{ input.value=el.dataset.p; closeSheet(); };
  });
}

async function findConvertCheckpoint(toolId){
  const base=document.querySelector(`#cv_${toolId}_base`);
  if(!base||!base.value.trim()){ toast('先选基础 .basalt 包','warn'); return; }
  const r=await j('/api/convert/checkpoint/find',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({base:base.value.trim()})});
  if(!r.ok){ toast(r.say||'搜索失败','err'); return; }
  const items=r.items||[];
  openSheet(`<h3>查找 NVFP4 checkpoint</h3>
    <div class="sub">按基础模型名在 HuggingFace 搜索；checkpoint 必须与模型结构/词表匹配。</div>
    <div style="max-height:50vh;overflow:auto;margin-top:10px">
      ${items.length?items.map(x=>`<div class="ckpt-row" data-repo="${esc(x.id)}" style="padding:8px 10px;border-bottom:1px solid var(--line-soft);cursor:pointer">
        <div style="font-size:12.5px;word-break:break-all">${esc(x.id)}</div>
        <div class="mut" style="font-size:10px">↓ ${x.downloads||0} · ♥ ${x.likes||0} · 点击下载</div></div>`).join(''):'<div class="mut" style="padding:12px">没有搜到匹配的 NVFP4 checkpoint</div>'}
    </div>
    <div class="sheet-foot"><button class="btn" onclick="closeSheet()">关闭</button></div>`,720);
  document.querySelectorAll('.ckpt-row').forEach(el=>el.onclick=()=>downloadConvertCheckpoint(toolId, el.dataset.repo));
}

async function downloadConvertCheckpoint(toolId, repo){
  const r=await j('/api/convert/checkpoint/download',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({repo})});
  if(!r.ok){ toast(r.say||'启动下载失败','err'); return; }
  openSheet(`<h3>下载 checkpoint · ${esc(repo)}</h3>
    <div class="sub">hf download 后台执行，完成后自动填入；大模型 checkpoint 可能几十 GB。</div>
    <div class="dt-line" style="margin-top:10px"><span class="spinner"></span><b id="ck_cur">下载中…</b><span class="mut" id="ck_eta"></span></div>
    <pre id="ck_log" style="max-height:260px;overflow:auto;white-space:pre-wrap;font-size:11px;margin-top:10px"></pre>
    <div class="sheet-foot"><button class="btn" onclick="closeSheet()">后台运行，关闭</button></div>`,680);
  const t0=Date.now(); let done=false;
  const tick=async()=>{
    if(done) return;
    const st=await j('/api/convert/checkpoint/status?repo='+encodeURIComponent(repo)).catch(()=>null);
    if(!st) return;
    const cur=document.querySelector('#ck_cur'), eta=document.querySelector('#ck_eta'), log=document.querySelector('#ck_log');
    if(eta) eta.textContent='已用 '+Math.round((Date.now()-t0)/1000)+'s';
    if(cur) cur.textContent=st.status?.say||'下载中…';
    if(log) log.textContent=st.log_tail||'';
    if(st.status?.phase==='done'){
      done=true; const inp=document.querySelector(`#cv_${toolId}_checkpoint`); if(inp&&st.status.dir){ inp.value=st.status.dir; inp.dispatchEvent(new Event('change',{bubbles:true})); }
      toast('checkpoint 已下载并填入','ok'); closeSheet(); return;
    }
    if(st.status?.phase==='failed'){ done=true; toast('checkpoint 下载失败','err'); return; }
    setTimeout(tick,2000);
  };
  setTimeout(tick,1000);
}

async function autoNvfp4(toolId){
  const base=document.querySelector(`#cv_${toolId}_base`);
  if(!base||!base.value.trim()){ toast('先选基础 .basalt 包','warn'); return; }
  openSheet(`<h3>一键 NVFP4 · 自动工作流</h3>
    <div class="sub">先找匹配的 NVFP4 checkpoint；找不到才下载 BF16 原模型并量化。下载/转换可能几十 GB、耗时较长，可后台运行。</div>
    <div class="card" style="margin:12px 0;padding:10px;background:var(--wx-soft)">${esc(base.value.trim())}</div>
    <div class="sheet-foot"><button class="btn pri" id="nv_go">开始</button><button class="btn" onclick="closeSheet()">取消</button></div>`,640);
  document.querySelector('#nv_go').onclick=async()=>{
    const r=await j('/api/nvfp4/auto',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({base:base.value.trim()})});
    if(!r.ok){ toast(r.say||'启动失败','err'); return; }
    closeSheet(); // 先关掉确认层，避免“后台关闭”只退回确认层
    openSheet(`<h3>NVFP4 自动流程运行中</h3>
      <div class="dt-line" style="margin-top:6px"><span class="spinner"></span><b id="nv_stage">正在启动…</b><span class="mut" id="nv_elapsed"></span></div>
      <div class="nv-bar"><i></i></div>
      <pre id="nv_log" style="max-height:42vh;overflow:auto;white-space:pre-wrap;font-size:11px;margin-top:8px"></pre>
      <div class="sheet-foot"><button class="btn" onclick="closeSheet()">后台运行，关闭</button></div>`,680);
    const t0=Date.now();
    const tick=async()=>{
      const st=await j('/api/nvfp4/auto/status?id='+encodeURIComponent(r.id)).catch(()=>null);
      if(!st) return;
      const tail=st.tail||'';
      const pre=document.querySelector('#nv_log'); if(pre){ pre.textContent=tail; pre.scrollTop=pre.scrollHeight; }
      const stages=[...tail.matchAll(/\[stage\]\s*(.+)/g)].map(x=>x[1].trim());
      const lab=document.querySelector('#nv_stage'); if(lab&&stages.length) lab.textContent=stages[stages.length-1];
      const el=document.querySelector('#nv_elapsed'); if(el) el.textContent='已用 '+Math.round((Date.now()-t0)/1000)+'s';
      if(st.done){
        const m=tail.match(/(?:out=|输出:)\s*(\/.+?\.basalt)/);
        if(m){ const out=document.querySelector('#cv_basalt_nvfp4_out_file'); if(out){ out.value=m[1].trim(); out.dataset.auto=''; } }
        if(lab) lab.textContent='打包完成';
        toast('NVFP4 打包完成','ok'); return;
      }
      if(st.failed){ if(lab) lab.textContent='流程失败，看日志'; toast('NVFP4 流程失败，看日志','err'); return; }
      setTimeout(tick,1000);
    };
    tick();
  };
}

async function renderConvert(){
  $('#view').innerHTML = `<div class="page"><div class="page-head"><h1>格式转换</h1>
    <p class="lead">把开源社区的转换器内置进来：HF 权重 ⇄ GGUF ⇄ .basalt / .ninfer。转换在后台跑，日志实时看。</p></div>
    <div id="cv_list">${skeletonRows(4)}</div><div id="cv_job"></div></div>`;
  let d={};
  try{ d=await j('/api/convert/tools'); }catch(e){}
  const tools=d.tools||[];
  const field=(t)=>t.inputs.map(k=>{
    const label={src_dir:'源目录（HF 权重）',src_file:'源文件',src:'源（目录或 .gguf）',out_file:'输出文件',
                 outtype:'输出类型（bf16/q8_0）',qtype:'量化类型（Q4_K_M…）',mmproj:'mmproj（可空）',recipe:'recipe',
                 base:'基础 .basalt 包',checkpoint:'NVFP4 checkpoint 目录',out_file:'输出文件'}[k]||k;
    const inp=`<input id="cv_${t.id}_${k}" placeholder="${k==='out_file'?'留空自动生成最终文件（目录+文件名）':''}">`;
    if(k==='checkpoint') return `<label class="pf"><span>${label}</span><div style="display:flex;gap:6px;align-items:center">${inp}<button class="btn xs" data-ckpt="${t.id}" title="搜索并下载匹配的 NVFP4 checkpoint">查找</button>${t.id==='basalt_nvfp4'?`<button class="btn xs" data-auto="${t.id}" title="自动查找/下载/量化并打包">一键</button>`:''}</div></label>`;
    return `<label class="pf"><span>${label}</span>${inp}</label>`;
  }).join('');
  $('#cv_list').innerHTML = tools.map(t=>`<div class="card">
    <h3 style="display:flex;gap:8px;align-items:center">${esc(t.name)}
      <span class="tag">${esc(t.target)}</span>
      ${t.available?'<span class="tag ok">可用</span>':'<span class="tag no">缺工具</span>'}</h3>
    <div class="mut" style="margin:4px 0 10px">${esc(t.note)}</div>
    ${t.available?`<div class="pf-grid">${field(t)}</div>
      <div style="margin-top:10px;display:flex;gap:8px;align-items:center;flex-wrap:wrap"><button class="btn pri" data-run="${t.id}">开始转换</button>
        <span class="mut" id="cv_msg_${t.id}" style="align-self:center"></span></div>`
      :`<div class="mut">缺少：${esc(t.missing)}</div>`}</div>`).join('');

  tools.forEach(t=>t.inputs.forEach(k=>{ const el=document.querySelector(`#cv_${t.id}_${k}`); if(!el) return;
    el.title='双击选择最近下载/实例模型'; el.style.cursor='pointer';
    el.ondblclick=()=>convertQuickPick(t.id,k,el); }));
  document.querySelectorAll('[data-ckpt]').forEach(b=>b.onclick=()=>findConvertCheckpoint(b.dataset.ckpt));
  document.querySelectorAll('[data-auto]').forEach(b=>b.onclick=()=>autoNvfp4(b.dataset.auto));
  tools.forEach(t=>{
    const out=document.querySelector(`#cv_${t.id}_out_file`); if(!out) return;
    const sync=async()=>{
      if(out.value.trim() && !out.dataset.auto) return;
      const body={tool:t.id};
      t.inputs.forEach(k=>{ const el=document.querySelector(`#cv_${t.id}_${k}`); if(el) body[k]=el.value.trim(); });
      try{
        const r=await j('/api/convert/suggest',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
        if(r.ok && r.out_file && (!out.value.trim() || out.dataset.auto)){ out.value=r.out_file; out.dataset.auto='1'; }
      }catch(e){}
    };
    t.inputs.filter(k=>k!=='out_file').forEach(k=>{
      const el=document.querySelector(`#cv_${t.id}_${k}`); if(!el) return;
      el.addEventListener('change',sync); el.addEventListener('blur',sync);
    });
    out.oninput=()=>{ out.dataset.auto=''; };
    sync();
  });
  document.querySelectorAll('[data-run]').forEach(b=>b.onclick=async()=>{
    const id=b.dataset.run, t=tools.find(x=>x.id===id); if(!t) return;
    const body={tool:id};
    t.inputs.forEach(k=>{ const el=document.querySelector(`#cv_${id}_${k}`); if(el) body[k]=el.value.trim(); });
    b.disabled=true; b.textContent='已启动…';
    const r=await j('/api/convert',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
    toast(r.say||(r.ok?'已开始':'失败'), r.ok?'ok':'err');
    if(r.ok) cvWatch(r.id);
    b.disabled=false; b.textContent='开始转换';
  });
}

async function cvWatch(jobId){
  const box=document.querySelector('#cv_job'); if(!box) return;
  box.innerHTML=`<div class="card"><h3>转换日志 · ${esc(jobId)}</h3>
    <pre id="cv_log" style="max-height:340px;overflow:auto;font-size:11.5px;line-height:1.5;white-space:pre-wrap"></pre></div>`;
  const tick=async()=>{
    try{
      const d=await j('/api/convert/status?id='+encodeURIComponent(jobId));
      const pre=document.querySelector('#cv_log'); if(pre) pre.textContent=d.tail||'（还没有输出）';
      if(pre) pre.scrollTop=pre.scrollHeight;
      const done=/total time|error|Traceback|Killed/i.test(d.tail||'');
      if(!done) setTimeout(tick, 2000);
      else toast(/error|Traceback|Killed/i.test(d.tail)?'转换失败，看日志':'转换结束');
    }catch(e){}
  };
  tick();
}

async function renderMarket(){
  $('#view').innerHTML=`<div class="page page-wide">
    ${pageHead('模型市场','HF / 魔搭 / GitHub 三源实时聚合；点卡片看量化版。',
      `<div style="display:flex;gap:8px;align-items:center">
        <select id="mk_source" class="select-sm" style="width:210px">
          ${[['all','全部来源'],['hf','HuggingFace'],['modelscope','魔搭（国内）'],['github','GitHub']].map(([id,w])=>
            `<option value="${id}" ${(MK.source||'all')===id?'selected':''}>${w}</option>`).join('')}
        </select>
        <span id="mk_ms_tools" style="display:${MK.source==='modelscope'?'inline-flex':'none'};gap:8px">
          <button class="btn sm" id="mk_ms_btn" title="登录魔搭获取访问令牌">魔搭登录</button>
          <button class="btn sm ghost" id="mk_ms_manual" title="手动填写访问令牌">手填</button>
        </span>
        <button class="btn sm" id="mk_rail_toggle">${MK.railOpen===false?'显示筛选':'收起筛选'}</button>
      </div>`)}
    <div class="mut" id="mk_src_note" style="margin:-6px 0 10px"></div>
    <div class="lxmkm-cols">
      <div class="lxmkm-main" id="mk_main"></div>
      <aside class="lxmkm-rail" id="mk_rail" ${MK.railOpen===false?'hidden':''}>
        <div class="search-wrap">${icon('i-search')}<input class="lxmkm-find" id="mk_find" type="search" placeholder="搜开源模型" value="${esc(MK.find)}"></div>
        <span class="gt">用途</span>
        <div class="lxmk-chips">${MK_KINDS.map(([id,w])=>`<button class="lxmk-chip${MK.kind===id?' is-on':''}" data-kind="${id}">${w}</button>`).join('')}</div>
        <span class="gt">热门厂商</span>
        <div class="lxmk-chips"><button class="lxmk-chip${MK.vendor===''?' is-on':''}" data-vendor="">全部</button>
          ${MK_VENDORS.map(v=>`<button class="lxmk-chip${MK.vendor===v?' is-on':''}" data-vendor="${esc(v)}">${esc(v)}</button>`).join('')}</div>
        <span class="gt">高产出作者</span>
        <div class="lxmk-chips">${MK_AUTHORS.map(v=>`<button class="lxmk-chip${MK.author===v?' is-on':''}" data-author="${esc(v)}">${esc(v)}</button>`).join('')}</div>
        <input class="lxmkm-find" id="mk_auth" placeholder="哪位作者，回车算" value="${esc(MK.authorDraft)}">
        <span class="gt">排序</span>
        <select id="mk_sort" class="lxmkm-find select-sm">
          <option value="hot" ${MK.sort==='hot'?'selected':''}>最热门</option>
          <option value="new" ${MK.sort==='new'?'selected':''}>最近发布</option>
          <option value="likes" ${MK.sort==='likes'?'selected':''}>最多点赞</option></select>
        <button class="btn sm" id="mk_clear" style="align-self:flex-start;margin-top:4px">清掉筛选</button>
      </aside>
    </div></div>`;

  const rail=$('#mk_rail'); if(!rail) return;
  { const ssel=$('#mk_source');
    if(ssel) ssel.onchange=e=>{
      MK.source=e.target.value; MK.page=1;
      const tools=document.querySelector('#mk_ms_tools');
      if(tools) tools.style.display = MK.source==='modelscope' ? 'inline-flex' : 'none';
      mkLoad();
    };
    const msb=$('#mk_ms_btn');
    if(msb) msb.onclick=()=>{ if(window.moeWin && window.moeWin.openModelScopeLogin) window.moeWin.openModelScopeLogin(); else openMsToken(); };
    const msm=$('#mk_ms_manual'); if(msm) msm.onclick=()=>openMsToken();
  }
  rail.querySelectorAll('[data-kind]').forEach(b=>b.onclick=()=>{ MK.kind=b.dataset.kind; MK.page=1; renderMarket(); });
  rail.querySelectorAll('[data-vendor]').forEach(b=>b.onclick=()=>{ MK.vendor=(MK.vendor===b.dataset.vendor?'':b.dataset.vendor); MK.page=1; renderMarket(); });
  rail.querySelectorAll('[data-author]').forEach(b=>b.onclick=()=>{ MK.author=(MK.author===b.dataset.author?'':b.dataset.author); MK.authorDraft=MK.author; MK.page=1; renderMarket(); });
  const sort=$('#mk_sort');
  if(sort) sort.onchange=e=>{ MK.sort=e.target.value; MK.page=1; renderMarket(); };
  const clr=$('#mk_clear');
  if(clr) clr.onclick=()=>{ Object.assign(MK,{find:"",q:"",kind:"all",vendor:"",author:"",authorDraft:"",page:1}); renderMarket(); };
  let timer=null;
  const find=$('#mk_find');
  if(find) find.oninput=e=>{ MK.find=e.target.value; clearTimeout(timer); timer=setTimeout(()=>{ MK.q=MK.find.trim(); MK.page=1; mkLoad(); },300); };
  const auth=$('#mk_auth');
  if(auth) auth.onkeydown=e=>{ if(e.key==='Enter'){ MK.author=e.target.value.trim(); MK.authorDraft=MK.author; MK.page=1; mkLoad(); } };
  mkPaint();
  await mkFeed(); mkPaint();
  await mkLoad();
}

/* ---------- 部署 ---------- */
function renderDeploy(){
  $('#view').innerHTML=`<div class="page">
    ${pageHead('部署','把「引擎 + 权重」注册成实例。命令行非空时由 MoeStrata 拉起并托管进程。')}
    <div class="grid-2" style="grid-template-columns:1.45fr 1fr">
      <div class="card"><div class="card-head"><h3>新建实例</h3><span class="tag">基础</span></div>
        <div class="form-grid">
          <label class="field"><span>实例 ID *</span><input id="d_id" placeholder="qwen38-nvfp4"></label>
          <label class="field"><span>显示名</span><input id="d_name" placeholder="Qwen3.8 Flash"></label>
          <label class="field wide"><span>已运行引擎地址</span><input id="d_url" placeholder="http://127.0.0.1:8082"></label>
          <label class="field wide"><span>权重路径</span><input id="d_model" placeholder="/data/models-gguf/xxx.gguf"></label>
          <label class="field wide"><span>启动命令（可留空）</span><input id="d_cmd" placeholder="basalt serve --model …"></label>
          <label class="field"><span>上下文</span><div class="combo-wrap"><input id="d_ctx" placeholder="64k" autocomplete="off"></div></label>
          <label class="field"><span>最大输出</span><div class="combo-wrap"><input id="d_maxtok" placeholder="8k" autocomplete="off"></div></label>
        </div>
        <div class="form-foot"><span class="hint">ID 必填；地址与命令至少填一项</span>
          <button class="btn pri" id="d_save">${icon('i-plus')}保存实例</button></div>
      </div>
      <div class="card"><div class="card-head"><h3>流程</h3><span class="tag">4 步</span></div>
        <div style="margin-top:8px">
          <div class="plan"><div class="plan-k">01 · 填 ID</div><div class="plan-why">ID 会作为 /v1 的模型名，也是实例列表里的键。</div></div>
          <div class="plan"><div class="plan-k">02 · 填权重</div><div class="plan-why">已运行引擎直接填地址；否则填启动命令，由 MoeStrata 托管。</div></div>
          <div class="plan"><div class="plan-k">03 · 保存后拉起</div><div class="plan-why">到「本地模型」点拉起，等 /health 通过。</div></div>
          <div class="plan"><div class="plan-k">04 · 调参</div><div class="plan-why">用一键优化实测，再按建议改 KV、ncmoe、ubatch。</div></div>
        </div>
      </div>
    </div>
    <div class="card" style="margin-top:14px">
      <div class="card-head"><h3>最近下载的模型</h3><span class="tag" id="recent_cnt">…</span></div>
      <div id="recent_models" class="mut" style="padding:6px 0">读取中…</div>
    </div>
  </div>`;
  bindSizeCombo(document.querySelector('#d_ctx'), SIZE_CTX_PRESETS);
  bindSizeCombo(document.querySelector('#d_maxtok'), SIZE_OUT_PRESETS);
  const save=$('#d_save');
  if(save) save.onclick=async()=>{
    const body={id:$('#d_id').value.trim(),name:$('#d_name').value.trim()||$('#d_id').value.trim(),
      engine:'basalt',url:$('#d_url').value.trim(),cmd:$('#d_cmd').value.trim(),args:[],
      model:$('#d_model').value.trim(),
      ctx:parseSize($('#d_ctx').value,0)||0,
      max_tokens:parseSize($('#d_maxtok').value,0)||undefined,
      gpu:''};
    if(!body.id){ toast('实例 ID 必填','warn'); return; }
    try{
      await j('/api/instances',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
      toast('已保存实例 '+body.id,'ok');
      await loadAll(); setView('models',document.querySelector('[data-v="models"]'));
    }catch(e){ toast('保存失败：'+e.message,'err'); }
  };

  // 最近下载的模型：直接填表或一键部署
  (async()=>{
    const box=document.querySelector('#recent_models'); if(!box) return;
    let d={};
    try{ d=await j('/api/models/recent'); }catch(e){ box.innerHTML='<div class="empty-inline">读取失败</div>'; return; }
    const items=d.items||[];
    const cnt=document.querySelector('#recent_cnt'); if(cnt) cnt.textContent=items.length+' 个';
    if(!items.length){ box.innerHTML='<div class="empty-inline">还没有下载过模型；去「模型市场」挑一个下载后会自动出现在这里。</div>'; return; }
    const fmt=(n)=>{ const g=n/1073741824; return g>=1? g.toFixed(1)+' GiB' : (n/1048576).toFixed(0)+' MiB'; };
    const ago=(t)=>{ if(!t) return ''; const s=Math.max(0,Date.now()/1000-t);
      return s<3600? Math.max(1,Math.round(s/60))+' 分钟前' : s<86400? Math.round(s/3600)+' 小时前' : Math.round(s/86400)+' 天前'; };
    box.innerHTML=items.map((m,i)=>`<div style="display:flex;align-items:center;gap:12px;padding:9px 2px;border-bottom:1px solid var(--line-soft)">
      <div style="min-width:0;flex:1">
        <div style="color:var(--tx-2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis" title="${esc(m.path)}">${esc(m.name)}</div>
        <div class="mut" style="font-size:11px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis" title="${esc(m.path)}">${esc(m.path)} · ${fmt(m.bytes||0)}${m.mtime?' · '+ago(m.mtime):''}</div>
      </div>
      ${m.registered?`<span class="tag ok">已在实例 ${esc(m.registered)}</span>`
        :`<button class="btn sm" data-fill="${i}">填入部署</button>
          <button class="btn sm pri" data-quick="${i}">快速部署</button>`}
    </div>`).join('');
    box.querySelectorAll('[data-fill]').forEach(b=>b.onclick=()=>{
      const m=items[+b.dataset.fill];
      const stem=(m.name||'model').replace(/\.[^.]+$/,'');
      const id=stem.toLowerCase().replace(/[^a-z0-9]+/g,'-').replace(/^-+|-+$/g,'').slice(0,40);
      const set=(sel,v)=>{ const el=document.querySelector(sel); if(el) el.value=v; };
      set('#d_model', m.path); set('#d_id', id); set('#d_name', stem);
      document.querySelector('#d_id')?.scrollIntoView({block:'center'});
      toast('已填入部署表单','ok');
    });
    box.querySelectorAll('[data-quick]').forEach(b=>b.onclick=async()=>{
      const m=items[+b.dataset.quick];
      b.disabled=true; b.textContent='部署中…';
      try{
        const r=await j('/api/quickdeploy',{method:'POST',headers:{'Content-Type':'application/json'},
          body:JSON.stringify({model_file:m.path})});
        if(!r.ok){ b.disabled=false; b.textContent='快速部署'; toast(r.say||'部署失败','err'); return; }
        toast('已创建实例 '+(r.id||'')+'，正在启动','ok');
        await loadAll();
        setView('models', document.querySelector('[data-v="models"]'));
      }catch(e){ b.disabled=false; b.textContent='快速部署'; toast('部署失败：'+e.message,'err'); }
    });
  })();
}

/* ---------- 聊天发送 ---------- */
function pushChat(){ renderChat(); }
const SSTAT = {model_ms:0, tool_ms:0, ttft_sum:0, ttft_n:0, tokens:0, rounds:0, steps:0, dec_tokens:0, dec_ms:0};
const TSTAT = {prompt:0, out:0, cached:0, last_prompt:0};
function fmtDur(ms){ const s=Math.round(ms/1000); const m=Math.floor(s/60); return m? `${m} 分 ${s%60} 秒` : `${s} 秒`; }
function updateSessStat(){
  const b=document.querySelector('#sessStatBtn');
  const tps = SSTAT.dec_ms>0 ? (SSTAT.dec_tokens/(SSTAT.dec_ms/1000)) : 0;
  if(b) b.textContent = `${SSTAT.rounds} 轮 · ${tps>0?tps.toFixed(0)+' tok/s':'—'}`;
  const set=(id,v)=>{ const e=document.querySelector(id); if(e) e.textContent=v; };
  set('#sp_model', fmtDur(SSTAT.model_ms));
  set('#sp_tool', fmtDur(SSTAT.tool_ms));
  set('#sp_ttft', SSTAT.ttft_n? (SSTAT.ttft_sum/SSTAT.ttft_n).toFixed(1)+' 秒' : '—');
  set('#sp_tps', tps>0? tps.toFixed(1)+' tok/s' : '—');
  set('#sp_round', `${SSTAT.rounds} / ${SSTAT.steps}`);
  const fmtN=n=>Number(n||0).toLocaleString('en-US');
  const hit = TSTAT.prompt>0? (TSTAT.cached/TSTAT.prompt*100):0;
  set('#tk_total', fmtN(TSTAT.prompt+TSTAT.out));
  set('#tk_hit', TSTAT.prompt? hit.toFixed(1)+'%':'—');
  set('#tk_uncached', fmtN(Math.max(0,TSTAT.prompt-TSTAT.cached))+' tok');
  set('#tk_cached', fmtN(TSTAT.cached)+' tok');
  set('#tk_out', fmtN(TSTAT.out)+' tok');
  const inst=curInst()||{};
  const ctxTotal=inst.ctx||0;
  const used=TSTAT.last_prompt||0;
  const sysTok=3000;
  const toolTok=ADVPERM?12300:0;
  const msgTok=Math.round(CHAT.reduce((a,m)=>a+String(m.content||'').length,0)/1.7);
  let est=sysTok+toolTok+msgTok;
  let usedShown=used||est;
  const scale=used>0&&est>0? used/est : 1;
  const sysS=Math.round(sysTok*scale), toolS=Math.round(toolTok*scale), msgS=Math.round(msgTok*scale);
  const pct=ctxTotal? Math.min(100, usedShown/ctxTotal*100):0;
  set('#ctx_pct', pct.toFixed(0)+'%');
  const shortN=n=> n>=1e6? (n/1e6).toFixed(1)+'M' : n>=1e3? Math.round(n/1e3)+'K' : String(n);
  set('#ctx_used', usedShown? '~'+shortN(usedShown):'0');
  set('#ctx_total', ctxTotal? '~'+shortN(ctxTotal):'—');
  set('#cb_sysv', '~'+fmtN(sysS)); set('#cb_toolv', '~'+fmtN(toolS)); set('#cb_msgv', '~'+fmtN(msgS));
  const denom=Math.max(1, sysS+toolS+msgS);
  const w=(id,n)=>{ const e=document.querySelector(id); if(e) e.style.width=(n/denom*100).toFixed(1)+'%'; };
  w('#cb_sys',sysS); w('#cb_tool',toolS); w('#cb_msg',msgS);
}

async function send(){
  if(busy) return;
  const text=$('#input').value.trim(); if(!text) return;
  if(!CUR){ toast('先选择一个实例','warn'); $('#instChip').focus(); return; }
  $('#input').value=''; $('#input').style.height='auto';
  if(!SESS.active){ await newSession(); }
  const sid0 = SESS.active, chat0 = CHAT;
  chat0.push({role:'user',content:text}); renderChat();
  const holder=document.createElement('div'); holder.className='msg a';
  holder.innerHTML=`<div class="ai" id="live"><span class="thinking">正在思考…</span></div>`;
  $('#chat').appendChild(holder);
  const live=holder.querySelector('#live');
  busy=true; $('#send').disabled=true; let acc='';
  const t0=performance.now(); let firstAt=null, usage=null, timings=null, lastMark=t0, ttftOverride=null, reasoningText='';
  const toolEvents=[];
  try{
    const r=await fetch(API+'/api/chat',{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({instance:CUR,messages:chat0,stream:true,advanced:ADVPERM,
        adv_perm:ADV_CFG.perm, adv_web:ADV_CFG.web, adv_reason:ADV_CFG.reason,
        reasoning:ADV_CFG.reason, effort:(document.querySelector('#effortSel')||{}).value||'auto',
        stream_options:{include_usage:true}})});
    if(!r.ok) throw new Error('HTTP '+r.status+' '+(await r.text()).slice(0,200));
    const rd=r.body.getReader(), dec=new TextDecoder(); let buf='';
    while(true){ const {value,done}=await rd.read();
      if(value) buf+=dec.decode(value,{stream:true});
      if(done) buf+='\n\n';
      const parts=buf.split('\n\n'); buf=parts.pop()||'';
      for(const p of parts){
        const line=p.trim(); if(!line.startsWith('data:')) continue;
        const data=line.slice(5).trim(); if(!data||data==='[DONE]'||data==='keepalive') continue;
        let jj; try{ jj=JSON.parse(data); }catch(e){ continue; }
        if(jj.moestrata_tool){
          SSTAT.tool_ms += performance.now()-lastMark; SSTAT.steps++; lastMark=performance.now();
          const t=jj.moestrata_tool;
          toolEvents.push({name:t.name||'', summary:t.summary||'', file:t.file||''});
          const d=document.createElement('div'); d.className='mut';
          d.style.fontSize='11px'; d.style.margin='2px 0';
          d.textContent='🔧 '+(t.summary||t.name||'工具调用');
          holder.insertBefore(d, live);
          if(t.file){
            const f=String(t.file); const ext=(f.split('.').pop()||'').toLowerCase();
            const isImg=['png','jpg','jpeg','webp','gif'].includes(ext);
            const isVid=['mp4','webm','mov'].includes(ext);
            const card=document.createElement('div'); card.className='file-card';
            card.innerHTML=`${isImg?`<img src="/api/file?path=${encodeURIComponent(f)}">`:isVid?`<video src="/api/file?path=${encodeURIComponent(f)}" controls></video>`:''}
              <span class="fp">${esc(f)}</span>
              <button class="btn xs" data-open="${esc(f)}">打开</button>
              <button class="btn xs" data-prev="${esc(f)}">预览</button>`;
            holder.insertBefore(card, live);
            card.querySelector('[data-open]').onclick=()=>j('/api/open?path='+encodeURIComponent(f));
            card.querySelector('[data-prev]').onclick=()=>window.open(API+'/api/file?path='+encodeURIComponent(f),'_blank');
          }
        }
        if(jj.moestrata_reasoning){ reasoningText=jj.moestrata_reasoning; }
        if(jj.moestrata_team){
          const t=jj.moestrata_team; const d=document.createElement('div'); d.className='mut';
          d.style.fontSize='11px'; d.style.margin='2px 0';
          const phase=t.phase;
          let txt='';
          if(phase==='plan') txt=`◆ ${t.name||'团队'} 规划中（${t.members||0} 名成员）`;
          else if(phase==='tasks') txt=`◆ 拆出 ${(t.tasks||[]).length} 个子任务`;
          else if(phase==='worker') txt=`▸ ${t.title||'成员'}完成`;
          else if(phase==='worker_error') txt=`⚠ 成员失败：${t.error||''}`;
          else if(phase==='merge') txt='◆ 校验合并…';
          else if(phase==='done') txt=`◆ 团队完成 · ${(t.wall_s||0).toFixed(1)} s`;
          if(txt){ d.textContent=txt; holder.insertBefore(d, live); }
        }
        if(jj.usage) usage=jj.usage;
        if(jj.timings) timings=jj.timings;
        if(jj.moestrata_stats){
          const s=jj.moestrata_stats;
          timings=Object.assign({}, timings||{}, s);
          usage=Object.assign({}, usage||{}, {prompt_tokens:s.prompt_tokens, completion_tokens:s.completion_tokens});
          if(s.ttft>0) ttftOverride=s.ttft;
        }
        const d=jj.choices?.[0]?.delta||{};
        if(d.reasoning_content){
          reasoningText += d.reasoning_content;
          if(ADV_CFG.reason){
            let rp=holder.querySelector('.reason-live');
            if(!rp){ rp=document.createElement('details'); rp.className='reason reason-live'; rp.open=true;
              rp.innerHTML='<summary>推理过程</summary><pre></pre>'; holder.insertBefore(rp, live); }
            const pre=rp.querySelector('pre'); pre.textContent=reasoningText; pre.scrollTop=pre.scrollHeight;
          }
        }
        if(d.content && firstAt===null) firstAt=performance.now();
        if(d.content){ acc+=d.content; live.textContent=acc; live.classList.add('streaming');
          if(!live.querySelector('.live-stats')){ const f=document.createElement('div'); f.className='msg-stats live-stats'; live.appendChild(f); }
          const estTok=Math.max(1, Math.round(acc.length/1.7));
          live.querySelector('.live-stats').innerHTML=`<span>生成中 · ≈ ${estTok} tok</span>`;
          lastMark=performance.now();
          $('#view').scrollTop=$('#view').scrollHeight; }
      }
      if(done) break;
    }
  }catch(e){ acc+=(acc?'\n\n':'')+'⚠ '+e.message; }
  if(ADV_CFG.reason && reasoningText.trim()){
    const old=holder.querySelector('.reason-live'); if(old) old.remove();
    const det=document.createElement('details'); det.className='reason';
    det.innerHTML=`<summary>推理过程</summary><pre>${esc(reasoningText)}</pre>`;
    holder.insertBefore(det, live);
  }
  busy=false; $('#send').disabled=false;
  if(!acc.trim()) acc='（这一轮没有返回内容）';
  const endAt=performance.now();
  const tokens = usage?.completion_tokens ?? timings?.predicted_n ?? Math.max(1, Math.round(acc.length/1.7));
  const ttft = ttftOverride!=null ? ttftOverride : ((firstAt??endAt)-t0)/1000;
  const genS = Math.max(0.05,(endAt-(firstAt??endAt))/1000);
  let tps = null;
  let decS = genS;
  if(timings?.predicted_ms>0 && timings?.predicted_n>0){
    decS = timings.predicted_ms/1000;
    tps = timings.predicted_n/decS;
  } else if(timings?.predicted_per_second>0 && timings.predicted_per_second<500){
    tps = timings.predicted_per_second;
    decS = tokens/Math.max(tps,0.1);
  }
  // 没有引擎 timings 时，只有流式时间足够长才用墙钟估算；否则宁可显示 —
  if(tps==null && genS>0.3){
    const w = tokens/genS;
    if(w>0 && w<500) tps = w;
  }
  if(tps!=null && !(tps>0.5)) tps = null;
  const inst = curInst();
  const total = usage?.total_tokens ?? (tokens + (timings?.prompt_n??0));
  const ctxpct = inst?.ctx ? (total/inst.ctx*100) : null;
  const cacheN = timings?.cache_n ?? 0, freshN = timings?.prompt_n ?? null;
  const promptTotal = freshN!=null ? cacheN + freshN : (usage?.prompt_tokens ?? null);
  const hit = (cacheN && promptTotal) ? (cacheN/promptTotal*100) : null;
  const ppsRaw = timings?.prompt_per_second;
  const pps = (ppsRaw>10 && ppsRaw<5000) ? ppsRaw : null;
  chat0.push({role:'assistant',content:acc,stats:{ttft,tps,tokens,prompt:promptTotal,ctxpct,hit,pps},
    tools:toolEvents.slice(), reasoning:reasoningText}); if(SESS.active===sid0) renderChat();
  const pTok = usage?.prompt_tokens ?? ((timings?.prompt_n??0)+(timings?.cache_n??0));
  const cTok = usage?.prompt_tokens_details?.cached_tokens ?? timings?.cache_n ?? 0;
  TSTAT.prompt += pTok; TSTAT.out += tokens; TSTAT.cached += cTok; TSTAT.last_prompt = pTok;
  SSTAT.model_ms += (decS>0?decS:genS)*1000; SSTAT.ttft_sum += ttft; SSTAT.ttft_n++; SSTAT.tokens += tokens; SSTAT.rounds++;
  if(tps!=null){ SSTAT.dec_tokens += tokens; SSTAT.dec_ms += decS*1000; }
  updateSessStat();
  persistSession(chat0, sid0);
}

/* ---------- 设置 / 一键优化 ---------- */
async function openSettings(){
  openSheet(`<h3>模型设置</h3><div class="sub">启动 / 停止在这里；参数与一键优化在实例卡片上。</div><div id="set_box">${skeletonRows(4)}</div>`, 560);
  try{
    const r=await j('/api/instances'); const ms=(r.instances)||[];
    const box=document.querySelector('#set_box'); if(!box) return;
    box.innerHTML=ms.map(m=>`<div class="mrow">
      <span class="dot ${m.alive?'on':'off'}"></span>
      <div style="min-width:0"><div class="nm">${esc(m.name||m.id)}</div>
        <div class="mi">${esc(m.url||'—')} · ${esc(m.engine||'—')} · ctx ${ctxText(m.ctx)} ${m.alive?'· 运行中':'· 未加载'}</div></div>
      <div class="sp"></div>
      <button class="btn sm" data-ms-stop="${esc(m.id)}" ${m.alive?'':'disabled'}>停止</button></div>`).join('')||'<div class="empty-inline">还没有实例</div>';
    document.querySelectorAll('[data-ms-stop]').forEach(b=>b.onclick=()=>{
      j('/api/instances/'+b.dataset.msStop+'/stop',{method:'POST'}).then(d=>{
        toast(d.say||'已停止', d.ok===false?'err':'ok'); closeSheet(); loadAll();
      }).catch(e=>toast('停止失败：'+e.message,'err'));
    });
  }catch(e){
    const box=document.querySelector('#set_box');
    if(box) box.innerHTML=`<div class="empty-inline">读取失败：${esc(e.message)}</div>`;
  }
}


async function dlSheet(id){
  const started=Date.now();
  const gib=n=>((n||0)/1073741824).toFixed(2)+' GiB';
  openSheet(`<h3>下载 Engram/PLE 记忆表</h3>
    <div class="sub">魔搭 / hf-mirror 优先，均不可达再走代理；分片会同时出现在「下载」页，可暂停/取消。</div>
    <div class="dt-prog" style="margin-top:12px">
      <div class="dt-line"><b id="md_cur">准备中…</b><span class="mut" id="md_eta">已用 0s</span></div>
      <div class="sc-bar" style="height:6px"><b id="md_bar" style="width:0%"></b></div>
      <div class="mut" id="md_cnt" style="margin-top:6px;font-size:11px">0 / —</div>
    </div>
    <div id="md_log" class="adv-log" style="max-height:260px;overflow:auto;margin-top:10px;font-size:11px"><div class="mut">开始…</div></div>
    <div class="sheet-foot"><button class="btn pri" id="md_go">在下载页查看</button>
      <button class="btn" id="md_bg">后台运行，关闭</button></div>`, 640);
  document.querySelector('#md_bg').onclick=()=>closeSheet();
  document.querySelector('#md_go').onclick=()=>{ closeSheet(); setView('downloads'); };
  const r=await j('/api/engram/fetch',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id})});
  if(!r.ok){
    const c=document.querySelector('#md_cur'); if(c) c.textContent=r.say||'启动失败';
    toast(r.say||'启动失败','err'); return;
  }
  let seen=0;
  const tick=async()=>{
    const st=await j('/api/engram/fetch/status?id='+encodeURIComponent(id)).catch(()=>null);
    if(!st) return;
    const eta=document.querySelector('#md_eta'); if(eta) eta.textContent='已用 '+Math.round((Date.now()-started)/1000)+' s';
    const cur=document.querySelector('#md_cur'); if(cur && st.current) cur.textContent=st.current;
    const bar=document.querySelector('#md_bar'), cnt=document.querySelector('#md_cnt');
    const total=st.total||0, done=st.done||0;
    if(bar && total) bar.style.width=Math.round(done*100/total)+'%';
    if(cnt) cnt.textContent=`${done} / ${total||'—'} 分片 · ${gib(st.bytes)} / ${gib(st.bytes_total)}`;
    const log=document.querySelector('#md_log'); const arr=st.log||[];
    if(log && arr.length>seen){ arr.slice(seen).forEach(l=>log.insertAdjacentHTML('beforeend',`<div class="mut">${esc(l.msg||l)}</div>`)); seen=arr.length; log.scrollTop=log.scrollHeight; }
    if(st.phase==='done'){ if(bar) bar.style.width='100%'; toast(st.say||'下载完成','ok'); return; }
    if(st.phase==='failed'){ toast(st.say||'下载失败','err'); return; }
    setTimeout(tick,2000);
  };
  setTimeout(tick,800);
}


function tuneReportHTML(st){
  const r=st&&st.report; if(!r) return '';
  const m=r.memtable||{};
  const mem = m.present
    ? `${m.kind==='ple'?'PLE':(m.kind==='engram'?'Engram':'Engram/PLE')} 已启用 · ${((m.bytes||0)/1073741824).toFixed(1)} GiB`
    : '未启用（包内没有记忆表）';
  const est = m.present ? `调用约 ${(m.calls_est||0).toLocaleString()} 次 · 读取约 ${(m.read_mib_s_est||0).toFixed(0)} MiB/s（估算）` : '';
  return `<div class="card-sub" style="margin-top:10px">
    <div class="kv"><b>解码</b><span>最高 ${(r.decode_max||0).toFixed(1)} · 最低 ${(r.decode_min||0).toFixed(1)} · 平均 ${(r.decode_avg||0).toFixed(1)} · 最终 ${(r.decode_final||0).toFixed(1)} tok/s</span></div>
    <div class="kv"><b>预填充 / 首字</b><span>${(r.prefill_tps||0).toFixed(0)} tok/s · ${(r.ttft_s||0).toFixed(2)} s</span></div>
    <div class="kv"><b>上下文</b><span>ctx ${r.ctx||'—'} · kv ${esc(r.kv||'—')} · ubatch ${r.ubatch??'—'} · ncmoe ${r.ncmoe??'—'} · threads ${r.threads??'—'}</span></div>
    <div class="kv"><b>记忆表</b><span>${mem}${est?' · '+est:''}</span></div>
    ${m.note?`<div class="mut" style="font-size:10.5px;margin-top:2px">${esc(m.note)}</div>`:''}
  </div>`;
}

async function runAiDeepTune(id, opt){
  const t0=Date.now(); RUNNING.tune={id,started:t0,ai:true}; updateTaskDot();
  const gib=n=>((n||0)/1073741824).toFixed(1)+' GiB';
  openSheet(`<h3>AI 深度调优 · ${esc(id)}</h3>
    <div class="sub">${opt.kind==='cloud'?'云端':'本地'} AI · 思考 ${esc(opt.effort)} · 网络搜索 ${opt.web?'开':'关'}。左侧是智能体过程（思考略过），右侧是实测进度。</div>
    <div style="display:flex;gap:14px;margin-top:12px;align-items:flex-start">
      <div style="width:400px;flex:none;border-right:1px solid var(--line);padding-right:12px">
        <div class="gt">AI 智能体</div>
        <div id="ai_log" class="adv-log" style="height:410px;overflow:auto;font-size:11.5px;line-height:1.7"></div>
        <pre id="ai_out" style="white-space:pre-wrap;font-size:10.5px;max-height:170px;overflow:auto;margin:8px 0 0;color:var(--fg2)"></pre>
      </div>
      <div style="flex:1;min-width:0">
        <div id="ai_right">
          <div class="dt-line"><span style="display:inline-flex;align-items:center;gap:8px;min-width:0"><span class="spinner" id="ai_spin"></span><b id="ai_cur" style="font-weight:600">等待 AI 分析…</b></span>
            <span class="tag" id="ai_phase">AI</span><span class="mut" id="ai_eta">已用 0s</span></div>
          <div class="stage-bar" id="ai_stages"></div>
          <div class="mut" id="ai_cnt" style="margin-top:6px;font-size:11px"></div>
          <div class="mut" id="ai_hint" style="margin-top:6px;font-size:11px"></div>
        </div>
        <div id="ai_tlog" class="adv-log" style="height:330px;overflow:auto;margin-top:10px;font-size:11px"></div>
      </div>
    </div>
    <div class="sheet-foot"><button class="btn" id="ai_close">后台运行，关闭</button></div>`, 1080);
  const q=s=>document.querySelector(s);
  const log=q('#ai_log'), out=q('#ai_out');
  q('#ai_close').onclick=()=>closeSheet();
  const alog=h=>{ if(!log) return; log.insertAdjacentHTML('beforeend',`<div>${h}</div>`); log.scrollTop=log.scrollHeight; };
  let pending='', flushTimer=null, started=false, done=false, thinkEl=null;
  const thinkTimer=setInterval(()=>{ if(done||started) return; const sec=Math.round((Date.now()-t0)/1000);
    if(!thinkEl && log){ thinkEl=document.createElement('div'); thinkEl.className='mut'; thinkEl.style.opacity='.75'; log.appendChild(thinkEl); }
    if(thinkEl) thinkEl.innerHTML='<span class="spinner" style="display:inline-block;vertical-align:-2px;margin-right:6px"></span>模型思考中… 已用 '+sec+'s';
  },1000);
  const flush=()=>{ if(out && pending){ out.textContent+=pending; out.scrollTop=out.scrollHeight; } pending=''; flushTimer=null; };
  const timer=setInterval(()=>{ const e=q('#ai_eta'); if(e) e.textContent='已用 '+Math.round((Date.now()-t0)/1000)+' s'; if(done) clearInterval(timer); }, 1000);

  async function begin(cands){
    if(started) return; started=true; const sp=document.querySelector('#ai_spin'); if(sp) sp.style.display='inline-block'; clearInterval(thinkTimer); if(thinkEl){ thinkEl.remove(); thinkEl=null; }
    const cur=q('#ai_cur'); if(cur) cur.textContent='正在启动实测（含基线测速）…';
    const rr=await j('/api/instances/'+encodeURIComponent(id)+'/deep_tune',{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({gpu:opt.gpu||'',mem:!!opt.mem,ctx:opt.ctx||0,ai_candidates:cands||[]})});
    if(!rr.ok){ const sp=document.querySelector('#ai_spin'); if(sp) sp.style.display='none'; alog(`<span style="color:var(--err)">启动实测失败：${esc(rr.say||'')}</span>`); return; }
    let seen=0;
    const tick=async()=>{
      if(done) return;
      const st=await j('/api/instances/'+encodeURIComponent(id)+'/tune_status').catch(()=>null);
      if(!st) return;
      const cur=q('#ai_cur'), ph=q('#ai_phase'), cnt=q('#ai_cnt'), hint=q('#ai_hint'), stagesEl=q('#ai_stages'), tlog=q('#ai_tlog');
      if(cur) cur.textContent = st.total ? (st.current||'实测中…') : '基线测速中…';
      const stage=st.stage||0, stageNames=st.stages||[];
      if(stagesEl){
        if(!stagesEl.children.length && stageNames.length){
          stagesEl.innerHTML=stageNames.map((n,i)=>`<i title="${i+1}. ${esc(n)}"></i>`).join('');
        }
        [...stagesEl.children].forEach((el,i)=>el.className=(i+1<stage?'on':(i+1===stage?'cur':'')));
      }
      if(ph){ ph.textContent=stage?`${stage}/11 · ${st.stage_label||''}`:'AI'; ph.className='tag '+(stage>=9?'warn':'ok'); }
      if(st.total){ if(cnt) cnt.textContent=`${st.done||0} / ${st.total} · 最快 ${(st.best_tps||st.baseline_tps||0).toFixed(1)} tok/s${st.ai_added?` · AI 补充 ${st.ai_added}`:''}`; }
      if(hint) hint.textContent=stage>=9?'正在确认最优参数、重启并最终复测，通常 1–3 分钟…':'';
      const logs=st.log||[];
      if(tlog && logs.length>seen){ if(seen===0) tlog.innerHTML=''; logs.slice(seen).forEach(l=>tlog.insertAdjacentHTML('beforeend',`<div class="mut">${esc(l.msg||l)}</div>`)); seen=logs.length; tlog.scrollTop=tlog.scrollHeight; }
      if(st.phase==='done' && st.error){
        done=true; RUNNING.tune=null; updateTaskDot(); clearInterval(thinkTimer); if(thinkEl){thinkEl.remove();thinkEl=null;}
        alog(`<span style="color:var(--err)">✕ ${esc(st.error)}</span>`);
        openSheet(`<h3>调优中止</h3><p class="sub" style="margin:8px 0">${esc(st.error)}</p>
          <div class="sheet-foot"><button class="btn" onclick="closeSheet()">关闭</button></div>`);
        toast('调优中止：'+st.error,'err'); return;
      }
      if(st.phase==='done'){
        done=true; RUNNING.tune=null; updateTaskDot(); const sp0=document.querySelector('#ai_spin'); if(sp0) sp0.style.display='none'; clearInterval(thinkTimer); if(thinkEl){thinkEl.remove();thinkEl=null;} clearInterval(timer);
        const b=st.baseline_tps||0, f=st.best_tps||0, cb=st.candidate_best_tps||f;
        const hasBase=b>0, gain=hasBase?((f-b)/b*100):0, candGain=hasBase?((cb-b)/b*100):0;
        const better=hasBase&&candGain>1&&cb>b;
        const right=q('#ai_right');
        if(right) right.innerHTML=`<h3 style="margin:0 0 6px">${better?'调优完成 · 已提速':(hasBase?'调优完成 · 未找到更快的配置':'调优完成')}</h3>
          <div class="sub">耗时 ${st.elapsed||Math.round((Date.now()-t0)/1000)} 秒 · 候选 ${st.total||0} 个${st.ai_added?`（AI 补充 ${st.ai_added}）`:''} · 最优配置已应用</div>
          <div class="plan" style="margin-top:8px"><div class="plan-k">速度</div><div class="plan-v">${hasBase?`${b.toFixed(1)} → `:''}<b>${f.toFixed(1)}</b> tok/s ${hasBase?`<span class="tag ${better?'ok':'warn'}">${gain>=0?'+':''}${gain.toFixed(1)}%</span>`:'<span class="tag warn">基线未测到</span>'}</div></div>
          <div class="mut" style="margin-top:6px">候选最好 ${cb.toFixed(1)} tok/s；最终复测 ${f.toFixed(1)} tok/s。</div>
          ${(!better&&hasBase)?'<div class="mut" style="margin-top:4px">没有找到更快的配置，已恢复原来的参数。</div>':''}
          ${tuneReportHTML(st)}
          ${st.best_cfg?`<div class="mut" style="margin-top:8px">已应用：kv ${esc(st.best_cfg.kv||'—')} · ncmoe ${st.best_cfg.ncmoe??'—'} · ubatch ${st.best_cfg.ubatch??'—'} · threads ${st.best_cfg.threads??'—'}</div>`:''}
          <div class="sheet-foot"><button class="btn pri" id="ai_again">重新调优</button>
            <button class="btn" id="ai_done">完成</button></div>`;
        const bd=document.querySelector('#ai_done'); if(bd) bd.onclick=()=>{ closeSheet(); renderModels(); };
        const ag=document.querySelector('#ai_again'); if(ag) ag.onclick=()=>{ closeSheet(); deepTune(id); };
        alog(`<span style="color:var(--ok)">✓ 调优完成：${f.toFixed(1)} tok/s</span>`);
        return;
      }
      setTimeout(tick,1500);
    };
    setTimeout(tick,1200);
  }

  let resp;
  try{
    resp=await fetch('/api/instances/'+encodeURIComponent(id)+'/ai_tune',{method:'POST',headers:{'Content-Type':'application/json'},
      body:JSON.stringify({target:opt.kind==='local'?opt.target:'', cloud:opt.kind==='cloud'?opt.target:'', effort:opt.effort, web:!!opt.web})});
  }catch(e){ alog(`<span style="color:var(--err)">AI 请求失败：${esc(e.message)}</span>`); return; }
  if(!resp.ok || !resp.body){ alog(`<span style="color:var(--err)">AI 接口返回 ${resp.status}</span>`); return; }
  const rd=resp.body.getReader(), dec=new TextDecoder(); let buf='', rawDone=false;
  const onEvent=async ev=>{
    if(ev.type==='step') alog(`<span style="color:var(--ac)">▸ ${esc(ev.msg||'')}</span>`);
    else if(ev.type==='search') alog(`<span>🔎 ${esc(ev.msg||'')}</span>`);
    else if(ev.type==='tool') alog(`<span class="mut" style="padding-left:14px">${esc(ev.msg||'')}</span>`);
    else if(ev.type==='thinking') alog(`<span class="mut" style="opacity:.7">💭 ${esc(ev.msg||'')}</span>`);
    else if(ev.type==='delta'){ pending+=ev.text||''; if(!flushTimer) flushTimer=setTimeout(flush,120); }
    else if(ev.type==='error'){ const sp=document.querySelector('#ai_spin'); if(sp) sp.style.display='none'; alog(`<span style="color:var(--err)">✕ ${esc(ev.msg||'')}</span>`); }
    else if(ev.type==='result'){
      flush(); rawDone=true;
      const cands=(ev.candidates||[]).filter(c=>c&&c.field&&c.value);
      alog(`<span style="color:var(--ok);margin-top:4px">✓ ${esc(ev.summary||'分析完成')}</span>`);
      (ev.blind_spots||[]).slice(0,8).forEach(b=>alog(`<span class="mut">盲点：${esc(b.issue||b)}${b.why?' — '+esc(b.why):''}</span>`));
      (ev.risks||[]).slice(0,6).forEach(r=>alog(`<span class="mut">风险：${esc(r)}</span>`));
      cands.forEach(c=>alog(`<span class="mut">候选：${esc(c.field)} = ${esc(String(c.value))}${c.why?' — '+esc(c.why):''}</span>`));
      await begin(cands);
    }
  };
  while(true){
    const {value,done:d}=await rd.read(); if(d) break;
    buf+=dec.decode(value,{stream:true});
    let i;
    while((i=buf.indexOf('\n'))>=0){
      const line=buf.slice(0,i).trim(); buf=buf.slice(i+1);
      if(!line) continue;
      try{ await onEvent(JSON.parse(line)); }catch(e){}
    }
  }
  flush();
  if(!started && !rawDone){ alog('<span style="color:var(--err)">AI 没有返回结果</span>'); }
}

function updateTaskDot(){
  const b=document.querySelector('#taskTop'); if(!b) return;
  const d=b.querySelector('.task-dot'); if(d) d.hidden=!RUNNING.tune;
}
async function showRunningTask(){
  if(!RUNNING.tune){ toast('当前没有运行中的任务','warn'); return; }
  const id=RUNNING.tune.id, t0=RUNNING.tune.started||Date.now();
  openSheet(`<h3>运行任务 · ${esc(id)}</h3>
    <div class="sub">调优在后台继续；关闭此窗口不会中断。</div>
    <div class="dt-line" style="margin-top:10px"><span style="display:inline-flex;align-items:center;gap:8px;min-width:0"><span class="spinner" id="rt_spin"></span><b id="rt_cur" style="font-weight:600">等待状态…</b></span><span class="mut" id="rt_eta"></span></div>
    <div class="sc-bar" style="height:6px;margin-top:6px"><b id="rt_bar" style="width:0%"></b></div>
    <div class="mut" id="rt_cnt" style="margin-top:6px;font-size:11px"></div>
    <div class="mut" style="margin-top:8px;font-size:11px">AI 分析 / 工具过程</div>
    <div id="rt_ai" class="adv-log" style="max-height:150px;overflow:auto;margin-top:4px;font-size:11px"></div>
    <div id="rt_log" class="adv-log" style="max-height:240px;overflow:auto;margin-top:8px;font-size:11.5px"></div>
    <div class="sheet-foot"><button class="btn" onclick="closeSheet()">后台运行，关闭</button></div>`,620);
  let seen=0, seenAI=0, thinkAcc='', thinkEl=null, done=false;
  const tick=async()=>{
    if(done) return;
    const st=await j('/api/instances/'+encodeURIComponent(id)+'/tune_status').catch(()=>null);
    const sec=Math.round((Date.now()-t0)/1000);
    const eta=document.querySelector('#rt_eta'); if(eta) eta.textContent='已用 '+sec+' s';
    const ai=st&&Array.isArray(st.ai_log)?st.ai_log:[];
    if(ai.length>seenAI){
      const ab=document.querySelector('#rt_ai');
      if(ab){
        if(seenAI===0) ab.innerHTML='';
        ai.slice(seenAI).forEach(e=>{
          if(e.type==='delta'){ thinkAcc=(thinkAcc+(e.text||'')).slice(-12000); }
          else if(e.type==='result'){ ab.insertAdjacentHTML('beforeend',`<div style="color:var(--ok)">✓ ${esc(e.summary||'分析完成')}</div>`); }
          else if(e.type==='error'){ ab.insertAdjacentHTML('beforeend',`<div style="color:var(--err)">✕ ${esc(e.msg||'')}</div>`); }
          else if(e.msg){ ab.insertAdjacentHTML('beforeend',`<div class="mut">${esc(e.msg)}</div>`); }
        });
        if(thinkAcc){
          if(!thinkEl){ thinkEl=document.createElement('div'); thinkEl.className='mut'; thinkEl.style.cssText='white-space:pre-wrap;border-top:1px dashed var(--line-soft);margin-top:4px;padding-top:4px'; ab.appendChild(thinkEl); }
          thinkEl.textContent=thinkAcc.slice(-2000);
        }
        ab.scrollTop=ab.scrollHeight;
      }
      seenAI=ai.length;
    }
    if(st && st.phase){
      const cur=document.querySelector('#rt_cur'); if(cur) cur.textContent=st.current||st.stage_label||(st.ai_phase==='running'?'AI 分析中…':'运行中…');
      if(st.total){ const bar=document.querySelector('#rt_bar'); if(bar) bar.style.width=Math.round((st.done||0)*100/st.total)+'%';
        const cnt=document.querySelector('#rt_cnt'); if(cnt) cnt.textContent=`${st.done||0} / ${st.total} · 当前最快 ${(st.best_tps||st.baseline_tps||0).toFixed(1)} tok/s`; }
      const log=document.querySelector('#rt_log'), logs=st.log||[];
      if(log && logs.length>seen){ if(seen===0) log.innerHTML=''; logs.slice(seen).forEach(l=>log.insertAdjacentHTML('beforeend',`<div class="mut">${esc(l.msg||l)}</div>`)); seen=logs.length; log.scrollTop=log.scrollHeight; }
      if(st.phase==='done'){
        done=true; const sp=document.querySelector('#rt_spin'); if(sp) sp.style.display='none';
        if(st.error){ document.querySelector('#rt_cur').textContent='已中止'; toast('调优中止：'+st.error,'err'); }
        else toast('调优任务已完成','ok');
        RUNNING.tune=null; updateTaskDot(); return;
      }
    } else {
      const cur=document.querySelector('#rt_cur'); if(cur) cur.textContent=(RUNNING.tune.ai?'AI 分析中…':'准备中…');
    }
    setTimeout(tick,1500);
  };
  setTimeout(tick,300);
}
async function deepTune(id){
  openSheet(`<h3>深度调优 · ${esc(id)}</h3>
    <div class="sub">内置策略引擎决定引擎与候选参数，然后逐个重启实测；约 2–5 分钟，有进度条。</div>
    <div class="card-sub" style="margin-top:10px">
      <div class="grid2" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:10px">
        <label class="field"><span>目标上下文</span><div class="combo-wrap"><input id="dt_ctx" placeholder="128k" autocomplete="off"></div></label>
        <label class="field"><span>调优使用的显卡</span><select id="dt_gpu"><option value="">当前显卡</option></select></label>
        <label class="field"><span>优化目标</span><select id="dt_pri">
          <option value="speed">速度最快</option><option value="balance">均衡</option><option value="quality">质量 / 长文</option></select></label>
        <label class="field"><span>需要视觉</span>
          <div style="height:34px;display:flex;align-items:center"><label class="ck"><input type="checkbox" id="dt_vis"><span>要能看图</span></label></div></label>
        <label class="field"><span>允许格式转换</span>
          <div style="height:34px;display:flex;align-items:center"><label class="ck"><input type="checkbox" id="dt_conv" checked><span>可转 basalt 等</span></label></div></label>
        <label class="field"><span>Engram/PLE 记忆表</span>
          <div style="height:34px;display:flex;align-items:center"><label class="ck"><input type="checkbox" id="dt_mem" disabled><span>缺失时自动下载</span></label></div></label>
        <label class="field"><span>AI 辅助调优</span>
          <div style="height:34px;display:flex;align-items:center"><label class="ck"><input type="checkbox" id="dt_ai"><span>启用</span></label></div></label>
        <label class="field" id="dt_nv_field" hidden><span>NVFP4 加速（50 系）</span>
          <div style="height:34px;display:flex;align-items:center;gap:6px">
            <label class="ck"><input type="checkbox" id="dt_nvfp4" disabled><span id="dt_nv_txt">50 系专属</span></label>
            <button class="btn xs" id="dt_nv_go" hidden>去转换</button>
          </div></label>
      </div>
      <div id="dt_ai_box" hidden style="margin-top:10px;padding-top:10px;border-top:1px solid var(--line)">
        <div class="grid2" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:10px">
          <label class="field"><span>AI 模型</span><select id="dt_ai_model"></select></label>
          <label class="field"><span>思考强度</span><select id="dt_ai_effort">
            <option value="low">low</option><option value="medium">medium</option>
            <option value="high" selected>high（默认）</option><option value="xhigh">xhigh</option><option value="max">max</option>
            <option value="off">off</option></select></label>
          <label class="field"><span>网络搜索</span>
            <div style="height:34px;display:flex;align-items:center"><label class="ck"><input type="checkbox" id="dt_ai_web" checked><span>允许联网检索</span></label></div></label>
        </div>
        <div class="mut" style="font-size:11px;margin-top:6px">开始前把引擎规则、实例参数和规则候选投给 AI，让它找盲点并补充候选；左侧会显示智能体的工作过程（不显示思考正文）。</div>
      </div>
    </div>
    <div id="dt_plan" style="margin-top:10px"><div class="mut">读取硬件与模型信息…</div></div>
    <div class="sheet-foot"><button class="btn pri" id="dt_go" disabled>开始实测</button>
      <button class="btn" onclick="closeSheet()">取消</button></div>`, 680);
  bindSizeCombo(document.querySelector('#dt_ctx'), SIZE_CTX_PRESETS);
  const q=s=>document.querySelector(s);
  { const i0=(INST||[]).find(x=>x.id===id);
    if(i0 && i0.ctx && !q('#dt_ctx').value) q('#dt_ctx').value=fmtSize(i0.ctx); }
  let plan=null;
  const aiBox=q('#dt_ai_box'), aiToggle=q('#dt_ai');
  if(aiToggle) aiToggle.onchange=()=>{ if(aiBox) aiBox.hidden=!aiToggle.checked; };
  (async()=>{ try{
      if(!CLOUD.length){ try{ CLOUD=((await j('/api/cloud')).providers||[]); }catch(e){} }
      const sel=q('#dt_ai_model'); const opts=[];
      (INST||[]).forEach(i=>opts.push([`local:${i.id}`,`本地 · ${i.name||i.id}`]));
      (CLOUD||[]).filter(c=>c.enabled!==false).forEach(c=>opts.push([`cloud:${c.id}`,`云端 · ${c.name||c.id} · ${c.model||''}`]));
      if(sel) sel.innerHTML=opts.map(([v,t])=>`<option value="${esc(v)}">${esc(t)}</option>`).join('')||'<option value="">没有可用模型</option>';
      if(sel && opts.some(([v])=>v===`local:${id}`)) sel.value=`local:${id}`;
  }catch(e){} })();
  (async()=>{ try{ const d=await j('/api/system'); const gpus=((d.data||d).gpu)||[];
      const sel=q('#dt_gpu');
      gpus.forEach((g,i)=>sel.insertAdjacentHTML('beforeend',`<option value="gpu${i}">GPU${i} · ${esc(g.name||'')} (${(g.vram_mib/1024).toFixed(0)}G)</option>`));
      const inst=(INST.find(x=>x.id===id)||{}); if(inst.gpu) sel.value=inst.gpu;
  }catch(e){} })();
  const load=async()=>{
    const prefs={ctx:parseSize(q('#dt_ctx').value,131072)||131072, priority:q('#dt_pri').value, vision:q('#dt_vis').checked, allow_convert:q('#dt_conv').checked};
    const r=await j('/api/instances/'+encodeURIComponent(id)+'/tune_plan',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(prefs)});
    if(!r.ok){ q('#dt_plan').innerHTML='<div class="mut">'+esc(r.say||'读取失败')+'</div>'; return; }
    plan=r; const rec=r.recommend||{}, cand=(r.plan&&r.plan.candidates)||[];
    { const nv=r.nvfp4||{}; const nvf=q('#dt_nv_field'), nvc=q('#dt_nvfp4'), nvt=q('#dt_nv_txt'), nvg=q('#dt_nv_go');
      if(nv.capable){
        if(nvf) nvf.hidden=false;
        if(nvc){ nvc.checked=!!nv.already; nvc.disabled=true;
          nvc.title=nv.already?'当前包已经是 NVFP4 加速格式':'当前包不是 NVFP4；用「格式转换」里的 NVFP4 加速包生成后再调优'; }
        if(nvt) nvt.textContent=nv.already?`NVFP4 · ${((nv.bytes||0)/1073741824).toFixed(1)} GiB`:'未转换';
        if(nvg){ nvg.style.display=nv.already?'none':''; nvg.onclick=()=>{ closeSheet(); setView('convert'); }; }
      } else if(nvf) nvf.hidden=true;
    }
    q('#dt_plan').innerHTML=`<div class="card-sub">
      <div class="kv"><b>引擎</b><span>${esc(rec.engine||'—')} <span class="mut">（当前 ${esc(rec.engine_now||'—')}）</span></span></div>
      <div class="kv"><b>理由</b><span>${esc(rec.why||'')}</span></div>
      <div class="kv"><b>候选</b><span>${cand.filter(c=>['ubatch','batch','threads','kv','ncmoe'].includes(c.field)).map(c=>c.field+'='+c.value).join(' · ')||'—'}</span></div>
      ${(r.last_tune)? (()=>{ const lt=r.last_tune; return `<div class="kv"><b>上次调优</b><span>${lt.baseline>0
        ? `${lt.baseline.toFixed(1)} → <b>${lt.final.toFixed(1)}</b> tok/s <span class="tag ${lt.gain>1?'ok':'warn'}">${lt.gain>=0?'+':''}${lt.gain.toFixed(1)}%</span>`
        : `最终复测 <b>${lt.final.toFixed(1)}</b> tok/s <span class="tag warn">基线未测到</span>`} <span class="mut">· ${fmtAgo(lt.at)}</span></span></div>`; })() : ''}
      ${(()=>{ const en=r.engram||{}; const kn=en.kind==='ple'?'PLE':(en.kind==='engram+ple'?'Engram + PLE':'Engram'); const kb=en.bytes?` · ${(en.bytes/1048576).toFixed(0)} MiB`:'';
        return `<div class="kv"><b>Engram/PLE 记忆表</b><span>
        ${en.present? `<span class="tag ok">已内置</span> <span class="mut">${kn}${kb}</span>`
          : en.supported? `<span class="tag warn">支持但缺失</span> <span class="mut">${esc(en.reason||'')}</span>
            <button class="btn sm pri" id="en_dl" style="margin-left:6px">立即下载</button>
            <button class="btn sm" id="en_repack" style="margin-left:4px" title="用官方 checkpoint 重建模型包">重建</button>`
          : `<span style="color:var(--err)">✕</span> <span class="mut">${esc(en.reason||'不支持')}</span>`}
      </span></div>`; })()}
    </div>`;
    { const en=r.engram||{}; const mem=q('#dt_mem');
      const mt=String((r.instance&&r.instance.memory_table)||'auto');
      if(mem){
        if(mt==='off'){ mem.checked=false; mem.disabled=true; mem.title='实例参数里设为「不启用」记忆表'; }
        else if(mt==='on'){ mem.checked=!en.present; mem.disabled=true; mem.title='实例参数里要求「必须启用记忆表」'; }
        else {
          const can=!!(en.supported||en.present); mem.disabled=!can; if(mem.disabled) mem.checked=false;
          mem.title=can?(en.present?'记忆表已内置，无需下载':'勾选后开始调优前自动下载缺失的记忆表（国内镜像优先，失败再走代理）'):'该模型不支持 Engram/PLE';
        }
      } }
    const edl=document.querySelector('#en_dl');
    if(edl) edl.onclick=()=>dlSheet(id);
    const er=document.querySelector('#en_repack');
    if(er) er.onclick=()=>{
      const mf=(r.instance&&r.instance.model_file)||'';
      const defOut=mf.replace(/\.basalt$/,'')+'-'+((r.engram&&r.engram.expect==='ple')?'ple':'engram')+'.basalt';
      const tdir=(r.engram&&r.engram.table_dir)||'';
      openSheet(`<h3>重建带 Engram/PLE 的模型包</h3>
        <div class="sub">${tdir?'已自动填入下载好的记忆表分片目录；Qwen 会在原包上原地追加 ple 段（保留撤销副本）。':'用官方 checkpoint（含 Engram/PLE 张量）重建，或指向已下载的分片目录做原地合并。'}</div>
        <label class="field" style="margin-top:10px"><span>checkpoint / 分片目录</span>
          <input id="er_ckpt" value="${esc(tdir)}" placeholder="/data/models-basalt/engram-dl/xxx-memory 或官方 checkpoint"></label>
        <label class="field"><span>输出文件（分片合并时忽略）</span><input id="er_out" value="${esc(defOut)}"></label>
        <div class="mut" style="font-size:11px">分片目录（含 ple-table/）走原地合并，只追加 ple 段；完整 checkpoint 走 basalt convert.py 重建新包。日志实时显示。</div>
        <div class="sheet-foot"><button class="btn pri" id="er_go">开始重建</button>
          <button class="btn" onclick="closeSheet()">取消</button></div>`, 600);
      document.querySelector('#er_go').onclick=async()=>{
        const ck=document.querySelector('#er_ckpt').value.trim();
        const out=document.querySelector('#er_out').value.trim();
        if(!ck){ toast('先填 checkpoint 目录','warn'); return; }
        const rr=await j('/api/engram/repack',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id,checkpoint:ck,out})});
        if(!rr.ok){ toast(rr.say||'启动失败','err'); return; }
        const t0=Date.now();
        openSheet(`<h3>重建中 · ${esc(id)}</h3>
          <div class="dt-line"><b id="er_cur">已启动转换…</b><span class="mut" id="er_eta">已用 0s</span></div>
          <div class="sc-bar" style="height:6px"><b style="width:35%;background:var(--ac)"></b></div>
          <div id="er_log" class="adv-log" style="max-height:300px;overflow:auto;margin-top:10px;font-size:11px"></div>
          <div class="sheet-foot"><button class="btn" id="er_bg">后台运行，关闭</button></div>`, 640);
        document.querySelector('#er_bg').onclick=()=>closeSheet();
        let seen=0;
        const poll=async()=>{
          const st=await j('/api/engram/repack/status?id='+encodeURIComponent(id)).catch(()=>null);
          if(!st) return;
          const eta=document.querySelector('#er_eta'); if(eta) eta.textContent='已用 '+Math.round((Date.now()-t0)/1000)+' s';
          const log=document.querySelector('#er_log');
          const arr=st.log||[];
          if(log && arr.length>seen){ arr.slice(seen).forEach(l=>log.insertAdjacentHTML('beforeend',`<div class="mut">${esc(l.msg||l)}</div>`)); seen=arr.length; log.scrollTop=log.scrollHeight; }
          if(st.phase==='done'){
            if(st.inplace){
              openSheet(`<h3>已合并进模型包</h3><div class="sub">耗时 ${st.elapsed||'—'} 秒 · 只追加了 ple 段，原包其余部分未动</div>
                <div class="mut" style="margin-top:8px;word-break:break-all">${esc(st.out||'')}</div>
                <div class="sheet-foot"><button class="btn pri" id="er_restart">重启实例</button>
                  <button class="btn" onclick="closeSheet()">稍后</button></div>`, 560);
              document.querySelector('#er_restart').onclick=async()=>{
                const p=await j('/api/instances/'+encodeURIComponent(id)+'/start',{method:'POST'});
                toast(p.ok?'已开始启动，稍后看健康状态':'启动失败', p.ok?'ok':'err'); closeSheet(); renderModels();
              };
              return;
            }
            openSheet(`<h3>重建完成</h3><div class="sub">耗时 ${st.elapsed||'—'} 秒</div>
              <div class="mut" style="margin-top:8px;word-break:break-all">${esc(st.out||'')}</div>
              <div class="sheet-foot"><button class="btn pri" id="er_use">让实例指向新包</button>
                <button class="btn" onclick="closeSheet()">稍后</button></div>`, 560);
            document.querySelector('#er_use').onclick=async()=>{
              const p=await j('/api/instances/'+encodeURIComponent(id),{method:'PATCH',headers:{'Content-Type':'application/json'},body:JSON.stringify({model_file:st.out})});
              toast(p.ok?'已切换，重启后生效':'切换失败', p.ok?'ok':'err'); closeSheet(); renderModels();
            };
            return;
          }
          if(st.phase==='failed'){ toast(st.say||'转换失败','err'); return; }
          setTimeout(poll, 2000);
        };
        setTimeout(poll, 1500);
      };
    };
    q('#dt_go').disabled=false;
  };
  ['#dt_ctx','#dt_pri','#dt_vis','#dt_conv'].forEach(sel=>{ const el=q(sel); el.addEventListener('change', load); if(el.tagName==='INPUT'&&el.type!=='checkbox') el.addEventListener('blur', load); });
  load();
  q('#dt_go').onclick=()=>{
    if(!plan) return;
    const memOn=!!(q('#dt_mem')&&q('#dt_mem').checked&&!q('#dt_mem').disabled);
    const gpu=q('#dt_gpu')? q('#dt_gpu').value : '';
    const ctxPref=parseSize(q('#dt_ctx').value,0)||0;
    const aiOn=!!(q('#dt_ai')&&q('#dt_ai').checked);
    if(aiOn){
      const v=String((q('#dt_ai_model')&&q('#dt_ai_model').value)||'').split(':');
      runAiDeepTune(id,{kind:v[0]||'local',target:v[1]||id,effort:(q('#dt_ai_effort')||{}).value||'high',
        web:!!(q('#dt_ai_web')&&q('#dt_ai_web').checked),mem:memOn,gpu,ctx:ctxPref});
    } else {
      runDeepTune(id, [], gpu, memOn, ctxPref);
    }
  };
}
async function runDeepTune(id, deps, gpu, mem, ctxPref){
  const started=Date.now();
  openSheet(`<h3>深度调优 · ${esc(id)}</h3>
    <div class="sub">逐个候选自动重启实测；期间页面不用守在这里。</div>
    <div class="dt-prog" style="margin-top:12px">
      <div class="dt-line"><b id="dt_cur">准备中…</b>
        <span class="tag" id="dt_phase" style="margin-left:8px">进行中</span>
        <span class="mut" id="dt_eta">已用 0s</span></div>
      <div class="sc-bar" style="height:6px"><b id="dt_bar" style="width:0%"></b></div>
      <div class="mut" id="dt_cnt" style="margin-top:6px;font-size:11px">0 / —</div>
      <div class="mut" id="dt_hint" style="margin-top:6px;font-size:11px"></div>
    </div>
    <div id="dt_log" class="adv-log" style="max-height:240px;overflow:auto;margin-top:10px;font-size:11.5px"><div class="mut">开始…</div></div>
    <div class="sheet-foot"><button class="btn" id="dt_close">后台运行，关闭</button></div>`, 640);
  const q=s=>document.querySelector(s);
  const bar=q('#dt_bar'), cur=q('#dt_cur'), eta=q('#dt_eta'), cnt=q('#dt_cnt'), log=q('#dt_log');
  q('#dt_close').onclick=()=>closeSheet();
  const r=await j('/api/instances/'+encodeURIComponent(id)+'/deep_tune',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({gpu:gpu||'',mem:!!mem,ctx:ctxPref||0})});
  if(!r.ok){ if(cur) cur.textContent=r.say||'启动失败'; return; }
  RUNNING.tune={id,started,ai:false}; updateTaskDot();
  let seen=0, done=false, lastTps=0;
  const tick=async()=>{
    if(done) return;
    const st=await j('/api/instances/'+encodeURIComponent(id)+'/tune_status').catch(()=>null);
    if(!st) return;
    const secs=Math.round((Date.now()-started)/1000);
    if(eta) eta.textContent='已用 '+secs+' s';
    if(st.total){
      const pct=Math.round((st.done||0)*100/st.total);
      if(bar) bar.style.width=pct+'%';
      if(cnt) cnt.textContent=`${st.done||0} / ${st.total} · 当前最快 ${(st.best_tps||st.baseline_tps||0).toFixed(1)} tok/s`;
    }
    if(cur && st.current) cur.textContent=st.current;
    const finishing = st.phase==='running' && st.total && (st.done||0)>=st.total;
    const ph=q('#dt_phase'), hint=q('#dt_hint');
    if(ph){ ph.textContent=finishing?'收尾复测':'进行中'; ph.className='tag '+(finishing?'warn':'ok'); }
    if(hint) hint.textContent=finishing?'候选已测完，正在应用最优配置并重启复测，通常 1–3 分钟…':'';
    const logs=st.log||[];
    if(log && logs.length>seen){
      if(seen===0 && logs.length) log.innerHTML='';
      logs.slice(seen).forEach(l=>log.insertAdjacentHTML('beforeend',`<div class="mut">${esc(l.msg||l)}</div>`));
      seen=logs.length; log.scrollTop=log.scrollHeight;
    }
    if(st.phase==='done'){
      done=true; RUNNING.tune=null; updateTaskDot();
      if(st.error){
        openSheet(`<h3>调优中止</h3><p class="sub" style="margin:8px 0">${esc(st.error)}</p>
          <div class="sheet-foot"><button class="btn" onclick="closeSheet();renderModels();">关闭</button></div>`);
        toast('调优中止：'+st.error,'err'); return;
      }
      const b=st.baseline_tps||0, f=st.best_tps||0;
      const cb=st.candidate_best_tps||f;
      const hasBase=b>0;
      const gain=hasBase? ((f-b)/b*100):0;
      const candGain=hasBase? ((cb-b)/b*100):0;
      if(bar) bar.style.width='100%';
      const better = hasBase && candGain>1 && cb>b;
      const finalOk = st.final_ok!==false;
      openSheet(`<h3>${better?'调优完成 · 已提速':(hasBase?'调优完成 · 未找到更快的配置':'调优完成')}</h3>
        <div class="sub">${esc(id)} · 耗时 ${st.elapsed||secs} 秒 · 候选 ${st.total||0} 个 · 最优配置已应用${finalOk?'':'（最终复测未就绪，沿用候选最好值）'}</div>
        <div class="plan" style="margin-top:10px"><div class="plan-k">速度</div>
          <div class="plan-v">${hasBase? `${b.toFixed(1)} → `:''}<b>${f.toFixed(1)}</b> tok/s ${hasBase?`<span class="tag ${better?'ok':'warn'}">${gain>=0?'+':''}${gain.toFixed(1)}%</span>`:'<span class="tag warn">基线未测到</span>'}</div></div>
        <div class="mut" style="margin-top:6px">${hasBase? `候选最好 ${cb.toFixed(1)} tok/s（${candGain>=0?'+':''}${candGain.toFixed(1)}%）；最终复测 ${f.toFixed(1)} tok/s。` : `基线测速失败，无法算涨幅；候选最好 ${cb.toFixed(1)} tok/s，最终复测 ${f.toFixed(1)} tok/s。`}</div>
        ${(!better && hasBase)? '<div class="mut" style="margin-top:4px">没有找到更快的配置，已恢复原来的参数。</div>':''}
        ${tuneReportHTML(st)}
        ${(st.best_cfg)? `<div class="mut" style="margin-top:8px">已应用：kv ${esc(st.best_cfg.kv||'—')} · ncmoe ${st.best_cfg.ncmoe??'—'} · ubatch ${st.best_cfg.ubatch??'—'} · threads ${st.best_cfg.threads??'—'}</div>`:''}
        <div class="sheet-foot"><button class="btn pri" id="dt_again">重新调优</button>
          <button class="btn" onclick="closeSheet(); renderModels();">完成</button></div>`, 560);
      const ag=document.querySelector('#dt_again'); if(ag) ag.onclick=()=>{ closeSheet(); deepTune(id); };
      toast(hasBase? (better?`调优完成：提升到 ${f.toFixed(1)} tok/s`:`调优完成：变化 ${gain.toFixed(1)}%，维持原配置`)
        : `调优完成：最终 ${f.toFixed(1)} tok/s（基线未测到）`, better?'ok':'warn');
      return;
    }
    setTimeout(tick, 1500);
  };
  setTimeout(tick, 1200);
}
async function autotune(id){
  openSheet(`<h3>一键优化 · ${esc(id)}</h3>
    <div class="sub">先测一轮当前速度，再给出要改的参数；只改这一个实例。</div>
    <div class="at-prog"><span class="spinner"></span>正在实测当前配置（约 2–30 秒）…</div>
    <div id="at_body"></div>`);
  let d={};
  try{
    d=await j('/api/instances/'+encodeURIComponent(id)+'/autotune',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});
  }catch(e){ d={ok:false,say:e.message}; }
  const prog=document.querySelector('.at-prog');
  if(!d.ok){
    if(prog) prog.innerHTML=`<span class="tag dan">失败</span> ${esc(d.say||'优化失败')}`;
    return;
  }
  const m=d.measured||{}, plan=d.plan||[];
  if(prog) prog.outerHTML=`<div class="plan" style="margin-top:0"><div class="plan-k">当前实测</div>
    <div class="plan-v">首字 ${(m.ttft_s||0).toFixed(2)} s <span style="color:var(--tx-4)">·</span> 约 ${(m.chars_per_s||0).toFixed(0)} 字/s</div></div>`;
  const body=document.querySelector('#at_body'); if(!body) return;
  body.innerHTML = plan.length? `
    <div class="panel-sec">建议改这几项（按收益排序）</div>
    ${plan.map(p=>`<div class="plan"><div class="plan-k">${esc(p.key)}</div>
      <div class="plan-v"><span>${esc(p.from||'—')}</span>${icon('i-arrow-right')}<b>${esc(p.to)}</b></div>
      <div class="plan-why">${esc(p.why||'')}</div></div>`).join('')}
    <div class="sheet-foot"><button class="btn pri" id="at_apply">应用</button>
      <button class="btn" id="at_apply_restart">应用并重启实测</button>
      <button class="btn" onclick="closeSheet()">取消</button></div>
    <div class="mut" id="at_msg" style="margin-top:8px"></div>`
    : `<div class="empty-inline" style="margin-top:12px">当前参数已经在推荐区间，没有要改的。</div>
       <div class="sheet-foot"><button class="btn" onclick="closeSheet()">好</button></div>`;
  const run=async(restart)=>{
    const msg=document.querySelector('#at_msg');
    if(msg) msg.textContent = restart? '写入并重启中，最长等 3 分钟…' : '写入中…';
    try{
      const r=await j('/api/instances/'+encodeURIComponent(id)+'/autotune',{method:'POST',headers:{'Content-Type':'application/json'},
        body:JSON.stringify({apply:true,restart})});
      if(!r.ok){ if(msg) msg.textContent=r.say||'失败'; return; }
      let extra='';
      if(restart){ const a=r.after||{}; extra=a.ok?` · 优化后首字 ${(a.ttft_s||0).toFixed(2)} s、约 ${(a.chars_per_s||0).toFixed(0)} 字/s`:''; }
      if(msg) msg.textContent=(r.say||'已应用')+extra;
      toast((r.say||'已应用')+extra,'ok'); await loadAll();
    }catch(e){ if(msg) msg.textContent='失败：'+e.message; }
  };
  const a1=document.querySelector('#at_apply'), a2=document.querySelector('#at_apply_restart');
  if(a1) a1.onclick=()=>run(false);
  if(a2) a2.onclick=()=>run(true);
}

/* ---------- 交互绑定 ---------- */
async function pickInstance(){
  try{ CLOUD=((await j('/api/cloud')).providers||[]).filter(c=>c.enabled!==false); }catch(e){}
  const cloudRows = CLOUD.map(c=>`<div class="mrow" data-pick="cloud:${esc(c.id)}">
      <span class="dot on"></span>
      <div style="min-width:0"><div class="nm">${esc(c.name||c.id)} <span class="tag">云端</span></div>
        <div class="mi">${esc(c.base_url)} · ${esc(c.model)}</div></div>
      <div class="sp"></div>
      <button class="btn sm ${CUR==='cloud:'+c.id?'pri':''}" data-pick-btn="cloud:${esc(c.id)}">${CUR==='cloud:'+c.id?'已选':'选它'}</button></div>`).join('');
  try{ TEAMS=((await j('/api/teams')).teams||[]); }catch(e){}
  const teamRows = TEAMS.map(t=>`<div class="mrow" data-pick="team:${esc(t.id)}">
      <span class="dot on"></span>
      <div style="min-width:0"><div class="nm">${esc(t.name||t.id)} <span class="tag ac">AI 团队</span></div>
        <div class="mi">${(t.members||[]).length} 名成员 · ${esc((t.members||[]).map(m=>m.source).join(' · '))}</div></div>
      <div class="sp"></div>
      <button class="btn sm ${CUR==='team:'+t.id?'pri':''}" data-pick-btn="team:${esc(t.id)}">${CUR==='team:'+t.id?'已选':'选它'}</button></div>`).join('');
  const rows = INST.map(m=>`<div class="mrow" data-pick="${esc(m.id)}">
      <span class="dot ${m.alive?'on':'off'}"></span>
      <div style="min-width:0"><div class="nm">${esc(m.name||m.id)}</div>
        <div class="mi">${esc(m.url||'—')} · ${esc(m.engine||'—')} · ctx ${ctxText(m.ctx)}</div></div>
      <div class="sp"></div>
      <span class="tag ${m.alive?'ok':''}">${m.alive?'在线':'离线'}</span>
      <button class="btn sm ${CUR===m.id?'pri':''}" data-pick-btn="${esc(m.id)}">${CUR===m.id?'已选':'选它'}</button></div>`).join('')
    || '<div class="empty-inline">还没有实例</div>';
  openSheet(`<h3>选择对话模型</h3><div class="sub">实例、云端 provider 或 AI 智能体团队，都会走同一个 /api/chat。</div>
    ${teamRows?`<div class="sub" style="margin:0 0 6px">AI 智能体团队</div>${teamRows}`:''}
    ${cloudRows?`<div class="sub" style="margin-top:10px">云端 provider（来自「云端 API」页）</div>${cloudRows}`:''}
    <div class="sub" style="margin-top:10px">本地实例</div>${rows}`, 620);
  document.querySelectorAll('[data-pick]').forEach(el=>el.onclick=()=>{
    CUR=el.dataset.pick; renderInst(); closeSheet();
    toast('已切换到 '+CUR,'ok');
    if(VIEW==='chat' && !busy) renderChat();
  });
}

function toggleRail(){
  const mini=document.body.classList.toggle('rail-mini');
  try{ localStorage.setItem('moe.rail', mini?'1':'0'); }catch(e){}
  const b=$('#railToggle');
  if(b){ b.title=mini?'展开侧栏':'收起侧栏'; b.setAttribute('aria-label',b.title); }
}

$('#send').onclick=send;
$('#input').addEventListener('keydown',e=>{ if(e.key==='Enter'&&!e.shiftKey){ e.preventDefault(); send(); }});
$('#input').addEventListener('input',e=>{ e.target.style.height='auto'; e.target.style.height=Math.min(e.target.scrollHeight,160)+'px'; });

document.querySelectorAll('#nav button').forEach(b=>b.onclick=()=>setView(b.dataset.v,b));
$('#instChip').onclick=()=>pickInstance();
let ADV_CFG={perm:'read',web:false,reason:false};
try{ const raw=localStorage.getItem('moe.adv'); if(raw) ADV_CFG=Object.assign(ADV_CFG,JSON.parse(raw)); else if(localStorage.getItem('moe.advperm')==='1') ADV_CFG.perm='full'; }catch(e){}
ADVPERM=ADV_CFG.perm!=='read';
try{ const es=document.querySelector('#effortSel'); if(es){ es.value=localStorage.getItem('moe.effort')||'auto'; es.onchange=()=>localStorage.setItem('moe.effort',es.value); } }catch(e){}
try{ if(localStorage.getItem('moe.advperm')==='1') ADVPERM=true; }catch(e){}
if(window.moeWin && window.moeWin.onModelScopeCookie){
  window.moeWin.onModelScopeCookie(async ck=>{
    if(!ck) return;
    try{
      await j('/api/market/ms_token',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({cookie:ck})});
      toast('已保存魔搭登录状态', 'ok');
      if(VIEW==='market') mkLoad();
    }catch(e){}
  });
}
if(window.moeWin && window.moeWin.onModelScopeToken){
  window.moeWin.onModelScopeToken(async tok=>{
    try{
      const r=await j('/api/market/ms_token',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({token:tok})});
      toast(r.ok?'魔搭登录成功，已保存令牌':'魔搭令牌保存失败', r.ok?'ok':'err');
      if(r.ok && VIEW==='market') mkLoad();
    }catch(e){ toast('魔搭令牌保存失败：'+e.message,'err'); }
  });
}
{ const ap=$('#advPerm');
  const paint=()=>{ if(!ap) return; ap.classList.toggle('pri',ADVPERM); ap.textContent=ADVPERM?(ADV_CFG.perm==='read'?'高级·开':`高级·${ADV_CFG.perm==='workspace'?'工作区':'完全'}`):'高级'; };
  paint();
  if(ap) ap.onclick=()=>{
    const c=ADV_CFG;
    openSheet(`<h3>高级对话</h3>
      <div class="sub">控制模型能看什么、改什么，以及是否展示推理过程和联网。</div>
      <label class="field" style="margin-top:12px"><span>对话权限</span>
        <select id="adv_perm">
          <option value="read" ${c.perm==='read'?'selected':''}>仅可查看（只读用户目录与 /data）</option>
          <option value="workspace" ${c.perm==='workspace'?'selected':''}>只在工作区修改（可写 workspace）</option>
          <option value="full" ${c.perm==='full'?'selected':''}>完全权限（允许范围内可写）</option>
        </select></label>
      <label class="ck" style="margin-top:12px"><input type="checkbox" id="adv_web" ${c.web?'checked':''}><span>网络搜索（Bing，结果会附链接）</span></label>
      <label class="ck" style="margin-top:8px"><input type="checkbox" id="adv_reason" ${c.reason?'checked':''}><span>显示模型推理过程（可折叠）</span></label>
      <div class="mut sm" style="margin-top:10px">Agent 创建的文件会以卡片交付：可打开、查看路径；图片/视频可直接预览。</div>
      <div class="sheet-foot"><button class="btn pri" id="adv_save">保存</button><button class="btn" onclick="closeSheet()">取消</button></div>`, 520);
    document.querySelector('#adv_save').onclick=()=>{
      ADV_CFG.perm=document.querySelector('#adv_perm').value;
      ADV_CFG.web=document.querySelector('#adv_web').checked;
      ADV_CFG.reason=document.querySelector('#adv_reason').checked;
      try{ localStorage.setItem('moe.adv',JSON.stringify(ADV_CFG)); }catch(e){}
      ADVPERM = ADV_CFG.perm!=='read';
      paint(); toast(`高级：${ADV_CFG.perm}${ADV_CFG.web?' · 联网':''}${ADV_CFG.reason?' · 推理':''}`,'ok');
      closeSheet();
    };
  };
}
document.querySelectorAll('.rail-sec[data-sec]').forEach(sec=>{
  sec.onclick=e=>{
    if(e.target.closest('button')) return;
    const k=sec.dataset.sec;
    const els = k==='ws' ? [document.querySelector('.ws-search'), document.querySelector('#wsList')]
              : k==='inst' ? [document.querySelector('#instList')]
              : [document.querySelector('#teamList')];
    const hide = !sec.classList.contains('collapsed');
    sec.classList.toggle('collapsed', hide);
    els.forEach(el=>{ if(el) el.style.display=hide?'none':''; });
  };
});
$('#panelClose').onclick=hidePanel;
$('#railToggle').onclick=toggleRail;
$('#wsNew').onclick=()=>newSession();
const dlTop=document.querySelector('#dlTop'); if(dlTop) dlTop.onclick=()=>openDownloads();
const taskTop=document.querySelector('#taskTop'); if(taskTop) taskTop.onclick=()=>showRunningTask();
$('#wsSearch').onclick=()=>{ const b=$('#wsSearchBox'); b.hidden=!b.hidden; if(!b.hidden){ $('#wsQ').focus(); } };
$('#wsSort').onclick=()=>{ SESS.sort = SESS.sort==='recent'?'title':'recent'; toast(SESS.sort==='recent'?'按最近更新排序':'按标题排序'); renderSessions(); };
const _wa=document.querySelector('#wsArch'); if(_wa) _wa.onclick=()=>{ SESS.showArchived=!SESS.showArchived; renderSessions(); };
$('#wsQ').addEventListener('input', e=>{ SESS.q=e.target.value; renderSessions(); });
const ssb=document.querySelector('#sessStatBtn');
if(ssb) ssb.onclick=e=>{ e.stopPropagation(); const p=document.querySelector('#sessPop'); if(p){ p.hidden=!p.hidden; updateSessStat(); } };
document.addEventListener('click',e=>{ const p=document.querySelector('#sessPop'); if(p && !p.hidden && !e.target.closest('#sessPop') && !e.target.closest('#sessStatBtn')) p.hidden=true; });
$('#modal').addEventListener('click',e=>{ if(e.target===$('#modal')) closeSheet(); });
document.addEventListener('keydown',e=>{
  if(e.key!=='Escape') return;
  if($('#modal').classList.contains('open')){ closeSheet(); return; }
  if($('#panel').classList.contains('open')) hidePanel();
});
try{ if(localStorage.getItem('moe.rail')==='1') document.body.classList.add('rail-mini'); }catch(e){}

/* 窗口控制：Electron 已注入 window.moeWin；浏览器里保留按钮但禁用 */
document.querySelectorAll('.win-btn').forEach(b=>{ b.disabled=!HAS_WIN; if(!HAS_WIN) b.title='浏览器预览 · 窗口控制不可用'; });
$('#winMin').onclick=()=>window.moeWin?.minimize();
$('#winMax').onclick=()=>window.moeWin?.maximize();
$('#winClose').onclick=()=>window.moeWin?.close();

window.addEventListener('error', e=>{ fetch('/api/debug?msg='+encodeURIComponent('JSERROR '+e.message+' @'+e.filename+':'+e.lineno+' | '+String(e.error&&e.error.stack||'').slice(0,300))).catch(()=>{}); });
window.addEventListener('unhandledrejection', e=>{ fetch('/api/debug?msg='+encodeURIComponent('REJECT '+String(e.reason))).catch(()=>{}); });

document.querySelector('#aboutBtn').onclick=()=>openAbout();
j('/api/version').then(v=>{ if(v&&v.version){ const b=document.querySelector('#aboutBtn'); if(b) b.textContent='MoeStrata · v'+v.version + (v.update_available?' · 可更新':''); } }).catch(()=>{});
loadAll().then(()=>{
  const qs=new URLSearchParams(location.search);
  if(qs.get('selftest')){ _selftest(); return; }
  const tune=qs.get('tune');
  if(tune){
    setView('models', document.querySelector('#nav button[data-v="models"]'));
    setTimeout(()=>autotune(tune), 500); return;
  }
  if(qs.get('mini')==='1'){ document.body.classList.add('rail-mini'); }
  const ask=qs.get('ask');
  if(ask){
    setView('chat', document.querySelector('#nav button[data-v="chat"]'));
    setTimeout(()=>{ const inp=document.querySelector('#input'); inp.value=ask;
      inp.dispatchEvent(new Event('input')); send(); }, 800);
    return;
  }
  if(qs.get('pick')){
    setView('chat', document.querySelector('#nav button[data-v="chat"]'));
    setTimeout(()=>{ const b=document.querySelector('#instChip'); if(b) b.click(); }, 600); return;
  }
  const inst=qs.get('inst');
  if(inst){
    setView('chat', document.querySelector('#nav button[data-v="chat"]'));
    setTimeout(()=>{ const b=document.querySelector(`#instList .inst[data-id="${inst}"]`); if(b) b.click(); }, 500);
    if(qs.get('twice')) setTimeout(()=>{ const b=document.querySelector(`#instList .inst[data-id="${inst}"]`); if(b) b.click(); }, 1800);
    return;
  }
  const del=qs.get('del');
  if(del){
    setView('models', document.querySelector('#nav button[data-v="models"]'));
    setTimeout(()=>{ const b=document.querySelector(`[data-rm="${del}"]`); if(b) b.click(); }, 700);
    return;
  }
  if(qs.get('ram')==='1'){
    setView('system', document.querySelector('#nav button[data-v="system"]'));
    setTimeout(()=>ramAuth(), 700); return;
  }
  if(qs.get('view')==='adv' && qs.get('id')){
    const id=qs.get('id');
    setView('models', document.querySelector('#nav button[data-v="models"]'));
    setTimeout(async()=>{ await openInstance(id); advPanel(id);
      const q='我这个 27B 用 32k 上下文、fp16 KV、16G 卡，先给三条最该改的参数，直接给值。';
      $('#adv_in').value=q; $('#adv_send').click();
    }, 500);
    return;
  }
  if(qs.get('store')==='1'){ setView('downloads'); return; }
  if(qs.get('deeptune')){ setView('models', document.querySelector('#nav button[data-v="models"]')); setTimeout(()=>deepTune(qs.get('deeptune')), 800); return; }
  if(qs.get('instsheet')){ setView('models', document.querySelector('#nav button[data-v="models"]')); setTimeout(async()=>{ await openInstance(qs.get('instsheet')); const ex=document.querySelector('#ins_expand'); if(ex){ ex.click(); } }, 900); return; }
  if(qs.get('effort')){ window.__EFFORT=1; window.__PRE_MODEL='deepseek-reasoner'; setView('cloud'); return; }
  if(qs.get('combo')){ window.__COMBO=1; window.__PRE_MODEL=qs.get('m')||'deepseek-chat'; setView('cloud'); return; }
  if(qs.get('dtres')){
    const id=qs.get('dtres');
    setTimeout(async()=>{
      const st=await j('/api/instances/'+encodeURIComponent(id)+'/tune_status').catch(()=>null);
      if(!st||!st.baseline_tps){ toast('还没有调优结果','warn'); return; }
      const b=st.baseline_tps||0, f=st.best_tps||0, gain=b? ((f-b)/b*100):0;
      openSheet(`<h3>调优完成 · ${esc(id)}</h3>
        <div class="sub">耗时 ${st.elapsed||'—'} 秒 · 候选 ${st.total||0} 个</div>
        <div class="plan" style="margin-top:10px"><div class="plan-k">速度</div>
          <div class="plan-v">${b.toFixed(1)} → <b>${f.toFixed(1)}</b> tok/s <span class="tag ${gain>1?'ok':'no'}">${gain>=0?'+':''}${gain.toFixed(1)}%</span></div></div>
        ${st.best_cfg?`<div class="mut" style="margin-top:8px">最优配置：kv ${esc(st.best_cfg.kv||'—')} · ncmoe ${st.best_cfg.ncmoe??'—'} · ubatch ${st.best_cfg.ubatch??'—'} · threads ${st.best_cfg.threads??'—'}</div>`:''}
        <div class="sheet-foot"><button class="btn" onclick="closeSheet()">好</button></div>`, 560);
    }, 800);
    return;
  }
  if(qs.get('dt')){ const id=qs.get('dt'); setView('models'); setTimeout(()=>{ deepTune(id); if(!qs.get('plan')) setTimeout(()=>{ const b=document.querySelector('#dt_go'); if(b&&!b.disabled) b.click(); }, 1800); }, 900); return; }
  if(qs.get('cloudvendor')){ window.__VENDOR=qs.get('cloudvendor'); setView('cloud'); return; }
  if(qs.get('cloudmodel')){ window.__PRE_MODEL=qs.get('cloudmodel'); setView('cloud'); return; }
  if(qs.get('cloudedit')){ window.__EDIT_CLOUD=qs.get('cloudedit'); setView('cloud'); return; }
  if(qs.get('dlpage')==='1'){ try{localStorage.setItem('moe.rail','0');}catch(e){} document.body.classList.remove('rail-mini'); setView('downloads'); return; }
  if(qs.get('dldel')){ setTimeout(()=>{ openDownloads(); setTimeout(()=>dlDelete(qs.get('dldel'), qs.get('dlname')||qs.get('dldel')), 600); }, 700); return; }
  if(qs.get('dl')==='1'){ setTimeout(()=>openDownloads(), 900); return; }
  const mkKind=qs.get('mkkind');
  if(mkKind){ MK.kind=mkKind; setView('market', document.querySelector('#nav button[data-v="market"]')); return; }
  const mkt=qs.get('mkt');
  if(mkt){ setView('market', document.querySelector('#nav button[data-v="market"]')); setTimeout(()=>mkDetail(mkt), 1200); return; }
  const v=qs.get('view');
  if(v && VIEW_META[v]){ setView(v, document.querySelector(`#nav button[data-v="${v}"]`)); return; }
  if(location.hash.startsWith('#adv/')){
    const id=location.hash.split('/')[1];
    setView('models', document.querySelector('#nav button[data-v="models"]'));
    setTimeout(async()=>{ await openInstance(id); advPanel(id);
      const q='我这个 27B 用 32k 上下文、fp16 KV、16G 卡，先给三条最该改的参数，直接给值。';
      $('#adv_in').value=q; $('#adv_send').click();
    }, 600);
    return;
  }
  if(location.hash.startsWith('#engines/')){
    ENG_STATE.autoOpen = location.hash.split('/')[1];
    setView('engines', document.querySelector('#nav button[data-v="engines"]'));
    return;
  }
  if(location.hash.startsWith('#ask=')){
    const q=decodeURIComponent(location.hash.slice(5));
    setView('chat', document.querySelector('#nav button[data-v="chat"]'));
    setTimeout(()=>{ $('#input').value=q; send(); }, 500);
    return;
  }
  if(location.hash==='#ws-new'){
    setTimeout(async()=>{ await loadTeams(); await openCollab((TEAMS[0]||{}).id); workspaceSheet(); }, 800);
    return;
  }
  if(location.hash==='#team-new'){
    setTimeout(async()=>{ await loadTeams(); teamSheet(); }, 600);
    return;
  }
  if(location.hash.startsWith('#session=')){
    const sid=location.hash.slice(9);
    setTimeout(async()=>{ await openSession(sid); }, 800);
    return;
  }
  if(location.hash==='#dlmodal'){
    setTimeout(()=>openDownloads(), 800);
    return;
  }
  if(location.hash==='#team-edit'){
    setTimeout(async()=>{ await loadTeams(); teamSheet((TEAMS[0]||{}).id); }, 600);
    return;
  }
  if(location.hash.startsWith('#collab=')){
    const rest=location.hash.slice(8).split('/');
    const id=rest[0], sid=rest[1], flags=rest[2]||'';
    setTimeout(async()=>{ await loadTeams(); await openCollab(id);
      if(sid && COLLAB.sessions){ const x=COLLAB.sessions.find(y=>y.id===sid); if(x){ COLLAB.sid=x.id; COLLAB.log=x.log||[]; COLLAB.graph=x.graph||[]; COLLAB.files=x.files||[]; renderSessionFiles(); collabPaint(); } }
      if(flags.indexOf('grid')>=0){ COLLAB.tab='grid'; collabPaint(); }
      if(flags.indexOf('drawer')>=0) cbDrawer(true);
    }, 600);
    return;
  }
  const h=(location.hash||'#chat').slice(1);
  setView(VIEW_META[h]?h:'chat', document.querySelector(`#nav button[data-v="${VIEW_META[h]?h:'chat'}"]`));
});
setInterval(loadAll, 20000);

// 触发 GitHub linguist 重算（2026-12-13）
