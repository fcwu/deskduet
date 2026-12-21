// Top bar for a desktop that a person and an AI agent share.
//
// Shown above the noVNC frame when the page URL has ?bar=... or TOP_BAR is
// set, or MODE=agent gives its default (control,recording,activity); the
// URL wins. Otherwise the dock in the frame stays. Items:
//   control     who is in control, and Take over / Hand back; MODE=agent only
//   recording   the recording dot, lit while a recording window is open
//   activity    the agent's last action, and the Activity panel
//   keys        extra keys: Ctrl, Alt, Win, Tab, Esc, Ctrl+Alt+Del
//   clipboard   clipboard sync with the desktop
//   resize      fit the desktop to the window, when that applies
//   fullscreen  this page full screen
//   settings    screen and connection settings
//   logout      log out, with a web password
// ?bar=all shows every item that applies; ?bar=none shows neither bar nor dock, for a
// host page that builds its own controls on the API. Every item has a
// tooltip. Inside an <iframe> the bar is compact.
//
// The person takes over by clicking, scrolling or typing on the desktop
// (vncd-dock.js in the frame does that) or with "Take over"; only "Hand
// back" gives control back to the agent.
//
// The host page that embeds this page can send deskduet:get, and in
// MODE=agent deskduet:takeover and deskduet:handback, with postMessage and receives
// deskduet:state; see the README. Messages are taken from the parent
// window only, and answers go to the origin of the parent's last message.
//
// app.js owns the /api/state long poll and hands each state to this file
// as a "vncd:state" event; it asks window.vncdBar.chosen() whether to hide
// the dock in the noVNC frame. Activity, Extra keys, Clipboard and
// Settings open the dock's own popovers in the frame through its
// window.vncdTogglePop; resize calls its window.vncdFit.
(function () {
  'use strict';

  const ITEMS = ['control', 'recording', 'activity', 'keys', 'clipboard', 'resize', 'fullscreen', 'settings',
    'logout'];
  // Items that open one of the dock's popovers in the frame.
  const POPS = ['activity', 'keys', 'clipboard', 'settings'];
  // The agent counts as working this long after its last action.
  const WORKING_MS = 10000;
  const embedded = window.top !== window;
  const urlBar = new URLSearchParams(location.search).get('bar');

  // What the bar shows: null for no bar (the dock shows), a list of item
  // names for a bar, 'none' for neither.
  function parse(spec) {
    if (spec === null || spec === undefined) return null;
    const names = String(spec).split(',').map((s) => s.trim().toLowerCase()).filter(Boolean);
    if (names.length === 1 && names[0] === 'none') return 'none';
    if (names.includes('all')) return ITEMS.slice();
    return ITEMS.filter((n) => names.includes(n));
  }

  function choice(topBar) {
    return parse(urlBar !== null ? urlBar : topBar);
  }

  let state = null;
  let items = null;     // the chosen optional items once decided
  let bar = null;
  let switching = false;
  let host = null;      // origin of the parent's last message
  let lastSent = '';

  function apiUrl(name) {
    // fetch() rejects URLs with user:password@.
    const url = new URL('api/' + name, location.href);
    url.username = '';
    url.password = '';
    return url.toString();
  }

  // Take over (person) or hand back (agent).
  async function setControl(by) {
    if (by !== 'person' && by !== 'agent') return;
    if (!state || state.config.mode !== 'agent') return;
    switching = true;
    if (state) state.control = by;
    render();
    try {
      const res = await fetch(apiUrl('control'), {
        method: 'PUT',
        credentials: 'same-origin',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ by: by }),
      });
      if (res.status === 401) location.reload();
      if (res.ok && state) state.control = (await res.json()).data.by;
    } catch (e) {
      // the next state shows what the server has
    } finally {
      switching = false;
      render();
      tellHost();
    }
  }

  // ---------------------------------------------------------------------------
  // The bar

  const css = `
body.vncd_bar_on #vncFrame { top: var(--vncd-bar-h); height: calc(100% - var(--vncd-bar-h)); }
#vncd_bar { position: absolute; left: 0; right: 0; top: 0; height: var(--vncd-bar-h); z-index: 20;
  display: flex; align-items: center; gap: 12px; padding: 0 10px; box-sizing: border-box;
  background: #1c1d22; border-bottom: 1px solid rgba(255, 255, 255, 0.1); color: #e8e8ea;
  font: 13px/1 Ubuntu, "Noto Sans", system-ui, sans-serif; user-select: none; }
#vncd_bar.vncd_compact { gap: 8px; padding: 0 6px; font-size: 11.5px; }
#vncd_bar button { appearance: none; margin: 0; font: inherit; color: inherit; cursor: pointer; }
#vncd_bar [hidden] { display: none !important; }
#vncd_bar .vncd_bar_control { display: flex; align-items: center; gap: 8px; white-space: nowrap; }
#vncd_bar .vncd_bar_who { display: flex; align-items: center; gap: 7px; font-weight: 600; }
#vncd_bar .vncd_bar_who i { width: 9px; height: 9px; border-radius: 50%; background: var(--c); flex: none;
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--c) 30%, transparent); }
#vncd_bar .vncd_bar_pill { border: 0; padding: 5px 11px; border-radius: 7px; font-weight: 600; white-space: nowrap;
  background: rgba(255, 255, 255, 0.12); }
#vncd_bar.vncd_compact .vncd_bar_pill { padding: 3px 8px; }
#vncd_bar .vncd_bar_pill:hover { background: rgba(255, 255, 255, 0.2); }
#vncd_bar .vncd_bar_pill.vncd_accent { background: #e95420; color: #fff; }
#vncd_bar .vncd_bar_pill.vncd_accent:hover { background: #f26a3a; }
#vncd_bar .vncd_bar_pill:disabled { opacity: 0.6; cursor: default; }
#vncd_bar .vncd_bar_rec { display: flex; align-items: center; gap: 6px; color: #a9a9b3; white-space: nowrap; }
#vncd_bar .vncd_bar_rec i { width: 9px; height: 9px; border-radius: 50%; border: 1.5px solid #8a8a92;
  box-sizing: border-box; flex: none; }
#vncd_bar .vncd_bar_rec.vncd_on { color: #ff6b6b; }
#vncd_bar .vncd_bar_rec.vncd_on i { background: #ff3b30; border-color: #ff3b30;
  animation: vncd_bar_rec 1.6s ease-in-out infinite; }
@keyframes vncd_bar_rec { 50% { opacity: 0.35; } }
#vncd_bar .vncd_bar_activity { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; }
#vncd_bar .vncd_bar_action { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  color: #cfcfd6; }
#vncd_bar .vncd_bar_action.vncd_on { color: #fff; }
#vncd_bar .vncd_bar_gap { flex: 1; }
#vncd_bar .vncd_bar_b { width: 30px; height: 30px; border: 0; border-radius: 7px; background: none; padding: 0;
  display: grid; place-items: center; flex: none; }
#vncd_bar.vncd_compact .vncd_bar_b { width: 24px; height: 24px; }
#vncd_bar .vncd_bar_b:hover, #vncd_bar .vncd_bar_b.vncd_on { background: rgba(255, 255, 255, 0.14); }
#vncd_bar .vncd_bar_b:disabled { opacity: 0.4; cursor: default; background: none; }
#vncd_bar svg { width: 17px; height: 17px; fill: none; stroke: currentColor; stroke-width: 1.8;
  stroke-linecap: round; stroke-linejoin: round; }
#vncd_bar.vncd_compact svg { width: 15px; height: 15px; }
`;

  const COLOR = { person: '#3b82f6', agent: '#e95420' };
  const ICON = {
    activity: '<path d="M3 12h4l3-8 4 16 3-8h4"/>',
    clipboard: '<rect x="8" y="2" width="8" height="4" rx="1"/>' +
      '<path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/>',
    fullscreen: '<path d="M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M3 16v3a2 2 0 0 0 2 2h3' +
      'M16 21h3a2 2 0 0 0 2-2v-3"/>',
    logout: '<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9"/>',
    keys: '<path d="M9 6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3z"/>',
    resize: '<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>',
    settings: '<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.9 4.9 7 7M17 17l2.1 2.1M2 12h3' +
      'M19 12h3M4.9 19.1 7 17M17 7l2.1-2.1"/>',
  };
  const TIP = {
    recordingOn: 'Recording: the desktop is being recorded around the latest input',
    recordingOff: 'Recording dot: lights up while the desktop is recorded around agent input',
    activity: 'Activity: the recorded actions, with a picture before and after each one',
    clipboard: 'Clipboard: text copied on the desktop shows here; text typed here goes to the desktop',
    keys: 'Extra keys: Ctrl, Alt, Win, Tab, Esc and Ctrl+Alt+Del for the desktop',
    resize: 'Resize: fit the desktop to the window',
    fullscreen: 'Full screen',
    settings: 'Settings: screen scaling, quality and view only',
    logout: 'Log out',
  };
  const svg = (name) => `<svg viewBox="0 0 24 24" aria-hidden="true">${ICON[name]}</svg>`;
  const iconButton = (name) =>
    `<button class="vncd_bar_b" data-item="${name}" title="${TIP[name]}" aria-label="${TIP[name]}">` +
    `${svg(name)}</button>`;

  function build(chosen, mode) {
    // control applies only where the person can take over.
    items = chosen.filter((n) => n !== 'control' || mode === 'agent');
    const style = document.createElement('style');
    style.textContent = css;
    document.head.appendChild(style);
    bar = document.createElement('div');
    bar.id = 'vncd_bar';
    bar.setAttribute('role', 'toolbar');
    bar.classList.toggle('vncd_compact', embedded);
    const has = (n) => items.includes(n);
    bar.innerHTML =
      (has('control') ? '<div class="vncd_bar_control">' +
        '<div class="vncd_bar_who" role="status"><i></i><span></span></div>' +
        '<button class="vncd_bar_pill" data-item="control"></button>' +
      '</div>' : '') +
      (has('recording') ? '<div class="vncd_bar_rec" role="status"><i></i><span></span></div>' : '') +
      (has('activity') ? '<div class="vncd_bar_activity"><span class="vncd_bar_action"></span>' +
        iconButton('activity') + '</div>' : '<div class="vncd_bar_gap"></div>') +
      ['keys', 'clipboard', 'resize', 'fullscreen', 'settings', 'logout']
        .filter(has).map(iconButton).join('');
    document.body.insertBefore(bar, document.body.firstChild);
    document.documentElement.style.setProperty('--vncd-bar-h', embedded ? '28px' : '40px');
    document.body.classList.add('vncd_bar_on');

    bar.addEventListener('click', (e) => {
      const b = e.target.closest('[data-item]');
      if (b && actions[b.dataset.item]) actions[b.dataset.item](b);
    });
    // Bar buttons leave keyboard focus with the desktop.
    bar.addEventListener('mousedown', (e) => {
      if (e.target.closest('button')) e.preventDefault();
    });
    setInterval(render, 1000);
    // The frame is shorter now: app.js fits the desktop to it.
    window.dispatchEvent(new Event('resize'));
  }

  function frameWindow() {
    try {
      return document.getElementById('vncFrame').contentWindow;
    } catch (e) {
      return null;
    }
  }

  // Open or close one of the dock's popovers in the frame.
  function togglePop(name, b) {
    const w = frameWindow();
    if (!w || typeof w.vncdTogglePop !== 'function') return;
    // The popover opens under this button: its place in the frame's pixels.
    const r = b.getBoundingClientRect();
    const f = document.getElementById('vncFrame').getBoundingClientRect();
    const open = w.vncdTogglePop(name, { left: r.left - f.left, right: r.right - f.left });
    bar.querySelectorAll('.vncd_bar_b').forEach((x) => x.classList.remove('vncd_on'));
    b.classList.toggle('vncd_on', open);
  }

  const actions = {
    control: () => setControl(state && state.control === 'person' ? 'agent' : 'person'),
    activity: (b) => togglePop('activity', b),
    keys: (b) => togglePop('keys', b),
    clipboard: (b) => togglePop('clipboard', b),
    settings: (b) => togglePop('settings', b),
    resize: () => {
      const w = frameWindow();
      if (w && typeof w.vncdFit === 'function') w.vncdFit();
    },
    fullscreen: () => {
      if (document.fullscreenElement) document.exitFullscreen();
      else if (document.documentElement.requestFullscreen) document.documentElement.requestFullscreen();
    },
    logout: async () => {
      try {
        await fetch(apiUrl('logout'), { method: 'POST', credentials: 'same-origin' });
      } catch (e) {
        // the reload shows whatever state the server is in
      }
      location.reload();
    },
  };

  function working() {
    const a = state && state.agentAction;
    return !!a && performance.now() - a.at < WORKING_MS;
  }

  function render() {
    if (!bar || !state) return;
    const by = state.control === 'person' ? 'person' : 'agent';
    renderControl(by);
    renderRecording();
    renderActivity(by);
    const logout = bar.querySelector('[data-item=logout]');
    if (logout) logout.hidden = !state.config.webPassword;
    // A click on the desktop closes the dock's popovers.
    const w = frameWindow();
    const open = w && typeof w.vncdOpenPop === 'function' ? w.vncdOpenPop() : null;
    POPS.forEach((name) => {
      const x = bar.querySelector(`[data-item=${name}]`);
      if (x) x.classList.toggle('vncd_on', name === open);
    });
    renderResize(w);
  }

  // noVNC offers "fit desktop to window" only where the desktop can be
  // resized, and says why not when it cannot.
  function renderResize(w) {
    const b = bar.querySelector('[data-item=resize]');
    if (!b) return;
    const info = w && typeof w.vncdFitInfo === 'function' ? w.vncdFitInfo() : null;
    b.hidden = !info || !info.shown;
    b.disabled = !!info && info.disabled;
    const tip = info && info.title ? `Resize: ${info.title}` : TIP.resize;
    if (b.title !== tip) {
      b.title = tip;
      b.setAttribute('aria-label', tip);
    }
  }

  function renderControl(by) {
    const who = bar.querySelector('.vncd_bar_who');
    if (!who) return;
    who.style.setProperty('--c', COLOR[by]);
    who.querySelector('span').textContent = by === 'person' ?
      (embedded ? 'You' : 'You are in control') : (embedded ? 'Agent' : 'Agent in control');
    const loose = state && state.config.takeOverStrict === false ?
      '. The Browser API keeps working while taken over' : '';
    who.title = by === 'person' ?
      'You took over: agent input is refused until you hand back' + loose :
      'The agent may act; click, scroll or type on the desktop to take over';
    const pill = bar.querySelector('[data-item=control]');
    const text = by === 'person' ? 'Hand back' : 'Take over';
    if (pill.textContent !== text) pill.textContent = text;
    pill.title = by === 'person' ? 'Hand back: let the agent act again' + loose :
      'Take over: stop the agent; clicking, scrolling or typing on the desktop does the same';
    pill.classList.toggle('vncd_accent', by === 'person');
    pill.disabled = switching;
  }

  function renderRecording() {
    const rec = bar.querySelector('.vncd_bar_rec');
    if (!rec) return;
    rec.classList.toggle('vncd_on', !!state.recording);
    rec.querySelector('span').textContent = state.recording ? 'REC' : (embedded ? '' : 'Not recording');
    rec.title = state.recording ? TIP.recordingOn : TIP.recordingOff;
  }

  function renderActivity(by) {
    const action = bar.querySelector('.vncd_bar_action');
    if (action) {
      const a = state.agentAction;
      const busy = working();
      const line = !a ? 'No agent action yet' :
        (by === 'person' ? 'Agent waits · ' : busy ? 'Agent working · ' : 'Agent idle · ') + a.text;
      if (action.textContent !== line) action.textContent = line;
      action.title = 'Last agent action: ' + line;
      action.classList.toggle('vncd_on', busy && by === 'agent');
    }
  }

  // ---------------------------------------------------------------------------
  // postMessage interface for the host page

  function snapshot() {
    const a = state && state.agentAction;
    return {
      type: 'deskduet:state',
      mode: state ? state.config.mode : null,
      by: state ? state.control : null,
      recording: state ? !!state.recording : null,
      agentAction: a ? { seq: a.seq, text: a.text, x: a.x, y: a.y, click: a.click } : null,
    };
  }

  function tellHost(force) {
    if (!host || !state) return;
    const msg = snapshot();
    const key = JSON.stringify(msg);
    if (!force && key === lastSent) return;
    lastSent = key;
    window.parent.postMessage(msg, host);
  }

  window.addEventListener('message', (event) => {
    if (!embedded || event.source !== window.parent) return;
    let data = event.data;
    if (typeof data === 'string') {
      try {
        data = JSON.parse(data);
      } catch (e) {
        return;
      }
    }
    if (!data || typeof data.type !== 'string' || !data.type.startsWith('deskduet:')) return;
    // An opaque origin cannot be addressed without "*", which would tell
    // any page: such a host gets no answers.
    host = event.origin && event.origin !== 'null' ? event.origin : null;
    if (data.type === 'deskduet:get') tellHost(true);
    else if (data.type === 'deskduet:takeover') setControl('person');
    else if (data.type === 'deskduet:handback') setControl('agent');
  });

  // ---------------------------------------------------------------------------
  // State from app.js

  window.addEventListener('vncd:state', (e) => {
    const d = e.detail;
    const a = d.agentAction;
    const prev = state && state.agentAction;
    state = Object.assign({}, d, {
      control: switching && state ? state.control : d.control,
      agentAction: a ? Object.assign({}, a, {
        // performance.now() of the action, kept while the seq holds.
        at: prev && prev.seq === a.seq ? prev.at : performance.now() - a.agoMs,
      }) : null,
    });
    if (items === null) {
      const chosen = choice(d.config.topBar);
      if (Array.isArray(chosen)) build(chosen, d.config.mode);
      else items = [];
    }
    render();
    tellHost();
  });

  window.vncdBar = {
    // A bar or "none" is chosen: the frame hides its dock.
    chosen: (topBar) => choice(topBar) !== null,
  };
})();
