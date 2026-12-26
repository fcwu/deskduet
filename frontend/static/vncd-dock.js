// Floating dock that replaces noVNC's side control bar.
//
// The dock sits at the top center of the page. It hides two seconds after
// the pointer leaves it and leaves a handle at the top; only the pointer on
// the handle, or a tap on it, brings it back, and the pin keeps it shown. Each control
// clicks noVNC's own button (or the ones vncd-hook.js adds) or changes
// noVNC's own settings input, so noVNC keeps its behavior and storage.
//
// It also shows what an agent does: its pointer and a ripple where it
// clicks, and "Agent working" with the last action, from vncd's /api/state
// long poll.
//
// Who controls the desktop, in MODE=agent only: while it is the agent, the
// person's first click, drag, scroll or key press on the desktop takes
// over at once
// (PUT /api/control {"by":"person"}) and agent input is refused. Only
// "Hand back" gives control back; "Take over" takes it without touching
// the desktop.
//
// When the outer page shows its top bar, or no controls at all, it loads
// this page with vncd_bar=1: the dock, its handle and its notice stay
// hidden; the popovers (the bar opens them through window.vncdTogglePop),
// the agent pointer and the take over keep working.
import UI from './novnc/app/ui.js';
import _ from './novnc/app/localization.js';

const $ = (id) => document.getElementById(id);
const HIDE_AFTER_MS = 2000;
const HOVER_PAD = 12;
const NOTICE_MS = 15000;
const PIN_KEY = 'vncd.dockPinned';
// The agent counts as working this long after its last action.
const WORKING_MS = 10000;
const STATE_RETRY_MS = 2000;
const BAR = new URLSearchParams(location.search).has('vncd_bar');

const css = `
#noVNC_control_bar_anchor { display: none !important; }
#vncd_dock_wrap { position: fixed; top: 0; left: 50%; transform: translateX(-50%); z-index: 100;
  display: flex; flex-direction: column; align-items: center; pointer-events: none;
  font: 13px/1.35 Ubuntu, "Noto Sans", system-ui, sans-serif; color: #e8e8ea; }
#vncd_dock { pointer-events: auto; margin-top: 10px; display: flex; align-items: center; gap: 2px; padding: 5px;
  border-radius: 14px; background: rgba(28, 29, 34, 0.8); border: 1px solid rgba(255, 255, 255, 0.12);
  backdrop-filter: blur(18px) saturate(1.4); -webkit-backdrop-filter: blur(18px) saturate(1.4);
  box-shadow: 0 8px 30px rgba(0, 0, 0, 0.45); transition: transform 0.22s ease, opacity 0.22s ease; }
#vncd_dock_wrap.vncd_dock_hidden #vncd_dock { transform: translateY(-70px); opacity: 0; pointer-events: none; }
#vncd_dock_handle { pointer-events: none; position: absolute; top: 0; width: 84px; height: 14px; display: flex;
  justify-content: center; cursor: pointer; opacity: 0; transition: opacity 0.2s; }
#vncd_dock_handle::before { content: ""; width: 72px; height: 8px; margin-top: 3px; border-radius: 5px;
  background: rgba(28, 29, 34, 0.9); border: 1px solid rgba(255, 255, 255, 0.4);
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.6); }
#vncd_dock_handle:hover::before { background: #e95420; border-color: #e95420; }
#vncd_dock_wrap.vncd_dock_hidden #vncd_dock_handle { opacity: 1; pointer-events: auto; }
#vncd_dock_wrap button { appearance: none; min-width: 0; margin: 0; font: inherit; color: inherit; }
#vncd_dock .vncd_dock_b { width: 36px; height: 36px; padding: 0; display: grid; place-items: center;
  border: 0; border-radius: 10px; background: none; cursor: pointer; position: relative; }
#vncd_dock_wrap :focus-visible, #vncd_dock_notice :focus-visible, #vncd_approvals :focus-visible {
  outline: 2px solid #fff; outline-offset: 1px; }
#vncd_dock .vncd_dock_b:hover { background: rgba(255, 255, 255, 0.11); }
#vncd_dock .vncd_dock_b.vncd_on { background: rgba(255, 255, 255, 0.17); }
#vncd_dock .vncd_dock_b.vncd_accent { background: #e95420; color: #fff; }
#vncd_dock .vncd_dock_b:disabled { opacity: 0.4; cursor: default; background: none; }
#vncd_dock .vncd_dock_b[hidden], #vncd_dock_wrap [hidden] { display: none; }
#vncd_dock .vncd_dock_sep { width: 1px; height: 20px; background: rgba(255, 255, 255, 0.14); margin: 0 4px; }
#vncd_dock .vncd_dock_status { display: flex; align-items: center; gap: 8px; padding: 0 10px 0 8px;
  font-size: 12.5px; color: #cfcfd6; white-space: nowrap; }
#vncd_dock .vncd_dock_dot { width: 8px; height: 8px; border-radius: 50%; background: #8a8a92; flex: none; }
#vncd_dock .vncd_dock_dot.vncd_on { background: #3ecf8e; box-shadow: 0 0 0 3px rgba(62, 207, 142, 0.2); }
#vncd_dock_wrap svg, #vncd_dock_notice svg { width: 18px; height: 18px; fill: none; stroke: currentColor;
  stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; flex: none; }
#vncd_dock .vncd_dock_tip { position: absolute; top: 44px; left: 50%; transform: translateX(-50%);
  font-size: 11.5px; white-space: nowrap; background: rgba(0, 0, 0, 0.85); color: #fff; padding: 3px 7px;
  border-radius: 6px; pointer-events: none; opacity: 0; transition: opacity 0.1s; }
#vncd_dock .vncd_dock_b:hover .vncd_dock_tip { opacity: 1; transition-delay: 0.4s; }
.vncd_dock_pop { pointer-events: auto; margin-top: 8px; min-width: 280px; max-width: 360px; padding: 6px 16px 12px;
  border-radius: 14px; background: rgba(28, 29, 34, 0.92); border: 1px solid rgba(255, 255, 255, 0.12);
  backdrop-filter: blur(20px); -webkit-backdrop-filter: blur(20px); box-shadow: 0 16px 40px rgba(0, 0, 0, 0.5); }
.vncd_dock_pop h3 { font-size: 11.5px; text-transform: uppercase; letter-spacing: 0.06em; color: #a9a9b3;
  margin: 10px 0 2px; font-weight: 500; }
.vncd_dock_pop .vncd_dock_row { display: flex; align-items: center; justify-content: space-between; gap: 14px;
  padding: 8px 0; }
.vncd_dock_pop .vncd_dock_row[hidden] { display: none; }
.vncd_dock_pop .vncd_dock_row + .vncd_dock_row { border-top: 1px solid rgba(255, 255, 255, 0.07); }
.vncd_dock_pop .vncd_dock_row button:not(.vncd_dock_sw):not(.vncd_dock_danger) { padding: 4px 10px;
  border: 1px solid rgba(255, 255, 255, 0.2); border-radius: 7px; background: rgba(255, 255, 255, 0.08); cursor: pointer; }
.vncd_dock_pop small { display: block; color: #a9a9b3; font-size: 11.5px; margin-top: 2px; }
.vncd_dock_sw { width: 34px; height: 20px; border-radius: 10px; background: #4a4b52; position: relative;
  flex: none; cursor: pointer; border: 0; padding: 0; transition: background 0.15s; }
.vncd_dock_sw::after { content: ""; position: absolute; top: 2px; left: 2px; width: 16px; height: 16px;
  border-radius: 50%; background: #fff; transition: left 0.15s; }
.vncd_dock_sw.vncd_on { background: #e95420; }
.vncd_dock_sw.vncd_on::after { left: 16px; }
.vncd_dock_sw:disabled { opacity: 0.4; cursor: default; }
.vncd_dock_pop input[type=range] { width: 130px; accent-color: #e95420; }
.vncd_dock_keys { display: flex; gap: 6px; flex-wrap: wrap; padding: 10px 0 2px; }
.vncd_dock_keys button { font: 12px ui-monospace, monospace !important; padding: 6px 10px; border-radius: 7px;
  border: 1px solid rgba(255, 255, 255, 0.16); background: rgba(255, 255, 255, 0.05); cursor: pointer; }
.vncd_dock_keys button:hover { background: rgba(255, 255, 255, 0.12); }
#vncd_dock_wrap .vncd_dock_keys button.vncd_on { background: #cc4413; border-color: #cc4413; color: #fff; }
.vncd_dock_pop textarea { width: 100%; height: 100px; margin-top: 8px; box-sizing: border-box; resize: vertical;
  background: rgba(0, 0, 0, 0.25); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 8px;
  color: inherit; font: 12.5px/1.4 ui-monospace, monospace; padding: 8px; }
.vncd_dock_pop .vncd_dock_danger { color: #ff7b6b; cursor: pointer; background: none; border: 0; padding: 0; }
#vncd_dock_notice { position: fixed; left: 50%; bottom: 24px; transform: translateX(-50%); z-index: 100;
  display: flex; gap: 12px; align-items: center; padding: 9px 14px; border-radius: 10px;
  background: rgba(28, 29, 34, 0.9); border: 1px solid rgba(255, 255, 255, 0.12);
  backdrop-filter: blur(12px); -webkit-backdrop-filter: blur(12px); box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
  font: 13px Ubuntu, "Noto Sans", system-ui, sans-serif; color: #e8e8ea; }
#vncd_dock_notice[hidden] { display: none; }
#vncd_dock .vncd_dock_dot.vncd_agent { background: #e95420; animation: vncd_agent_pulse 1.2s ease-in-out infinite; }
#vncd_dock_wrap.vncd_bar_mode #vncd_dock, #vncd_dock_wrap.vncd_bar_mode #vncd_dock_handle {
  display: none !important; }
/* Under the top bar each popover is placed under the bar's own button. */
#vncd_dock_wrap.vncd_bar_mode { left: 0; right: 0; transform: none; }
#vncd_dock_wrap.vncd_bar_mode .vncd_dock_pop { position: absolute; top: 0; margin-top: 6px; }
#vncd_dock .vncd_dock_dot.vncd_paused { background: #f5b942; box-shadow: 0 0 0 3px rgba(245, 185, 66, 0.2); }
@keyframes vncd_agent_pulse { 0%, 100% { box-shadow: 0 0 0 2px rgba(233, 84, 32, 0.35); }
  50% { box-shadow: 0 0 0 5px rgba(233, 84, 32, 0.1); } }
/* A fixed width keeps "Take over" in place while the text changes. */
#vncd_dock .vncd_dock_agent_text { width: 230px; overflow: hidden; text-overflow: ellipsis; }
#vncd_dock .vncd_dock_pill { flex: none; padding: 4px 10px; border-radius: 8px; border: 0; cursor: pointer;
  background: rgba(255, 255, 255, 0.12); font-size: 12px; font-weight: 500; }
#vncd_dock .vncd_dock_pill:hover { background: rgba(255, 255, 255, 0.2); }
#vncd_dock .vncd_dock_pill.vncd_accent { background: #cc4413; color: #fff; }
#vncd_agent_layer { position: fixed; inset: 0; pointer-events: none; z-index: 50; overflow: hidden; }
#vncd_agent_pointer { position: absolute; left: 0; top: 0; opacity: 0; transition: opacity 0.3s, transform 0.2s ease-out;
  filter: drop-shadow(0 1px 2px rgba(0, 0, 0, 0.6)); }
#vncd_agent_pointer.vncd_on { opacity: 1; }
#vncd_agent_pointer svg { display: block; width: 22px; height: 22px; }
#vncd_agent_pointer span { position: absolute; left: 18px; top: 18px; padding: 1px 6px; border-radius: 6px;
  background: #cc4413; color: #fff; font: 600 11px/16px Ubuntu, "Noto Sans", system-ui, sans-serif;
  white-space: nowrap; }
.vncd_agent_ripple { position: absolute; width: 48px; height: 48px; margin: -24px 0 0 -24px; border-radius: 50%;
  border: 3px solid #e95420; box-sizing: border-box; animation: vncd_agent_ripple 0.6s ease-out forwards; }
@keyframes vncd_agent_ripple { from { transform: scale(0.2); opacity: 1; } to { transform: scale(1.5); opacity: 0; } }
#vncd_dock_pop_activity { width: 400px; max-width: 400px; }
#vncd_dock_pop_activity h3 { display: flex; justify-content: space-between; }
.vncd_act_list { max-height: 60vh; overflow-y: auto; overflow-anchor: none; }
.vncd_act_modes { padding: 4px 0 8px; }
.vncd_act { display: flex; gap: 10px; padding: 8px 0; font-size: 12px; }
.vncd_act + .vncd_act { border-top: 1px solid rgba(255, 255, 255, 0.07); }
.vncd_act img { width: 128px; flex: none; align-self: flex-start; border-radius: 4px; cursor: zoom-in;
  background: #000; }
.vncd_act_meta { min-width: 0; overflow-wrap: anywhere; }
.vncd_act_meta small { margin: 0 0 3px; }
.vncd_act_who { font-weight: 600; margin-right: 4px; }
.vncd_act_who.vncd_agent { color: #ff9b73; }
.vncd_act_note { color: #a9a9b3; font-style: italic; }
.vncd_act_empty { color: #a9a9b3; font-size: 12px; padding: 8px 0; }
#vncd_act_view { position: fixed; inset: 0; z-index: 200; display: grid; place-items: center;
  background: rgba(0, 0, 0, 0.85); pointer-events: auto; cursor: zoom-out; }
#vncd_act_view[hidden] { display: none; }
#vncd_act_view img { max-width: 96vw; max-height: 92vh; border-radius: 4px; box-shadow: 0 8px 32px rgba(0, 0, 0, 0.6); }
#vncd_dock_notice button { appearance: none; background: none; border: 0; padding: 0; font: inherit;
  color: #ff8a5c; font-weight: 500; cursor: pointer; }
`;

const ICON = {
  sound: '<path d="M11 5 6 9H2v6h4l5 4z"/><path d="M15.5 8.5a5 5 0 0 1 0 7M19 5a10 10 0 0 1 0 14"/>',
  mute: '<path d="M11 5 6 9H2v6h4l5 4z"/><path d="m22 9-6 6M16 9l6 6"/>',
  keyboard: '<rect x="2" y="6" width="20" height="12" rx="2"/>' +
    '<path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10"/>',
  keys: '<path d="M9 6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3z"/>',
  clipboard: '<rect x="8" y="2" width="8" height="4" rx="1"/>' +
    '<path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/>',
  drag: '<path d="M5 9l-3 3 3 3M9 5l3-3 3 3M15 19l-3 3-3-3M19 9l3 3-3 3M2 12h20M12 2v20"/>',
  fit: '<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>',
  fullscreen: '<path d="M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M3 16v3a2 2 0 0 0 2 2h3' +
    'M16 21h3a2 2 0 0 0 2-2v-3"/>',
  settings: '<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.9 4.9 7 7M17 17l2.1 2.1M2 12h3' +
    'M19 12h3M4.9 19.1 7 17M17 7l2.1-2.1"/>',
  pin: '<path d="M12 17v5M9 3h6l-1 7 4 3H6l4-3z"/>',
  activity: '<path d="M3 12h4l3-8 4 16 3-8h4"/>',
};
const svg = (name) => `<svg viewBox="0 0 24 24" aria-hidden="true">${ICON[name]}</svg>`;
const esc = (s) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);

function button(action, icon, tip) {
  return `<button class="vncd_dock_b" data-action="${action}" aria-label="${esc(tip)}">` +
    `${svg(icon)}<span class="vncd_dock_tip">${esc(tip)}</span></button>`;
}

const approvalCss = `
#vncd_approvals { position: fixed; right: 16px; bottom: 16px; z-index: 120; display: flex; flex-direction: column;
  gap: 10px; width: 340px; max-width: calc(100vw - 32px); font: 13px Ubuntu, "Noto Sans", system-ui, sans-serif; }
#vncd_approvals .vncd_apr { padding: 12px 14px; border-radius: 12px; color: #e8e8ea;
  background: rgba(28, 29, 34, 0.96); border: 1px solid #e95420; box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5); }
#vncd_approvals h4 { margin: 0 0 6px; font-size: 13px; color: #ffb08f; font-weight: 600; }
#vncd_approvals pre { margin: 6px 0; padding: 6px 8px; max-height: 140px; overflow: auto; white-space: pre-wrap;
  word-break: break-all; background: rgba(255, 255, 255, 0.06); border-radius: 6px; font: 12px ui-monospace, monospace; }
#vncd_approvals .vncd_apr_meta { color: #a9a9b3; font-size: 12px; }
#vncd_approvals .vncd_apr_note { color: #a9a9b3; font-size: 12px; font-style: italic; }
#vncd_approvals .vncd_apr_btns { display: flex; gap: 8px; justify-content: flex-end; margin-top: 8px; }
#vncd_approvals button { appearance: none; font: inherit; padding: 5px 14px; border-radius: 7px; cursor: pointer;
  border: 1px solid rgba(255, 255, 255, 0.2); background: transparent; color: inherit; }
#vncd_approvals button.vncd_apr_yes { background: #cc4413; border-color: #cc4413; color: #fff; }
.vncd_apr_target { position: absolute; width: 36px; height: 36px; margin: -18px 0 0 -18px; border-radius: 50%;
  border: 3px dashed #e95420; box-sizing: border-box; pointer-events: none; animation: vncd_apr_spin 3s linear infinite; }
@keyframes vncd_apr_spin { to { transform: rotate(360deg); } }
`;
const style = document.createElement('style');
style.textContent = css + approvalCss;
document.head.appendChild(style);

const wrap = document.createElement('div');
wrap.id = 'vncd_dock_wrap';
wrap.innerHTML = `
  <div id="vncd_dock_handle" aria-hidden="true"></div>
  <div id="vncd_dock" role="toolbar">
    <div class="vncd_dock_status"><span class="vncd_dock_dot"></span><span class="vncd_dock_text"></span></div>
    <div class="vncd_dock_status vncd_dock_agent" hidden>
      <span class="vncd_dock_dot"></span><span class="vncd_dock_agent_text"></span>
      <button class="vncd_dock_pill" data-action="control">${esc(_('Take over'))}</button>
    </div>
    <div class="vncd_dock_sep"></div>
    ${button('sound', 'mute', _('Turn sound on'))}
    ${button('keyboard', 'keyboard', _('Show keyboard'))}
    ${button('drag', 'drag', _('Move/Drag viewport'))}
    ${button('pop:keys', 'keys', _('Extra keys'))}
    ${button('pop:clipboard', 'clipboard', _('Clipboard'))}
    ${button('pop:activity', 'activity', _('Activity'))}
    <div class="vncd_dock_sep"></div>
    ${button('fit', 'fit', _('Fit desktop to window'))}
    ${button('fullscreen', 'fullscreen', _('Full screen'))}
    ${button('pop:settings', 'settings', _('Settings'))}
    ${button('pin', 'pin', _('Keep toolbar shown'))}
  </div>
  <div class="vncd_dock_pop" id="vncd_dock_pop_keys" hidden>
    <h3>${esc(_('Extra keys'))}</h3>
    <div class="vncd_dock_keys">
      <button data-key="noVNC_toggle_ctrl_button">Ctrl</button>
      <button data-key="noVNC_toggle_alt_button">Alt</button>
      <button data-key="noVNC_toggle_windows_button">Win</button>
      <button data-key="noVNC_send_tab_button">Tab</button>
      <button data-key="noVNC_send_esc_button">Esc</button>
      <button data-key="noVNC_send_ctrl_alt_del_button">Ctrl+Alt+Del</button>
    </div>
  </div>
  <div class="vncd_dock_pop" id="vncd_dock_pop_clipboard" hidden>
    <h3>${esc(_('Clipboard'))}</h3>
    <small>${esc(_('Text copied on the desktop shows here; text typed here goes to the desktop.'))}</small>
    <textarea spellcheck="false"></textarea>
  </div>
  <div class="vncd_dock_pop" id="vncd_dock_pop_activity" hidden>
    <h3><span>${esc(_('Activity'))}</span><span class="vncd_act_state"></span></h3>
    <div class="vncd_dock_keys vncd_act_modes" role="radiogroup" aria-label="${esc(_('Record'))}">
      <button data-mode="off" role="radio" title="${esc(_('Record nothing'))}">${esc(_('Off'))}</button>
      <button data-mode="agent" role="radio" title="${esc(_('Record around agent input'))}">${esc(_('Agent'))}</button>
      <button data-mode="all" role="radio"
        title="${esc(_('Record around agent input and the person\'s clicks and keys'))}">${esc(_('All'))}</button>
    </div>
    <div class="vncd_act_list"><div class="vncd_act_empty">${esc(_('Nothing recorded yet.'))}</div></div>
  </div>
  <div class="vncd_dock_pop" id="vncd_dock_pop_settings" hidden>
    <h3>${esc(_('Screen'))}</h3>
    <div class="vncd_dock_row" data-row="auto_resize">
      <div>${esc(_('Resize desktop with window'))}<small class="vncd_dock_auto_note"></small></div>
      <button class="vncd_dock_sw" data-setting="vncd_setting_auto_resize"></button>
    </div>
    <div class="vncd_dock_row">
      <div>${esc(_('Scale to window'))}<small>${esc(_('Shrink the desktop to fit instead of scrolling'))}</small></div>
      <button class="vncd_dock_sw" data-setting="noVNC_setting_resize"></button>
    </div>
    <div class="vncd_dock_row">
      <div>${esc(_('Quality:'))}</div>
      <input type="range" min="0" max="9" data-setting="noVNC_setting_quality">
    </div>
    <h3>${esc(_('Connection'))}</h3>
    <div class="vncd_dock_row">
      <div>${esc(_('View only'))}</div>
      <button class="vncd_dock_sw" data-setting="noVNC_setting_view_only"></button>
    </div>
    <h3 data-row="tasks" hidden>${esc(_('Browser tasks'))}</h3>
    <div id="vncd_tasks"></div>
    <div class="vncd_dock_row" data-row="tokens" hidden>
      <div>${esc(_('Agent tokens'))}</div>
      <button data-action="tokens" title="${esc(_('Keys for agents that open only part of the agent API'))}">${esc(_('Manage'))}</button>
    </div>
    <div class="vncd_dock_row" data-row="logout" hidden>
      <button class="vncd_dock_danger" data-action="logout">${esc(_('Log out'))}</button>
    </div>
  </div>`;
document.body.appendChild(wrap);

const notice = document.createElement('div');
notice.id = 'vncd_dock_notice';
notice.hidden = true;
notice.setAttribute('role', 'status');
notice.innerHTML = `${svg('mute')}<span>${esc(_('Sound is off'))}</span>` +
  `<button data-action="sound">${esc(_('Turn sound on'))}</button>`;
document.body.appendChild(notice);
if (BAR) {
  wrap.classList.add('vncd_bar_mode');
  notice.style.display = 'none';
}

// The agent's pointer and click ripples, over the desktop and under the dock.
const layer = document.createElement('div');
layer.id = 'vncd_agent_layer';
layer.innerHTML = '<div id="vncd_agent_pointer"><svg viewBox="0 0 22 22" aria-hidden="true">' +
  '<path d="M2 2 L2 18 L6.5 13.8 L9.6 20.4 L12.4 19.1 L9.4 12.6 L15.5 12.6 Z" fill="#e95420" ' +
  'stroke="#fff" stroke-width="1.5" stroke-linejoin="round"/></svg>' +
  `<span>${esc(_('Agent'))}</span></div>`;
document.body.appendChild(layer);
const agentPointer = layer.firstChild;

const dock = $('vncd_dock');
const handle = $('vncd_dock_handle');
const control = (action) => dock.querySelector(`[data-action="${action}"]`);

function readPinned() {
  try {
    return localStorage.getItem(PIN_KEY) === '1';
  } catch (e) {
    return false;
  }
}
let pinned = readPinned();

let openPop = null;
// In bar mode, where the bar's button for the open popover is, in this
// page's pixels: {left, right}.
let popAnchor = null;

// ---------------------------------------------------------------------------
// Show and hide

let hideTimer = null;
let lastX = -1;
let lastY = -1;

function connected() {
  return !!UI.rfb && UI.rfb._rfbConnectionState === 'connected';
}

function show() {
  wrap.classList.remove('vncd_dock_hidden');
  clearTimeout(hideTimer);
  hideTimer = null;
}

// Boxes come from layout, not getBoundingClientRect: the dock slides in
// with a transform, and a pointer that arrives during the slide is over it.
function box(el) {
  const w = wrap.getBoundingClientRect();
  const left = w.left + el.offsetLeft;
  const top = w.top + el.offsetTop;
  return { left, top, right: left + el.offsetWidth, bottom: top + el.offsetHeight, width: el.offsetWidth };
}

function inside(el, x, y, pad) {
  const r = box(el);
  return r.width > 0 && x >= r.left - pad && x <= r.right + pad && y >= r.top - pad && y <= r.bottom + pad;
}

// Over the shown dock or an open popover, with a margin so the dock does
// not slip away at its edge.
function overDock(x, y) {
  const els = [dock, ...wrap.querySelectorAll('.vncd_dock_pop:not([hidden])')];
  return els.some((el) => inside(el, x, y, HOVER_PAD));
}

// A hidden dock comes back only when the pointer touches the handle.
function overHandle(x, y) {
  return inside(handle, x, y, 0);
}

// The dock stays out while an agent works or the person has taken over: it
// is the agent's status and the way to hand back.
function mayHide() {
  return !pinned && !openPop && connected() && !agentWorking() && !agent.takenOver &&
    !wrap.contains(document.activeElement);
}

function scheduleHide() {
  if (!mayHide() || hideTimer) return;
  hideTimer = setTimeout(() => {
    hideTimer = null;
    // The pointer may have come to rest on the dock since.
    if (!mayHide() || overDock(lastX, lastY) || overHandle(lastX, lastY)) return;
    wrap.classList.add('vncd_dock_hidden');
  }, HIDE_AFTER_MS);
}

document.addEventListener('pointermove', (e) => {
  lastX = e.clientX;
  lastY = e.clientY;
  const hidden = wrap.classList.contains('vncd_dock_hidden');
  if (hidden ? overHandle(e.clientX, e.clientY) : overDock(e.clientX, e.clientY)) show();
  else scheduleHide();
}, true);

// Touch has no hover: a tap on the handle shows the dock, a tap elsewhere
// starts the timer.
document.addEventListener('pointerdown', (e) => {
  lastX = e.clientX;
  lastY = e.clientY;
  if (wrap.contains(e.target)) return;
  if (openPop) closePops();
  scheduleHide();
}, true);
handle.addEventListener('click', show);

// The keyboard reaches the dock's buttons with Tab from outside the
// desktop, which keeps Tab for itself. Focus shows a hidden dock and holds
// it. Escape closes an open popover, and from the dock itself goes back to
// the desktop.
wrap.addEventListener('focusin', show);
wrap.addEventListener('focusout', scheduleHide);
wrap.addEventListener('keydown', (e) => {
  if (e.key !== 'Escape') return;
  e.preventDefault();
  if (openPop) {
    const opener = control('pop:' + openPop);
    closePops();
    opener.focus();
    if (document.activeElement === opener) return;
  }
  if (UI.rfb) UI.rfb.focus();
});

// ---------------------------------------------------------------------------
// Popovers

function closePops() {
  stopActivity();
  wrap.querySelectorAll('.vncd_dock_pop').forEach((p) => { p.hidden = true; });
  dock.querySelectorAll('[data-action^="pop:"]').forEach((b) => b.classList.remove('vncd_on'));
  openPop = null;
  popAnchor = null;
}

function togglePop(name, anchor) {
  const was = openPop === name;
  closePops();
  if (was) {
    scheduleHide();
    return;
  }
  openPop = name;
  popAnchor = anchor || null;
  show();
  control('pop:' + name).classList.add('vncd_on');
  $('vncd_dock_pop_' + name).hidden = false;
  if (name === 'clipboard') {
    const text = $('noVNC_clipboard_text');
    wrap.querySelector('textarea').value = text ? text.value : '';
  }
  if (name === 'activity') startActivity();
  sync();
  placePop();
}

// Under the top bar: left-aligned with the bar's button, or right-aligned
// with it when the popover would not fit to its right, and always inside
// the page. The dock's popovers keep their place under the dock.
const POP_MARGIN = 6;
function placePop() {
  if (!BAR || !openPop || !popAnchor) return;
  const pop = $('vncd_dock_pop_' + openPop);
  const w = pop.offsetWidth;
  const max = window.innerWidth - w - POP_MARGIN;
  let left = popAnchor.left;
  if (left > max) left = popAnchor.right - w;
  left = Math.max(POP_MARGIN, Math.min(left, max));
  pop.style.left = `${Math.round(left)}px`;
}
window.addEventListener('resize', placePop);

// ---------------------------------------------------------------------------
// Activity: the action log of /api/actions, newest first

const ACTIVITY_POLL_MS = 2000;
const ACTIVITY_MAX = 20;
const ACTIVITY_INPUTS = 5;
// Within this many pixels of the top, the list follows the newest record.
const ACTIVITY_STICK_PX = 40;
const actList = wrap.querySelector('.vncd_act_list');
const actState = wrap.querySelector('.vncd_act_state');
let actSince = 0;
let actTimer = null;

function el(tag, cls, text) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
}

function describeInput(i) {
  const at = i.x !== undefined ? ` ${_('at')} ${i.x},${i.y}` : '';
  switch (i.action) {
    case 'click': {
      const b = i.button && i.button !== 'left' ? `${i.button} ` : '';
      const n = i.count > 1 ? ` x${i.count}` : '';
      return `${_('click')} ${b}${at.trim()}${n}`;
    }
    case 'type':
      return i.text !== undefined ? `${_('type')} "${i.text}"` : `${_('type')} ${i.chars} ${_('characters')}`;
    case 'key': return `${_('key')} ${i.keys}`;
    case 'scroll': return `${_('scroll')} ${i.dx},${i.dy}${at}`;
    case 'move': return `${_('move to')} ${i.x},${i.y}`;
    case 'drag': return `${_('drag')} ${i.from} → ${i.to}`;
    case 'wait': return `${_('wait')} ${i.ms} ms`;
    case 'exec':
      return i.command !== undefined ? `${_('run')} "${i.command}"` : `${_('run')} ${i.chars} ${_('characters')}`;
    case 'clipboard_set':
      return i.text !== undefined ? `${_('copy')} "${i.text}"` : `${_('copy')} ${i.chars} ${_('characters')}`;
    case 'write_file': return `${_('write')} ${i.path} (${i.bytes} B)`;
    case 'down': case 'up': return `${i.action} ${i.button}`;
    default: return i.action;
  }
}

const KIND = { before: 'Before', change: 'Changed', settled: 'Settled', event: '' };

function renderRecord(r) {
  const row = el('div', 'vncd_act');
  if (r.width) {
    const img = el('img');
    img.loading = 'lazy';
    img.alt = '';
    img.src = apiUrl(`actions/${r.seq}.jpg`);
    // Reserve the height, so pictures that load later do not move the list.
    if (r.height) img.style.aspectRatio = `${r.width} / ${r.height}`;
    img.addEventListener('click', () => viewPicture(img.src));
    row.appendChild(img);
  }
  const meta = el('div', 'vncd_act_meta');
  const head = [new Date(r.time).toLocaleTimeString()];
  if (KIND[r.kind]) head.push(_(KIND[r.kind]));
  if (r.changed !== undefined) head.push(`${r.changed}%`);
  meta.appendChild(el('small', null, head.join(' · ')));
  if (r.event) meta.appendChild(el('div', null, r.event));
  for (const i of r.inputs.slice(0, ACTIVITY_INPUTS)) {
    const line = el('div');
    line.appendChild(el('span', 'vncd_act_who' + (i.who === 'agent' ? ' vncd_agent' : ''),
      i.who === 'agent' ? _('Agent') : _('Person')));
    line.appendChild(document.createTextNode(describeInput(i)));
    if (i.note) line.appendChild(el('div', 'vncd_act_note', i.note));
    meta.appendChild(line);
  }
  if (r.inputs.length > ACTIVITY_INPUTS) {
    meta.appendChild(el('div', 'vncd_act_note', `${r.inputs.length - ACTIVITY_INPUTS} ${_('more')}`));
  }
  row.appendChild(meta);
  return row;
}

function showMode(mode) {
  wrap.querySelectorAll('[data-mode]').forEach((b) => {
    const on = b.dataset.mode === mode;
    b.classList.toggle('vncd_on', on);
    b.setAttribute('aria-checked', on ? 'true' : 'false');
  });
  if (mode === 'off') actState.textContent = _('Recording is off');
}

// The recording mode; deliberately not something an agent can change.
async function setMode(mode) {
  try {
    const res = await fetch(apiUrl('record'), {
      method: 'PUT',
      credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ mode }),
    });
    showMode((await res.json()).data.mode);
  } catch (e) {
    // the next poll shows the mode the server has
  }
  pollActivity();
}
wrap.querySelectorAll('[data-mode]').forEach((b) => b.addEventListener('click', () => setMode(b.dataset.mode)));

async function pollActivity() {
  let d;
  try {
    const res = await fetch(apiUrl('actions', 'since=' + actSince),
      { credentials: 'same-origin', cache: 'no-store' });
    d = (await res.json()).data;
  } catch (e) {
    return;
  }
  actState.textContent = d.recording ? _('Recording') : '';
  showMode(d.mode);
  const records = d.records.slice(-ACTIVITY_MAX);
  if (!records.length) return;
  // The newest records are at the top: stay there unless the person
  // scrolled down to read older ones.
  const atNewest = actList.scrollTop < ACTIVITY_STICK_PX;
  actList.querySelector('.vncd_act_empty')?.remove();
  for (const r of records) {
    actList.prepend(renderRecord(r));
    actSince = r.seq;
  }
  while (actList.children.length > ACTIVITY_MAX) actList.lastChild.remove();
  if (atNewest) actList.scrollTop = 0;
}

// A recorded picture, full size over the desktop; a click or Escape closes
// it. Outside the dock, whose transform would hold a fixed element in.
const actView = document.createElement('div');
actView.id = 'vncd_act_view';
actView.setAttribute('role', 'dialog');
actView.setAttribute('aria-label', _('Recorded picture'));
actView.hidden = true;
actView.appendChild(document.createElement('img'));
document.body.appendChild(actView);
function viewPicture(src) {
  actView.querySelector('img').src = src;
  actView.hidden = false;
}
function closePicture() {
  actView.hidden = true;
  actView.querySelector('img').removeAttribute('src');
}
actView.addEventListener('click', closePicture);
// Escape closes the picture and does not reach the desktop, so it does not
// take over either.
window.addEventListener('keydown', (e) => {
  if (actView.hidden || e.key !== 'Escape') return;
  e.preventDefault();
  e.stopImmediatePropagation();
  closePicture();
}, true);

function startActivity() {
  stopActivity();
  actList.scrollTop = 0;
  pollActivity();
  actTimer = setInterval(pollActivity, ACTIVITY_POLL_MS);
}

function stopActivity() {
  clearInterval(actTimer);
  actTimer = null;
}

// ---------------------------------------------------------------------------
// Controls

function click(id) {
  const el = $(id);
  if (el && !el.disabled) el.click();
}

function setInput(el, value) {
  if (!el || el.disabled) return;
  if (el.type === 'checkbox') el.checked = value;
  else el.value = value;
  el.dispatchEvent(new Event('change'));
}

const actions = {
  sound: () => click('vncd_sound_button'),
  keyboard: () => click('noVNC_keyboard_button'),
  drag: () => click('noVNC_view_drag_button'),
  fit: () => click('vncd_resize_button'),
  fullscreen: () => click('noVNC_fullscreen_button'),
  pin: () => {
    pinned = !pinned;
    try {
      localStorage.setItem(PIN_KEY, pinned ? '1' : '0');
    } catch (e) {
      // storage blocked: the pin lasts until the page reloads
    }
    if (pinned) show();
    else scheduleHide();
    sync();
  },
  control: () => setControl(agent.takenOver ? 'agent' : 'person'),
  tokens: () => {
    window.open(new URL('../../tokens.html', location.href).toString(), '_blank', 'noopener');
  },
  logout: async () => {
    closePops();
    try {
      await fetch(apiUrl('logout'), { method: 'POST', credentials: 'same-origin' });
    } catch (e) {
      // the reload shows whatever state the server is in
    }
    window.top.location.reload();
  },
};

// vncd's API, relative to this page in the noVNC directory.
function apiUrl(name, search) {
  const url = new URL('../../api/' + name, location.href);
  url.username = '';
  url.password = '';
  if (search) url.search = search;
  return url.toString();
}

// ---------------------------------------------------------------------------
// The agent: what it did last, its pointer, take over and hand back

// controlled: MODE=agent, so the person can take over; takenOver: the
// control state is person; switching: a PUT is on its way.
const agent = { seq: 0, text: '', x: null, y: null, at: 0, controlled: false, takenOver: false, switching: false };

function agentWorking() {
  return agent.seq > 0 && performance.now() - agent.at < WORKING_MS;
}

// Screen pixels to page pixels, through noVNC's scaling and viewport.
function toPage(x, y) {
  const rfb = UI.rfb;
  const canvas = rfb && rfb._canvas;
  if (!canvas || !canvas.width || !canvas.height) return null;
  const r = canvas.getBoundingClientRect();
  const vp = (rfb._display && rfb._display._viewportLoc) || { x: 0, y: 0 };
  return {
    x: r.left + (x - vp.x) * r.width / canvas.width,
    y: r.top + (y - vp.y) * r.height / canvas.height,
  };
}

function ripple(x, y) {
  const p = toPage(x, y);
  if (!p) return;
  const r = document.createElement('div');
  r.className = 'vncd_agent_ripple';
  r.style.left = p.x + 'px';
  r.style.top = p.y + 'px';
  r.addEventListener('animationend', () => r.remove());
  layer.appendChild(r);
}

function syncAgent() {
  const working = agentWorking();
  const box = dock.querySelector('.vncd_dock_agent');
  box.hidden = !agent.seq && !agent.takenOver;
  const dot = box.querySelector('.vncd_dock_dot');
  dot.classList.toggle('vncd_agent', working && !agent.takenOver);
  dot.classList.toggle('vncd_paused', agent.takenOver);
  const text = agent.takenOver ? _('Taken over: the agent waits') :
    working ? `${_('Agent working')} · ${agent.text}` : _('Agent idle');
  const label = box.querySelector('.vncd_dock_agent_text');
  if (label.textContent !== text) label.textContent = text;
  label.title = agent.text;
  const b = box.querySelector('[data-action=control]');
  b.hidden = !agent.controlled;
  const tip = agent.takenOver ? _('Hand back') : _('Take over');
  if (b.textContent !== tip) b.textContent = tip;
  b.title = agent.takenOver ? _('Let the agent act again') :
    _('Stop the agent; using the desktop does the same');
  b.classList.toggle('vncd_accent', agent.takenOver);
  if (working || agent.takenOver) show();

  // The agent's pointer shows only while the agent is in control.
  const p = working && !agent.takenOver && agent.x !== null ? toPage(agent.x, agent.y) : null;
  agentPointer.classList.toggle('vncd_on', !!p && connected());
  if (p) agentPointer.style.transform = `translate(${p.x - 2}px, ${p.y - 2}px)`;
}

let stateSeen = false;

// Calls waiting for the person's approval: a card each, and the points
// they aim at marked on the desktop.
const approvalBox = document.createElement('div');
approvalBox.id = 'vncd_approvals';
approvalBox.setAttribute('role', 'alert');
document.body.appendChild(approvalBox);
let approvals = [];

function approvalWhat(a) {
  const g = a.arguments || {};
  if (a.tool === 'exec') return g.command || '';
  if (a.tool === 'write_file') return `${g.path || ''}\n${String(g.content || '').slice(0, 400)}`;
  if (a.tool === 'clipboard_set') return g.text || '';
  if (a.tool === 'type') return g.text || '';
  if (a.tool === 'key') return g.keys || '';
  return JSON.stringify(g, null, 1);
}

let handoffs = [];

function renderApprovals() {
  const ids = approvals.map((a) => a.id).concat(handoffs.map((h) => h.id)).join();
  if (approvalBox.dataset.ids !== ids) {
    approvalBox.dataset.ids = ids;
    approvalBox.innerHTML = approvals.map((a) => `<div class="vncd_apr" data-id="${esc(a.id)}">
      <h4>${esc(_('The agent asks to'))} ${esc(a.tool)}${a.targets.length ? ' · ' + esc(a.targets.map((t) => t.join(',')).join(' → ')) : ''}</h4>
      <pre>${esc(approvalWhat(a))}</pre>
      ${a.note ? `<div class="vncd_apr_note">${esc(_("Agent's note"))}: ${esc(a.note)}</div>` : ''}
      <div class="vncd_apr_meta">${esc(a.reason)}${a.agent ? ' · ' + esc(a.agent) : ''} · ${esc(a.id)}</div>
      <div class="vncd_apr_btns">
        <button data-decide="deny">${esc(_('Deny'))}</button>
        <button class="vncd_apr_yes" data-decide="approve">${esc(_('Approve once'))}</button>
      </div></div>`).join('') + handoffs.map((h) => `<div class="vncd_apr" data-handoff="${esc(h.id)}">
      <h4>${esc(_('The agent needs you'))}</h4>
      <div>${esc(h.reason)}</div>
      <div class="vncd_apr_meta">${esc(h.url)}${h.agent ? ' · ' + esc(h.agent) : ''}</div>
      <div class="vncd_apr_meta">${esc(_('Take over, do it on the desktop, then hand back.'))}</div>
      <div class="vncd_apr_btns">
        <button data-finish="cancel">${esc(_('I will not'))}</button>
        <button class="vncd_apr_yes" data-finish="done">${esc(_('Done'))}</button>
      </div></div>`).join('');
  }
  layer.querySelectorAll('.vncd_apr_target').forEach((e) => e.remove());
  if (!connected()) return;
  for (const a of approvals) {
    for (const [x, y] of a.targets) {
      const p = toPage(x, y);
      if (!p) continue;
      const m = document.createElement('div');
      m.className = 'vncd_apr_target';
      m.style.left = p.x + 'px';
      m.style.top = p.y + 'px';
      layer.appendChild(m);
    }
  }
}

approvalBox.addEventListener('click', async (e) => {
  const f = e.target.closest('[data-finish]');
  if (f) {
    const card = f.closest('[data-handoff]');
    card.querySelectorAll('button').forEach((x) => { x.disabled = true; });
    await fetch(apiUrl(`handoffs/${encodeURIComponent(card.dataset.handoff)}`), {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ done: f.dataset.finish === 'done' }),
    }).catch(() => card.querySelectorAll('button').forEach((x) => { x.disabled = false; }));
    return;
  }
  const b = e.target.closest('[data-decide]');
  if (!b) return;
  const card = b.closest('[data-id]');
  card.querySelectorAll('button').forEach((x) => { x.disabled = true; });
  try {
    await fetch(apiUrl(`approvals/${encodeURIComponent(card.dataset.id)}/decision`), {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ approve: b.dataset.decide === 'approve' }),
    });
  } catch (err) {
    card.querySelectorAll('button').forEach((x) => { x.disabled = false; });
  }
});
window.addEventListener('resize', renderApprovals);

let tasksSeen = '';

function renderTasks(tasks) {
  const key = JSON.stringify(tasks);
  if (key === tasksSeen) return;
  tasksSeen = key;
  wrap.querySelector('[data-row=tasks]').hidden = !tasks.length;
  wrap.querySelector('#vncd_tasks').innerHTML = tasks.map((t) => {
    const paused = t.status === 'taken_over';
    const where = t.isolation === 'shared_profile' ? _('your browser profile') : _('separate cookies');
    return `<div class="vncd_dock_row" data-task="${esc(t.id)}">
      <div>${esc(t.name)}<small>${esc(where)} · ${esc(paused ? _('you have it') : _('agent working'))}${t.agent ? ' · ' + esc(t.agent) : ''}</small></div>
      <button data-task-action="${paused ? 'hand_back' : 'take_over'}">${esc(paused ? _('Hand back') : _('Take over'))}</button>
      <button class="vncd_dock_danger" data-task-action="stop" title="${esc(_('End the task and close its tabs'))}">${esc(_('Stop'))}</button>
    </div>`;
  }).join('');
}

wrap.querySelector('#vncd_tasks').addEventListener('click', async (e) => {
  const b = e.target.closest('[data-task-action]');
  if (!b) return;
  e.stopPropagation();
  const row = b.closest('[data-task]');
  row.querySelectorAll('button').forEach((x) => { x.disabled = true; });
  try {
    await fetch(apiUrl(`tasks/${encodeURIComponent(row.dataset.task)}`), {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ action: b.dataset.taskAction }),
    });
  } finally {
    tasksSeen = '';
  }
});

function onState(d) {
  renderTasks(d.tasks || []);
  approvals = d.approvals || [];
  handoffs = d.handoffs || [];
  renderApprovals();
  if (d.config.webPassword) wrap.querySelector('[data-row=logout]').hidden = false;
  if (d.config.webPassword && d.config.agentApi !== false) wrap.querySelector('[data-row=tokens]').hidden = false;
  agent.controlled = d.config.mode === 'agent';
  if (!agent.switching) agent.takenOver = d.control === 'person';
  const a = d.agentAction;
  if (a && a.seq !== agent.seq) {
    Object.assign(agent, { seq: a.seq, text: a.text, x: a.x, y: a.y, at: performance.now() - a.agoMs });
    // Actions from before the page loaded are not replayed.
    if (stateSeen && a.click && a.x !== null) ripple(a.x, a.y);
  }
  stateSeen = true;
  syncAgent();
}

async function pollState() {
  let id = -1;
  for (;;) {
    try {
      const res = await fetch(apiUrl('state', 'id=' + id), { credentials: 'same-origin', cache: 'no-store' });
      if (!res.ok) throw new Error('HTTP ' + res.status);
      const st = await res.json();
      // A restarted vncd counts ids from the start again.
      id = st.data.id;
      onState(st.data);
    } catch (e) {
      id = -1;
      await new Promise((r) => setTimeout(r, STATE_RETRY_MS));
    }
  }
}
pollState();

// Take over (person) or hand back (agent).
async function setControl(by) {
  agent.switching = true;
  agent.takenOver = by === 'person';
  syncAgent();
  try {
    const res = await fetch(apiUrl('control'), {
      method: 'PUT',
      credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ by: by }),
    });
    if (res.ok) agent.takenOver = (await res.json()).data.by === 'person';
  } catch (e) {
    // the next state shows what the server has
  } finally {
    agent.switching = false;
    syncAgent();
  }
}

// The person's own click, drag, scroll or key press on the desktop takes
// over from the agent at once. A pointer that only moves does not, so
// crossing the desktop to reach the bar or the dock is not a take over.
// Agent input does not raise page events.
function personActed(e) {
  if (!agent.controlled || !e.isTrusted || agent.takenOver || agent.switching) return;
  if (!connected() || UI.rfb.viewOnly) return;
  if ([wrap, notice, actView, approvalBox].some((el) => el.contains(e.target))) return;
  setControl('person');
}
['pointerdown', 'wheel', 'keydown'].forEach((t) =>
  document.addEventListener(t, personActed, { capture: true, passive: true }));

// Keep keyboard focus on the desktop: buttons do not take it.
wrap.addEventListener('mousedown', (e) => {
  if (e.target.closest('button, [role=button]')) e.preventDefault();
});
notice.addEventListener('mousedown', (e) => e.preventDefault());

function onAction(e) {
  const el = e.target.closest('[data-action]');
  if (!el) return;
  const a = el.dataset.action;
  if (a.startsWith('pop:')) togglePop(a.slice(4));
  else if (actions[a]) actions[a]();
  sync();
}
wrap.addEventListener('click', onAction);
notice.addEventListener('click', onAction);

wrap.querySelectorAll('[data-key]').forEach((b) => b.addEventListener('click', () => {
  click(b.dataset.key);
  sync();
}));

wrap.querySelector('textarea').addEventListener('input', (e) => {
  const text = $('noVNC_clipboard_text');
  if (!text) return;
  text.value = e.target.value;
  text.dispatchEvent(new Event('change'));
});


wrap.querySelectorAll('.vncd_dock_sw[data-setting]').forEach((sw) => sw.addEventListener('click', () => {
  const el = $(sw.dataset.setting);
  if (!el) return;
  if (el.id === 'noVNC_setting_resize') setInput(el, el.value === 'scale' ? 'off' : 'scale');
  else setInput(el, !el.checked);
  sync();
}));
wrap.querySelector('input[type=range]').addEventListener('input', (e) => {
  setInput($('noVNC_setting_quality'), e.target.value);
});

// ---------------------------------------------------------------------------
// State, polled like the rest of the hook

const hiddenIn = (el) => !el || el.classList.contains('noVNC_hidden') || el.hidden;
let noticeShown = false;
let soundShown = null;
let wasConnected = false;
let wasEverConnected = false;
let noticeTimer = null;

function soundAvailable() {
  return !hiddenIn($('vncd_sound_button'));
}

function soundOn() {
  const b = $('vncd_sound_button');
  return !!b && !b.getAttribute('src').includes('sound-off');
}

function sync() {
  const rfb = UI.rfb;
  const state = rfb ? rfb._rfbConnectionState : 'disconnected';
  const isConnected = state === 'connected';
  dock.querySelector('.vncd_dock_dot').classList.toggle('vncd_on', isConnected);
  // Until the first connection the page is connecting; after it, every
  // attempt is a reconnect. The hook retries by itself.
  let text = isConnected ? _('Connected') : wasEverConnected ? _('Reconnecting...') : _('Connecting...');
  if (isConnected && rfb._fbWidth) text += ` · ${rfb._fbWidth}×${rfb._fbHeight}`;
  const sound = soundAvailable();
  if (sound) text += ' · WebRTC';
  dock.querySelector('.vncd_dock_text').textContent = text;
  // noVNC still writes its status into its hidden popup: the last failure.
  const status = $('noVNC_status');
  dock.querySelector('.vncd_dock_text').title =
    !isConnected && status && status.classList.contains('noVNC_status_error') ? status.textContent : '';
  if (!isConnected) show();
  // The dock may hide only once connected: start the timer then.
  if (isConnected && !wasConnected) scheduleHide();
  wasConnected = isConnected;
  if (isConnected) wasEverConnected = true;

  const on = sound && soundOn();
  const s = control('sound');
  s.hidden = !sound;
  s.classList.toggle('vncd_accent', sound && !on);
  // Rebuilt only on change, so a click in progress keeps its target.
  if (soundShown !== on) {
    soundShown = on;
    const tip = on ? _('Turn sound off') : _('Turn sound on');
    s.innerHTML = svg(on ? 'sound' : 'mute') + `<span class="vncd_dock_tip">${esc(tip)}</span>`;
    s.setAttribute('aria-label', tip);
  }

  if (sound && !on && !noticeShown) {
    noticeShown = true;
    notice.hidden = false;
    noticeTimer = setTimeout(() => { notice.hidden = true; }, NOTICE_MS);
  }
  if (on && !notice.hidden) {
    clearTimeout(noticeTimer);
    notice.hidden = true;
  }

  control('keyboard').hidden = hiddenIn($('noVNC_keyboard_button')) ||
    !document.documentElement.classList.contains('noVNC_touch');
  const drag = $('noVNC_view_drag_button');
  control('drag').hidden = hiddenIn(drag);
  control('drag').classList.toggle('vncd_on', !!drag && drag.classList.contains('noVNC_selected'));

  const fit = $('vncd_resize_button');
  const f = control('fit');
  f.hidden = hiddenIn(fit);
  f.disabled = !!fit && fit.classList.contains('vncd_disabled');
  const fitTip = f.querySelector('.vncd_dock_tip');
  if (fit && fitTip.textContent !== fit.title) fitTip.textContent = fit.title;
  control('fullscreen').hidden = hiddenIn($('noVNC_fullscreen_button'));
  control('pin').classList.toggle('vncd_on', pinned);

  wrap.querySelectorAll('[data-key]').forEach((b) => {
    const el = $(b.dataset.key);
    b.hidden = !el;
    b.classList.toggle('vncd_on', !!el && el.classList.contains('noVNC_selected'));
  });

  if (openPop === 'settings') syncSettings();
  placePop();
  syncAgent();
}

function syncSettings() {
  const auto = $('vncd_setting_auto_resize');
  const row = wrap.querySelector('[data-row="auto_resize"]');
  row.hidden = !auto || auto.closest('li').hidden;
  if (auto) {
    const sw = row.querySelector('.vncd_dock_sw');
    sw.classList.toggle('vncd_on', auto.checked);
    sw.disabled = auto.disabled;
    row.querySelector('.vncd_dock_auto_note').textContent = auto.disabled ?
      auto.parentElement.title : _('Off keeps the current desktop size');
  }
  wrap.querySelectorAll('.vncd_dock_sw[data-setting]').forEach((sw) => {
    const el = $(sw.dataset.setting);
    if (!el || el.id === 'vncd_setting_auto_resize') return;
    sw.classList.toggle('vncd_on', el.id === 'noVNC_setting_resize' ? el.value === 'scale' : el.checked);
    sw.disabled = el.disabled;
  });
  const q = $('noVNC_setting_quality');
  const range = wrap.querySelector('input[type=range]');
  if (q && document.activeElement !== range) range.value = q.value;
  range.disabled = !q || q.disabled;
}

setInterval(sync, 300);
sync();
if (pinned) show();
else scheduleHide();

// The top bar in the outer page opens the dock's popovers: Activity,
// Clipboard, Extra keys and Settings, each under the bar's button, given as
// anchor {left, right} in this page's pixels. Returns whether the popover is open now.
window.vncdTogglePop = (name, anchor) => {
  togglePop(name, anchor);
  return openPop === name;
};
window.vncdOpenPop = () => openPop;
// The bar's resize item: noVNC's "fit desktop to window", and whether it
// applies now.
window.vncdFit = () => actions.fit();
window.vncdFitInfo = () => {
  const fit = $('vncd_resize_button');
  return { shown: !hiddenIn(fit), disabled: !!fit && fit.classList.contains('vncd_disabled'),
    title: fit ? fit.title : '' };
};
