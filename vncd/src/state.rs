//! Shared runtime state behind the HTTP API.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::watch;
use tracing::{info, warn};

use crate::activity::{Activity, AgentAction};
use crate::agent::{Action, Agent};
use crate::clipboard::ClipboardHub;
use crate::config::{Config, DISPLAY, Resolution};
use crate::control::{By, Control, Mode};
use crate::procs;
use crate::programs;
use crate::record::Recorder;
use crate::supervisor::Supervisor;
use crate::webrtc::WebRtc;
use crate::wlrandr;

use crate::xrandr;

/// Abstraction over process control so the HTTP layer can be tested
/// without X.
pub trait Desktop: Send + Sync + 'static {
    fn healthy(&self) -> bool;
    /// Restart the X group at `res`.
    fn restart(&self, res: Resolution) -> futures_util::future::BoxFuture<'_, ()>;
    /// Change the size of the running X screen, keeping the session.
    fn resize(&self, res: Resolution) -> futures_util::future::BoxFuture<'_, anyhow::Result<()>>;
}

pub struct SupervisedDesktop {
    pub cfg: Config,
    pub sup: Arc<Supervisor>,
    pub password_file: Option<PathBuf>,
    /// The remote desktop session in GNOME on Wayland.
    pub gnome: Option<Arc<crate::gnome::Gnome>>,
}

impl Desktop for SupervisedDesktop {
    fn healthy(&self) -> bool {
        self.sup.healthy()
    }

    fn restart(&self, res: Resolution) -> futures_util::future::BoxFuture<'_, ()> {
        Box::pin(async move {
            let specs = programs::x_group(&self.cfg, res, self.password_file.as_deref());
            self.sup.restart_x_group(specs).await;
            // labwc's headless output always starts at 1280x720.
            if self.cfg.desktop.is_wayland()
                && let Err(e) = self.resize(res).await
            {
                warn!("cannot set the screen to {res}: {e:#}");
            }
        })
    }

    fn resize(&self, res: Resolution) -> futures_util::future::BoxFuture<'_, anyhow::Result<()>> {
        match (&self.gnome, self.cfg.desktop.is_wayland()) {
            (Some(g), _) => Box::pin(g.resize(res)),
            (None, true) => Box::pin(resize_wayland(&self.cfg, res)),
            (None, false) => Box::pin(resize_live(res)),
        }
    }
}

async fn wlr_randr(cfg: &Config, args: &[String]) -> anyhow::Result<String> {
    let mut cmd = Command::new("wlr-randr");
    cmd.args(args)
        .env("XDG_RUNTIME_DIR", cfg.runtime_dir())
        .env("WAYLAND_DISPLAY", programs::WAYLAND_DISPLAY);
    let (code, out) = procs::output(&mut cmd, XRANDR_TIMEOUT).await?;
    if code != 0 {
        anyhow::bail!("wlr-randr {} exited with {code}", args.join(" "));
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

async fn query_output(cfg: &Config) -> anyhow::Result<wlrandr::Output> {
    let text = wlr_randr(cfg, &["--json".to_string()]).await?;
    wlrandr::parse(&text).ok_or_else(|| anyhow::anyhow!("cannot parse wlr-randr output: {text}"))
}

/// labwc applies a custom mode at once and keeps it; no retry is needed.
async fn resize_wayland(cfg: &Config, res: Resolution) -> anyhow::Result<()> {
    let output = query_output(cfg).await?;
    wlr_randr(cfg, &wlrandr::plan(&output, res)).await?;
    match query_output(cfg).await?.current {
        Some(now) if now == res => Ok(()),
        now => anyhow::bail!("the screen is {now:?} after resizing to {res}"),
    }
}

/// How often a resize is applied before `vncd` gives up, and how long the
/// screen must keep the new size: GNOME's mutter sometimes puts the output
/// back to its preferred mode right after a RANDR change from outside.
const RESIZE_TRIES: u32 = 3;
const RESIZE_SETTLE: Duration = Duration::from_millis(1500);
const XRANDR_TIMEOUT: Duration = Duration::from_secs(5);

async fn xrandr(args: &[String]) -> anyhow::Result<String> {
    let mut cmd = Command::new("xrandr");
    cmd.args(args).env("DISPLAY", DISPLAY);
    let (code, out) = procs::output(&mut cmd, XRANDR_TIMEOUT).await?;
    if code != 0 {
        anyhow::bail!("xrandr {} exited with {code}", args.join(" "));
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

async fn query_screen() -> anyhow::Result<xrandr::Screen> {
    let text = xrandr(&[]).await?;
    xrandr::parse(&text).ok_or_else(|| anyhow::anyhow!("cannot parse xrandr output: {text}"))
}

async fn resize_live(res: Resolution) -> anyhow::Result<()> {
    for attempt in 1..=RESIZE_TRIES {
        let screen = query_screen().await?;
        for args in xrandr::plan(&screen, res) {
            xrandr(&args).await?;
        }
        tokio::time::sleep(RESIZE_SETTLE).await;
        let now = query_screen().await?.current;
        if now == res {
            return Ok(());
        }
        warn!("screen is {now} after resizing to {res} (try {attempt}/{RESIZE_TRIES})");
    }
    anyhow::bail!("the screen did not keep the size {res}")
}

pub struct AppState {
    pub cfg: Config,
    pub desktop: Arc<dyn Desktop>,
    /// Clipboard text shared by `/api/clipboard` and the X bridge.
    pub clipboard: Arc<ClipboardHub>,
    /// Screenshots and input for the agent API.
    pub agent: Arc<dyn Agent>,
    /// Action recording around agent and person input.
    pub recorder: Arc<Recorder>,
    /// The WebRTC socket, in the labwc flavor when its port could be bound.
    webrtc: std::sync::OnceLock<Arc<WebRtc>>,
    event: watch::Sender<u64>,
    resolution: Mutex<Resolution>,
    size_changed_count: AtomicU32,
    health: AtomicBool,
    /// labwc came back after a restart and needs its size again.
    size_lost: AtomicBool,
    restart_lock: tokio::sync::Mutex<()>,
    /// When `/websockify` last forwarded bytes from a VNC client.
    vnc_input: Mutex<Option<tokio::time::Instant>>,
    /// The agents' last action.
    activity: Activity,
    /// Who controls the desktop; only in `MODE=agent`.
    control: Option<Control>,
    /// The screens agents were shown.
    pub observations: crate::observe::Observations,
    /// Agent actions that change the desktop.
    pub journal: crate::journal::Journal,
    /// Agent tokens, used when `WEB_PASSWORD` is set.
    pub tokens: Arc<crate::tokens::Tokens>,
    /// Calls waiting for, or holding, the person's approval.
    pub approvals: crate::approvals::Approvals,
    /// Chromium, started on demand for the Browser API and snapshots.
    pub browser: Arc<crate::browser::Browser>,
    /// Named browser profiles, each its own Chromium.
    pub profiles: std::collections::BTreeMap<String, Arc<crate::browser::Browser>>,
    /// Browser snapshots and their refs.
    pub snapshots: crate::snapshot::Snapshots,
    /// Steps the agent waits for the person to do.
    pub handoffs: crate::runs::Handoffs,
    /// Agent tasks and the browser tabs each holds.
    pub tasks: crate::tasks::Tasks,
}

#[derive(Debug, serde::Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StateConfig {
    pub fixed_resolution: bool,
    pub size_changed_count: u32,
    /// The Wayland desktops stream over WebRTC (`/api/webrtc`).
    pub webrtc_available: bool,
    /// A web password guards the page, so the dock offers to log out.
    pub web_password: bool,
    /// `MODE`.
    pub mode: Mode,
    /// The top bar's items, unless the page URL names them: `TOP_BAR`, or
    /// else `MODE`'s default.
    pub top_bar: Option<String>,
    /// The recording mode, which `/api/record` can change.
    pub record_mode: crate::record::Mode,
    /// `TAKE_OVER_STRICT`: a take over also stops the Browser API and
    /// running commands.
    pub take_over_strict: bool,
    /// `OBSERVATION_CHECK`.
    pub observation_check: crate::observe::Check,
}

#[derive(Debug, serde::Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StateData {
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub config: StateConfig,
    /// Who controls the desktop in `MODE=agent`: `agent`, or `person`
    /// after a take over. `None` in `MODE=person`.
    pub control: Option<By>,
    /// A recording window is open.
    pub recording: bool,
    pub agent_action: Option<AgentAction>,
    /// Calls waiting for the person's approval.
    pub approvals: Vec<crate::approvals::Approval>,
    /// Steps the agent waits for the person to do.
    pub handoffs: Vec<crate::runs::Handoff>,
    /// Browser tasks that are not stopped.
    pub tasks: Vec<crate::tasks::Task>,
}

pub enum ResetOutcome {
    Ready,
    NotReady,
}

impl AppState {
    #[cfg(test)]
    pub fn new(cfg: Config, desktop: Arc<dyn Desktop>) -> Arc<Self> {
        Self::with_agent(cfg, desktop, Arc::new(crate::xagent::XAgent::default()))
    }

    #[cfg(test)]
    pub fn with_agent(cfg: Config, desktop: Arc<dyn Desktop>, agent: Arc<dyn Agent>) -> Arc<Self> {
        Self::with_parts(cfg, desktop, agent, ClipboardHub::new())
    }

    pub fn with_parts(
        cfg: Config,
        desktop: Arc<dyn Desktop>,
        agent: Arc<dyn Agent>,
        clipboard: Arc<ClipboardHub>,
    ) -> Arc<Self> {
        let (event, _) = watch::channel(0);
        let journal = crate::journal::Journal::open(&cfg.state_dir);
        let tokens = Arc::new(crate::tokens::Tokens::open(&cfg.state_dir));
        let browser = crate::browser::Browser::new(&cfg);
        let profiles = cfg
            .browser_profiles
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let port = crate::programs::PROFILE_PORT_BASE + i as u16;
                let spec = crate::programs::browser_profile(&cfg, name, port);
                (
                    name.clone(),
                    crate::browser::Browser::with_launch(port, spec),
                )
            })
            .collect();
        Arc::new_cyclic(|me: &std::sync::Weak<Self>| {
            let recorder = Recorder::new(cfg.record.clone(), agent.clone());
            let control = (cfg.mode == Mode::Agent).then(Control::default);
            // A window opening or closing ends the long poll.
            let me = me.clone();
            recorder.on_change(Box::new(move || {
                if let Some(s) = me.upgrade() {
                    s.notify();
                }
            }));
            Self {
                recorder,
                resolution: Mutex::new(cfg.initial_resolution()),
                cfg,
                desktop,
                clipboard,
                agent,
                webrtc: std::sync::OnceLock::new(),
                event,
                size_changed_count: AtomicU32::new(0),
                health: AtomicBool::new(false),
                size_lost: AtomicBool::new(false),
                restart_lock: tokio::sync::Mutex::new(()),
                vnc_input: Mutex::new(None),
                activity: Activity::default(),
                control,
                observations: Default::default(),
                journal,
                tokens,
                approvals: Default::default(),
                browser,
                profiles,
                snapshots: Default::default(),
                handoffs: Default::default(),
                tasks: Default::default(),
            }
        })
    }

    pub fn note_vnc_input(&self) {
        *self.vnc_input.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(tokio::time::Instant::now());
    }

    /// Wait until `gap` has passed since the last VNC client bytes.
    pub async fn vnc_quiet(&self, gap: Duration) {
        loop {
            let last = *self.vnc_input.lock().unwrap_or_else(|e| e.into_inner());
            match last {
                Some(t) if t.elapsed() < gap => tokio::time::sleep_until(t + gap).await,
                _ => return,
            }
        }
    }

    pub fn set_webrtc(&self, w: Arc<WebRtc>) {
        let _ = self.webrtc.set(w);
    }

    pub fn webrtc(&self) -> Option<Arc<WebRtc>> {
        self.webrtc.get().cloned()
    }

    pub fn event_id(&self) -> u64 {
        *self.event.borrow()
    }

    pub fn notify(&self) {
        self.event.send_modify(|id| *id += 1);
    }

    /// Wait until the event id moves past `id`, at most `timeout`.
    /// Returns immediately when the caller is already behind.
    pub async fn wait(&self, id: i64, timeout: Duration) {
        let mut rx = self.event.subscribe();
        let current = *rx.borrow_and_update() as i64;
        if id < current {
            return;
        }
        let _ = tokio::time::timeout(timeout, rx.changed()).await;
    }

    /// Recompute health and notify waiters when it changed.
    pub fn refresh_health(&self) -> bool {
        let now = self.desktop.healthy();
        if self.health.swap(now, Ordering::SeqCst) != now {
            info!("health changed to {now}");
            if now && self.cfg.desktop.is_wayland() {
                self.size_lost.store(true, Ordering::SeqCst);
            }
            self.notify();
        }
        now
    }

    /// One health check. labwc's headless output starts at 1280x720 whenever
    /// the supervisor restarts labwc, so a Wayland desktop that is healthy
    /// again gets its size back. A reset in progress sets the size itself.
    pub async fn health_tick(&self) {
        self.refresh_health();
        if !self.size_lost.load(Ordering::SeqCst) {
            return;
        }
        let Ok(_guard) = self.restart_lock.try_lock() else {
            return;
        };
        self.size_lost.store(false, Ordering::SeqCst);
        let res = *self.resolution.lock().unwrap();
        if let Err(e) = self.desktop.resize(res).await {
            warn!("cannot set the screen back to {res}: {e:#}");
        }
    }

    pub fn snapshot(&self) -> StateData {
        let res = *self.resolution.lock().unwrap();
        StateData {
            id: self.event_id(),
            width: res.width,
            height: res.height,
            config: StateConfig {
                fixed_resolution: self.cfg.resolution.is_some(),
                size_changed_count: self.size_changed_count.load(Ordering::SeqCst),
                webrtc_available: self.webrtc().is_some(),
                web_password: self.cfg.web_password.is_some(),
                mode: self.cfg.mode,
                top_bar: self.cfg.top_bar.clone(),
                record_mode: self.recorder.mode(),
                take_over_strict: self.cfg.take_over_strict,
                observation_check: self.cfg.observation_check,
            },
            control: self.control(),
            recording: self.recorder.recording(),
            agent_action: self.activity.last(),
            approvals: self.approvals.pending(crate::record::now_ms()),
            handoffs: self.handoffs.waiting(),
            tasks: self.tasks.open(),
        }
    }

    pub async fn reset(&self, size: Option<Resolution>, wait: Duration) -> ResetOutcome {
        let _guard = self.restart_lock.lock().await;
        if let Some(res) = size {
            info!("resizing desktop to {res}");
            let live = self.desktop.resize(res).await;
            *self.resolution.lock().unwrap() = res;
            self.size_changed_count.fetch_add(1, Ordering::SeqCst);
            match live {
                Ok(()) => self.notify(),
                Err(e) => {
                    warn!("live resize failed, restarting the desktop instead: {e:#}");
                    self.restart(res).await;
                }
            }
        } else {
            self.restart(self.resolution()).await;
        }
        let deadline = tokio::time::Instant::now() + wait;
        loop {
            if self.refresh_health() {
                return ResetOutcome::Ready;
            }
            if tokio::time::Instant::now() >= deadline {
                return ResetOutcome::NotReady;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    async fn restart(&self, res: Resolution) {
        info!("restarting desktop at {res}");
        self.desktop.restart(res).await;
        self.health.store(false, Ordering::SeqCst);
        self.notify();
    }

    pub fn reset_size_count(&self) {
        self.size_changed_count.store(0, Ordering::SeqCst);
        self.notify();
    }

    pub fn resolution(&self) -> Resolution {
        *self.resolution.lock().unwrap()
    }

    /// Who controls the desktop; `None` in `MODE=person`.
    pub fn control(&self) -> Option<By> {
        self.control.as_ref().map(Control::by)
    }

    /// Take over (`person`) or hand back (`agent`). False in `MODE=person`,
    /// which has no control state.
    /// What a strict take over stops follows this: `true` while the person
    /// has taken over. `None` when nothing is stopped for a take over:
    /// `MODE=person` or `TAKE_OVER_STRICT=false`.
    pub fn strict_take_over(&self) -> Option<tokio::sync::watch::Receiver<bool>> {
        self.control
            .as_ref()
            .filter(|_| self.cfg.take_over_strict)
            .map(Control::watch)
    }

    /// Keep a screenshot an agent is shown as an observation, with the
    /// windows now; returns its id. Blocks.
    pub fn observed(&self, thumb: &crate::settle::Thumb) -> String {
        let windows = self.agent.windows().ok();
        self.observations.record(thumb.clone(), windows.as_ref())
    }

    /// Refuse input aimed at a screen that changed since the agent saw it:
    /// the observation `id` names, or the latest.
    pub async fn check_input(
        &self,
        id: Option<&str>,
        actions: &[crate::agent::Action],
    ) -> Result<(), crate::observe::Stale> {
        self.check_screen(self.cfg.observation_check, id, actions)
            .await
    }

    /// Refuse approved input when the screen changed since vncd asked,
    /// whatever `OBSERVATION_CHECK` says.
    pub async fn check_approved(
        &self,
        id: &str,
        actions: &[crate::agent::Action],
    ) -> Result<(), crate::observe::Stale> {
        self.check_screen(crate::observe::Check::Strict, Some(id), actions)
            .await
    }

    /// Take an observation now, for an approval to bind.
    pub async fn observe_now(self: &Arc<Self>) -> Option<String> {
        let me = self.clone();
        tokio::task::spawn_blocking(move || {
            let s = me.agent.screenshot(crate::agent::Bounds::default()).ok()?;
            Some(me.observed(&s.thumb))
        })
        .await
        .ok()
        .flatten()
    }

    async fn check_screen(
        &self,
        check: crate::observe::Check,
        id: Option<&str>,
        actions: &[crate::agent::Action],
    ) -> Result<(), crate::observe::Stale> {
        let Some(obs) = self.observations.bound(check, id, actions)? else {
            return Ok(());
        };
        let oid = Some(obs.id.clone());
        let agent = self.agent.clone();
        let actions = actions.to_vec();
        let checked = tokio::task::spawn_blocking(move || {
            crate::observe::preflight(agent.as_ref(), &obs, &actions)
        })
        .await;
        match checked {
            Ok(Ok(r)) => r,
            Ok(Err(e)) => Err(crate::observe::Stale {
                observation_id: oid,
                reason: format!("cannot read the screen: {e:#}"),
            }),
            Err(e) => Err(crate::observe::Stale {
                observation_id: None,
                reason: format!("cannot read the screen: {e}"),
            }),
        }
    }

    pub fn set_control(&self, by: By) -> bool {
        let Some(c) = &self.control else {
            return false;
        };
        if c.set(by) {
            info!("the desktop is now controlled by the {}", by.as_str());
            self.observations.invalidate();
            self.snapshots.invalidate();
            if by == By::Agent {
                self.handoffs.handed_back();
            }
            self.notify();
        }
        true
    }
}

impl crate::mcp::InputGate for AppState {
    fn taken_over(&self) -> bool {
        self.control.as_ref().is_some_and(Control::taken_over)
    }

    fn acted(&self, actions: &[Action]) {
        if self.activity.record(actions) {
            self.notify();
        }
    }

    fn did(&self, text: String) {
        self.activity.note(text);
        self.notify();
    }
}

/// Recompute health once a second for the long-polling clients.
pub fn spawn_health_monitor(state: Arc<AppState>) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(1));
        loop {
            tick.tick().await;
            state.health_tick().await;
        }
    });
}
