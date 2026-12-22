//! Native browser snapshots: Chromium's accessibility tree as text with
//! refs, and clicks and fills aimed at those refs.
//!
//! vncd talks to Chromium over DevTools on `CDP_PORT`, one connection per
//! call. A snapshot covers the page, its same-process frames and its
//! out-of-process frames (OOPIFs), with closed shadow roots and portals,
//! which the accessibility tree already holds. Password fields show no
//! value.
//!
//! Refs belong to a snapshot, as input belongs to an observation: they
//! act only while their snapshot is the latest of its page and control has
//! not changed hands, and only on a node whose role and name still match.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

pub const PREFIX: &str = "snap_";
const KEEP: usize = 16;
const CALL_TIMEOUT: Duration = Duration::from_secs(10);
/// Out-of-process frames attach right after auto-attach is set.
const ATTACH_WAIT: Duration = Duration::from_millis(150);
pub const MAX_CHARS: usize = 60_000;
const MAX_NAME: usize = 120;

/// Roles shown in a snapshot; other nodes only hold their children.
const ROLES: &[&str] = &[
    "button",
    "link",
    "textbox",
    "searchbox",
    "checkbox",
    "radio",
    "switch",
    "combobox",
    "listbox",
    "option",
    "menu",
    "menubar",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "tab",
    "tablist",
    "tabpanel",
    "slider",
    "spinbutton",
    "heading",
    "image",
    "img",
    "Canvas",
    "Iframe",
    "dialog",
    "alertdialog",
    "alert",
    "status",
    "navigation",
    "main",
    "form",
    "table",
    "row",
    "cell",
    "columnheader",
    "rowheader",
    "paragraph",
    "listitem",
    "treeitem",
    "progressbar",
    "Video",
    "Audio",
];

/// A DevTools connection to the browser.
struct Conn {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    next: u64,
    events: Vec<Value>,
}

impl Conn {
    async fn open(port: u16) -> Result<Self> {
        let v = crate::browser::devtools_json(port, "/json/version")
            .await
            .context("Chromium does not answer on its DevTools port; is it running?")?;
        let url = v["webSocketDebuggerUrl"]
            .as_str()
            .ok_or_else(|| anyhow!("no webSocketDebuggerUrl"))?;
        let mut cfg = tokio_tungstenite::tungstenite::protocol::WebSocketConfig::default();
        cfg.max_message_size = Some(256 << 20);
        cfg.max_frame_size = Some(256 << 20);
        let (ws, _) = tokio_tungstenite::connect_async_with_config(url, Some(cfg), false)
            .await
            .context("cannot open the DevTools WebSocket")?;
        Ok(Self {
            ws,
            next: 0,
            events: Vec::new(),
        })
    }

    async fn call(&mut self, method: &str, params: Value, session: Option<&str>) -> Result<Value> {
        self.next += 1;
        let id = self.next;
        let mut msg = json!({"id": id, "method": method, "params": params});
        if let Some(s) = session {
            msg["sessionId"] = json!(s);
        }
        self.ws.send(Message::Text(msg.to_string().into())).await?;
        let wait = async {
            while let Some(m) = self.ws.next().await {
                let Message::Text(t) = m? else { continue };
                let v: Value = serde_json::from_str(&t)?;
                if v["id"] == id {
                    if let Some(e) = v.get("error") {
                        bail!("{method}: {}", e["message"].as_str().unwrap_or("failed"));
                    }
                    return Ok(v["result"].clone());
                }
                if v.get("method").is_some() {
                    self.events.push(v);
                }
            }
            bail!("DevTools closed the connection")
        };
        tokio::time::timeout(CALL_TIMEOUT, wait)
            .await
            .map_err(|_| anyhow!("{method}: no answer from Chromium"))?
    }

    /// Read events that arrive within `d`.
    async fn drain(&mut self, d: Duration) {
        let deadline = tokio::time::Instant::now() + d;
        while let Ok(Some(Ok(Message::Text(t)))) =
            tokio::time::timeout_at(deadline, self.ws.next()).await
        {
            if let Ok(v) = serde_json::from_str::<Value>(&t)
                && v.get("method").is_some()
            {
                self.events.push(v);
            }
        }
    }

    async fn attach(&mut self, target: &str) -> Result<String> {
        let r = self
            .call(
                "Target.attachToTarget",
                json!({"targetId": target, "flatten": true}),
                None,
            )
            .await?;
        r["sessionId"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| anyhow!("no session for {target}"))
    }
}

/// A page tab, as `/json` lists it, most recently used first.
#[derive(Debug, Clone)]
pub struct Page {
    pub id: String,
    pub title: String,
    pub url: String,
}

pub async fn pages(port: u16) -> Result<Vec<Page>> {
    let list = crate::browser::devtools_json(port, "/json")
        .await
        .context("Chromium does not answer on its DevTools port; is it running?")?;
    Ok(list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| t["type"] == "page")
        .filter(|t| {
            let u = t["url"].as_str().unwrap_or("");
            !u.starts_with("chrome://") && !u.starts_with("devtools://")
        })
        .map(|t| Page {
            id: t["id"].as_str().unwrap_or("").to_string(),
            title: t["title"].as_str().unwrap_or("").to_string(),
            url: t["url"].as_str().unwrap_or("").to_string(),
        })
        .collect())
}

/// Open a blank tab.
pub async fn open_tab(port: u16) -> Result<Page> {
    let mut c = Conn::open(port).await?;
    let r = c
        .call("Target.createTarget", json!({"url": "about:blank"}), None)
        .await?;
    let id = r["targetId"]
        .as_str()
        .ok_or_else(|| anyhow!("Chromium opened no tab"))?;
    Ok(Page {
        id: id.to_string(),
        title: String::new(),
        url: "about:blank".into(),
    })
}

/// What a ref points at.
#[derive(Debug, Clone, PartialEq)]
pub struct Ref {
    /// The target whose DOM holds the node: the page or an OOPIF.
    pub target: String,
    pub backend: i64,
    pub role: String,
    pub name: String,
}

/// An out-of-process frame: its target, and the `<iframe>` that holds it
/// in its parent target.
#[derive(Debug, Clone)]
struct Oopif {
    parent: String,
    owner: i64,
}

#[derive(Debug)]
pub struct Snap {
    pub id: String,
    pub page: String,
    epoch: u64,
    refs: HashMap<String, Ref>,
    oopifs: HashMap<String, Oopif>,
}

#[derive(Default)]
struct Inner {
    next: u64,
    epoch: u64,
    latest: HashMap<String, String>,
    kept: VecDeque<std::sync::Arc<Snap>>,
}

#[derive(Default)]
pub struct Snapshots(Mutex<Inner>);

impl Snapshots {
    fn keep(
        &self,
        page: String,
        refs: HashMap<String, Ref>,
        oopifs: HashMap<String, Oopif>,
    ) -> String {
        let mut inner = self.0.lock().unwrap();
        inner.next += 1;
        let id = format!("{PREFIX}{}", inner.next);
        let snap = std::sync::Arc::new(Snap {
            id: id.clone(),
            page: page.clone(),
            epoch: inner.epoch,
            refs,
            oopifs,
        });
        inner.latest.insert(page, id.clone());
        inner.kept.push_back(snap);
        while inner.kept.len() > KEEP {
            inner.kept.pop_front();
        }
        id
    }

    /// Refs of `snap` whose role is `role`, when given, and whose name is
    /// `name`, ignoring case; names that contain it when none is equal.
    pub fn matching(&self, snap: &str, role: Option<&str>, name: &str) -> Vec<(String, Ref)> {
        let inner = self.0.lock().unwrap();
        let Some(s) = inner.kept.iter().find(|s| s.id == snap) else {
            return vec![];
        };
        let name = name.to_lowercase();
        let of_role: Vec<(String, Ref)> = s
            .refs
            .iter()
            .filter(|(_, r)| role.is_none_or(|w| r.role.eq_ignore_ascii_case(w)))
            .map(|(k, r)| (k.clone(), r.clone()))
            .collect();
        let mut equal: Vec<_> = of_role
            .iter()
            .filter(|(_, r)| r.name.to_lowercase() == name)
            .cloned()
            .collect();
        if equal.is_empty() {
            equal = of_role
                .into_iter()
                .filter(|(_, r)| r.name.to_lowercase().contains(&name))
                .collect();
        }
        equal.sort_by_key(|(k, _)| k[1..].parse::<u64>().unwrap_or(0));
        equal
    }

    /// The control changed hands: every ref is stale.
    /// The tab of `snapshot`, or of the latest snapshot.
    pub fn page_of(&self, snapshot: Option<&str>) -> Option<String> {
        let inner = self.0.lock().unwrap();
        match snapshot {
            Some(id) => inner.kept.iter().find(|s| s.id == id),
            None => inner.kept.back(),
        }
        .map(|s| s.page.clone())
    }

    pub fn invalidate(&self) {
        self.0.lock().unwrap().epoch += 1;
    }

    /// The name of the element `r` points at, when the ref is usable.
    pub fn name_of(&self, snapshot: Option<&str>, r: &str) -> Option<String> {
        self.find(snapshot, r).ok().map(|(_, t)| t.name)
    }

    /// Keep a snapshot of page `page` with refs of (ref, role, name).
    #[cfg(test)]
    pub fn remember(&self, page: &str, refs: &[(&str, &str, &str)]) -> String {
        let refs = refs
            .iter()
            .enumerate()
            .map(|(i, (k, role, name))| {
                let r = Ref {
                    target: page.into(),
                    backend: i as i64,
                    role: (*role).into(),
                    name: (*name).into(),
                };
                ((*k).to_string(), r)
            })
            .collect();
        self.keep(page.into(), refs, HashMap::new())
    }

    /// The snapshot and target of `r`, from `snapshot` or the latest.
    fn find(&self, snapshot: Option<&str>, r: &str) -> Result<(std::sync::Arc<Snap>, Ref), String> {
        let inner = self.0.lock().unwrap();
        let snap = match snapshot {
            Some(id) => inner.kept.iter().find(|s| s.id == id).cloned(),
            None => inner.kept.back().cloned(),
        }
        .ok_or_else(|| match snapshot {
            Some(id) => format!("unknown or forgotten snapshot {id}; call browser_snapshot"),
            None => "no snapshot yet; call browser_snapshot".to_string(),
        })?;
        if snap.epoch != inner.epoch {
            return Err(format!(
                "{} was taken before the control changed hands; call browser_snapshot",
                snap.id
            ));
        }
        if inner.latest.get(&snap.page) != Some(&snap.id) {
            return Err(format!(
                "{} is not the latest snapshot of its page; use refs from the latest",
                snap.id
            ));
        }
        let target = snap
            .refs
            .get(r)
            .cloned()
            .ok_or_else(|| format!("no ref {r} in {}", snap.id))?;
        Ok((snap, target))
    }
}

fn cut(s: &str) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > MAX_NAME {
        s.chars().take(MAX_NAME).collect::<String>() + "…"
    } else {
        s
    }
}

fn prop<'a>(n: &'a Value, name: &str) -> Option<&'a Value> {
    n["properties"]
        .as_array()?
        .iter()
        .find(|p| p["name"] == name)
        .map(|p| &p["value"]["value"])
}

/// Render an accessibility tree. `refs` gains a ref per line; `frames`
/// maps an `<iframe>`'s backend node to the lines of its document.
fn render(
    nodes: &[Value],
    target: &str,
    refs: &mut HashMap<String, Ref>,
    frames: &mut HashMap<i64, Vec<(usize, String)>>,
    out: &mut Vec<(usize, String)>,
    base: usize,
) {
    let by_id: HashMap<&str, &Value> = nodes
        .iter()
        .filter_map(|n| n["nodeId"].as_str().map(|id| (id, n)))
        .collect();
    let Some(root) = nodes.first() else { return };
    // Each node with the name of the closest shown element above it.
    let mut stack = vec![(root, base, std::rc::Rc::new(String::new()))];
    while let Some((n, depth, above)) = stack.pop() {
        let role = n["role"]["value"].as_str().unwrap_or("");
        let name = cut(n["name"]["value"].as_str().unwrap_or(""));
        let backend = n["backendDOMNodeId"].as_i64();
        // Text the element above does not already name.
        if role == "StaticText" {
            if n["ignored"] != true && !name.is_empty() && !above.contains(name.as_str()) {
                out.push((depth, format!("- text \"{name}\"")));
            }
            continue;
        }
        let shown = n["ignored"] != true
            && ROLES.contains(&role)
            && backend.is_some()
            && (!name.is_empty()
                || matches!(
                    role,
                    "textbox"
                        | "searchbox"
                        | "combobox"
                        | "Iframe"
                        | "checkbox"
                        | "radio"
                        | "switch"
                        | "slider"
                ));
        let mut child_depth = depth;
        let mut child_above = above;
        if shown {
            let value = n["value"]["value"].as_str().unwrap_or("");
            child_above = std::rc::Rc::new(format!("{name}\n{value}"));
            let backend = backend.unwrap_or_default();
            let r = format!("e{}", refs.len() + 1);
            let mut line = format!("- {role} \"{name}\"");
            let value = n["value"]["value"].as_str().unwrap_or("");
            // Chromium shows a password field's value as bullets.
            let masked = !value.is_empty() && value.chars().all(|c| c == '•' || c == '*');
            if prop(n, "protected") == Some(&json!(true)) || masked {
                line.push_str(" (password)");
            } else if let Some(v) = Some(value).filter(|v| !v.is_empty()) {
                line.push_str(&format!(" = \"{}\"", cut(v)));
            }
            for state in [
                "checked", "pressed", "selected", "expanded", "disabled", "focused", "required",
            ] {
                match prop(n, state) {
                    Some(Value::Bool(true)) => line.push_str(&format!(" [{state}]")),
                    Some(Value::String(s)) if s == "true" || s == "mixed" => {
                        line.push_str(&format!(" [{state}={s}]"))
                    }
                    _ => {}
                }
            }
            line.push_str(&format!(" [{r}]"));
            out.push((depth, line));
            refs.insert(
                r,
                Ref {
                    target: target.to_string(),
                    backend,
                    role: role.to_string(),
                    name,
                },
            );
            if role == "Iframe"
                && let Some(lines) = frames.remove(&backend)
            {
                out.extend(lines.into_iter().map(|(d, l)| (d + depth + 1, l)));
            }
            child_depth = depth + 1;
        }
        let children: Vec<&Value> = n["childIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| c.as_str().and_then(|c| by_id.get(c).copied()))
            .collect();
        for c in children.into_iter().rev() {
            stack.push((c, child_depth, child_above.clone()));
        }
    }
}

/// A snapshot's text and what describes it.
pub struct Taken {
    pub id: String,
    pub page: Page,
    pub text: String,
    pub refs: usize,
    pub truncated: bool,
}

/// Lines of one target's document and its frames, depth from 0.
async fn document(
    c: &mut Conn,
    session: &str,
    target: &str,
    refs: &mut HashMap<String, Ref>,
    oopifs: &mut HashMap<String, Oopif>,
) -> Result<Vec<(usize, String)>> {
    // Same-process frames: their trees, keyed by the <iframe> holding them.
    let mut frames: HashMap<i64, Vec<(usize, String)>> = HashMap::new();
    let tree = c
        .call("Page.getFrameTree", json!({}), Some(session))
        .await?;
    let mut subframes = Vec::new();
    fn collect(t: &Value, out: &mut Vec<String>) {
        for ch in t["childFrames"].as_array().into_iter().flatten() {
            if let Some(id) = ch["frame"]["id"].as_str() {
                out.push(id.to_string());
            }
            collect(ch, out);
        }
    }
    collect(&tree["frameTree"], &mut subframes);
    // Deepest first, so a frame's lines are ready when its parent renders.
    for frame in subframes.iter().rev() {
        let Ok(owner) = c
            .call(
                "DOM.getFrameOwner",
                json!({"frameId": frame}),
                Some(session),
            )
            .await
        else {
            continue;
        };
        let Some(owner) = owner["backendNodeId"].as_i64() else {
            continue;
        };
        let Ok(t) = c
            .call(
                "Accessibility.getFullAXTree",
                json!({"frameId": frame}),
                Some(session),
            )
            .await
        else {
            continue;
        };
        let mut lines = Vec::new();
        render(
            t["nodes"].as_array().map(Vec::as_slice).unwrap_or(&[]),
            target,
            refs,
            &mut frames,
            &mut lines,
            0,
        );
        frames.insert(owner, lines);
    }
    // Out-of-process frames: their own targets.
    c.events.clear();
    c.call(
        "Target.setAutoAttach",
        json!({"autoAttach": true, "waitForDebuggerOnStart": false, "flatten": true}),
        Some(session),
    )
    .await?;
    c.drain(ATTACH_WAIT).await;
    let children: Vec<(String, String)> = c
        .events
        .iter()
        .filter(|e| e["method"] == "Target.attachedToTarget" && e["sessionId"] == session)
        .filter(|e| e["params"]["targetInfo"]["type"] == "iframe")
        .filter_map(|e| {
            Some((
                e["params"]["sessionId"].as_str()?.to_string(),
                e["params"]["targetInfo"]["targetId"].as_str()?.to_string(),
            ))
        })
        .collect();
    for (child_session, child) in children {
        // An OOPIF's target id is its frame id in the parent.
        let Some(owner) = c
            .call(
                "DOM.getFrameOwner",
                json!({"frameId": child}),
                Some(session),
            )
            .await
            .ok()
            .and_then(|o| o["backendNodeId"].as_i64())
        else {
            continue;
        };
        oopifs.insert(
            child.clone(),
            Oopif {
                parent: target.to_string(),
                owner,
            },
        );
        let lines = Box::pin(document(c, &child_session, &child, refs, oopifs)).await?;
        frames.insert(owner, lines);
    }
    let t = c
        .call("Accessibility.getFullAXTree", json!({}), Some(session))
        .await?;
    let mut out = Vec::new();
    render(
        t["nodes"].as_array().map(Vec::as_slice).unwrap_or(&[]),
        target,
        refs,
        &mut frames,
        &mut out,
        0,
    );
    Ok(out)
}

/// Take a snapshot of `page`, or the most recently used tab.
pub async fn take(snaps: &Snapshots, port: u16, page: Option<&str>) -> Result<Taken> {
    let all = pages(port).await?;
    let page = match page {
        Some(id) => all
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| anyhow!("no tab {id}; call browser_snapshot without page"))?,
        None => all
            .into_iter()
            .next()
            .ok_or_else(|| anyhow!("Chromium has no open tab"))?,
    };
    let mut c = Conn::open(port).await?;
    let session = c.attach(&page.id).await?;
    let mut refs = HashMap::new();
    let mut oopifs = HashMap::new();
    let lines = document(&mut c, &session, &page.id, &mut refs, &mut oopifs).await?;
    let mut text = String::new();
    let mut truncated = false;
    for (depth, l) in lines {
        if text.len() + l.len() > MAX_CHARS {
            truncated = true;
            break;
        }
        text.push_str(&"  ".repeat(depth));
        text.push_str(&l);
        text.push('\n');
    }
    let n = refs.len();
    let id = snaps.keep(page.id.clone(), refs, oopifs);
    Ok(Taken {
        id,
        page,
        text,
        refs: n,
        truncated,
    })
}

/// Load `url` in tab `page` and wait until it has loaded, up to `wait`.
pub async fn goto(port: u16, page: &str, url: &str, wait: Duration) -> Result<String> {
    let mut c = Conn::open(port).await?;
    let s = c.attach(page).await?;
    let r = c
        .call("Page.navigate", json!({"url": url}), Some(&s))
        .await?;
    if let Some(e) = r["errorText"].as_str() {
        bail!("cannot load {url}: {e}");
    }
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        let st = c
            .call(
                "Runtime.evaluate",
                json!({"expression": "[document.readyState, location.href]", "returnByValue": true}),
                Some(&s),
            )
            .await;
        if let Ok(v) = st {
            let v = &v["result"]["value"];
            if v[0] == "complete" {
                return Ok(v[1].as_str().unwrap_or(url).to_string());
            }
        }
        if tokio::time::Instant::now() >= deadline {
            bail!("{url} did not finish loading");
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Open a tab at `url`, in a new browser context when `isolated`: the tab
/// and the context, if one was made.
pub async fn new_tab(port: u16, url: &str, isolated: bool) -> Result<(String, Option<String>)> {
    let mut c = Conn::open(port).await?;
    let context = if isolated {
        let v = c
            .call(
                "Target.createBrowserContext",
                json!({"disposeOnDetach": false}),
                None,
            )
            .await?;
        Some(
            v["browserContextId"]
                .as_str()
                .ok_or_else(|| anyhow!("Chromium made no browser context"))?
                .to_string(),
        )
    } else {
        None
    };
    let mut params = json!({"url": url});
    if let Some(ctx) = &context {
        params["browserContextId"] = json!(ctx);
    }
    let v = c.call("Target.createTarget", params, None).await?;
    let tab = v["targetId"]
        .as_str()
        .ok_or_else(|| anyhow!("Chromium opened no tab"))?
        .to_string();
    Ok((tab, context))
}

/// Close a task's tabs and throw away its browser context.
pub async fn close_tabs(port: u16, tabs: &[String], context: Option<&str>) -> Result<()> {
    let mut c = Conn::open(port).await?;
    for t in tabs {
        let _ = c
            .call("Target.closeTarget", json!({"targetId": t}), None)
            .await;
    }
    if let Some(ctx) = context {
        c.call(
            "Target.disposeBrowserContext",
            json!({"browserContextId": ctx}),
            None,
        )
        .await?;
    }
    Ok(())
}

/// Whether the page, or a same-origin frame of it, has a password field.
pub async fn has_password(port: u16, page: &str) -> bool {
    const JS: &str = "(() => { const has = (d) => { try { return !!d.querySelector('input[type=password]') || [...d.querySelectorAll('iframe')].some((f) => f.contentDocument && has(f.contentDocument)); } catch (e) { return false; } }; return has(document); })()";
    let r = async {
        let mut c = Conn::open(port).await.ok()?;
        let s = c.attach(page).await.ok()?;
        let v = c
            .call(
                "Runtime.evaluate",
                json!({"expression": JS, "returnByValue": true}),
                Some(&s),
            )
            .await
            .ok()?;
        v["result"]["value"].as_bool()
    };
    r.await == Some(true)
}

/// Wait for what an action started, such as a navigation, to load: a
/// moment, then until the document is complete, up to 10 seconds.
pub async fn settle(port: u16, page: &str) {
    tokio::time::sleep(Duration::from_millis(300)).await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while tokio::time::Instant::now() < deadline {
        let ready = async {
            let mut c = Conn::open(port).await.ok()?;
            let s = c.attach(page).await.ok()?;
            let v = c
                .call(
                    "Runtime.evaluate",
                    json!({"expression": "document.readyState", "returnByValue": true}),
                    Some(&s),
                )
                .await
                .ok()?;
            Some(v["result"]["value"] == "complete")
        };
        // Mid-navigation the page may not answer; keep waiting.
        if ready.await == Some(true) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// A ref checked against the page: its sessions and where it is.
struct Aimed {
    conn: Conn,
    page_session: String,
    session: String,
    target: Ref,
}

async fn aim(
    snaps: &Snapshots,
    port: u16,
    snapshot: Option<&str>,
    r: &str,
) -> Result<(Aimed, std::sync::Arc<Snap>)> {
    let (snap, target) = snaps.find(snapshot, r).map_err(|e| anyhow!(e))?;
    let mut conn = Conn::open(port).await?;
    let page_session = conn
        .attach(&snap.page)
        .await
        .map_err(|_| anyhow!("the tab of {} is gone; call browser_snapshot", snap.id))?;
    let session = if target.target == snap.page {
        page_session.clone()
    } else {
        conn.attach(&target.target)
            .await
            .map_err(|_| anyhow!("the frame of {r} is gone; call browser_snapshot"))?
    };
    // The node must still be there with the same role and name.
    let now = conn
        .call(
            "Accessibility.getPartialAXTree",
            json!({"backendNodeId": target.backend, "fetchRelatives": false}),
            Some(&session),
        )
        .await
        .map_err(|_| anyhow!("{r} is no longer on the page; call browser_snapshot"))?;
    let node = now["nodes"]
        .as_array()
        .and_then(|n| {
            n.iter()
                .find(|n| n["backendDOMNodeId"].as_i64() == Some(target.backend))
        })
        .cloned()
        .unwrap_or_default();
    let role = node["role"]["value"].as_str().unwrap_or("");
    let name = cut(node["name"]["value"].as_str().unwrap_or(""));
    if role != target.role || name != target.name {
        bail!(
            "{r} changed since {}: it was {} \"{}\" and is now {role} \"{name}\"; call browser_snapshot",
            snap.id,
            target.role,
            target.name
        );
    }
    Ok((
        Aimed {
            conn,
            page_session,
            session,
            target,
        },
        snap,
    ))
}

/// The centre of a node in the page's viewport, CSS pixels.
async fn centre(a: &mut Aimed, snap: &Snap) -> Result<(f64, f64)> {
    let s = a.session.clone();
    let backend = a.target.backend;
    a.conn
        .call(
            "DOM.scrollIntoViewIfNeeded",
            json!({"backendNodeId": backend}),
            Some(&s),
        )
        .await
        .ok();
    let q = a
        .conn
        .call(
            "DOM.getContentQuads",
            json!({"backendNodeId": backend}),
            Some(&s),
        )
        .await
        .map_err(|_| anyhow!("the element is not visible"))?;
    let quad: Vec<f64> = q["quads"][0]
        .as_array()
        .ok_or_else(|| anyhow!("the element has no box on screen"))?
        .iter()
        .filter_map(Value::as_f64)
        .collect();
    if quad.len() != 8 {
        bail!("the element has no box on screen");
    }
    let mut x = (quad[0] + quad[2] + quad[4] + quad[6]) / 4.0;
    let mut y = (quad[1] + quad[3] + quad[5] + quad[7]) / 4.0;
    // An OOPIF's coordinates start at its <iframe>'s content box.
    let mut frame = a.target.target.clone();
    while let Some(o) = snap.oopifs.get(&frame) {
        let parent_session = if o.parent == snap.page {
            a.page_session.clone()
        } else {
            a.conn.attach(&o.parent).await?
        };
        let b = a
            .conn
            .call(
                "DOM.getBoxModel",
                json!({"backendNodeId": o.owner}),
                Some(&parent_session),
            )
            .await?;
        x += b["model"]["content"][0].as_f64().unwrap_or(0.0);
        y += b["model"]["content"][1].as_f64().unwrap_or(0.0);
        frame = o.parent.clone();
    }
    Ok((x, y))
}

/// Click a ref with real mouse events, after checking nothing covers it.
pub async fn click(
    snaps: &Snapshots,
    port: u16,
    snapshot: Option<&str>,
    r: &str,
) -> Result<String> {
    let (mut a, snap) = aim(snaps, port, snapshot, r).await?;
    let (x, y) = centre(&mut a, &snap).await?;
    let ps = a.page_session.clone();
    if a.target.target == snap.page {
        // Hit testing takes page coordinates; the mouse, viewport ones.
        let m = a
            .conn
            .call("Page.getLayoutMetrics", json!({}), Some(&ps))
            .await?;
        let sx = m["cssVisualViewport"]["pageX"].as_f64().unwrap_or(0.0);
        let sy = m["cssVisualViewport"]["pageY"].as_f64().unwrap_or(0.0);
        let hit = a
            .conn
            .call(
                "DOM.getNodeForLocation",
                json!({"x": (x + sx).round() as i64, "y": (y + sy).round() as i64, "includeUserAgentShadowDOM": true, "ignorePointerEventsNone": true}),
                Some(&ps),
            )
            .await
            .map_err(|_| anyhow!("{r} is outside the visible page at {x:.0},{y:.0}"))?;
        let hit = hit["backendNodeId"].as_i64().unwrap_or(0);
        if hit != a.target.backend && !covers(&mut a.conn, &ps, a.target.backend, hit).await {
            let what = a
                .conn
                .call("DOM.describeNode", json!({"backendNodeId": hit}), Some(&ps))
                .await
                .ok()
                .and_then(|d| d["node"]["localName"].as_str().map(String::from))
                .unwrap_or_else(|| "another element".into());
            bail!(
                "{r} is covered by <{what}> at {x:.0},{y:.0}; close what covers it or call browser_snapshot"
            );
        }
    }
    for (kind, buttons) in [("mouseMoved", 0), ("mousePressed", 1), ("mouseReleased", 0)] {
        let mut ev = json!({"type": kind, "x": x, "y": y, "buttons": buttons});
        if kind != "mouseMoved" {
            ev["button"] = json!("left");
            ev["clickCount"] = json!(1);
        }
        a.conn
            .call("Input.dispatchMouseEvent", ev, Some(&ps))
            .await?;
    }
    Ok(format!(
        "Clicked {r} {} \"{}\" at {x:.0},{y:.0}",
        a.target.role, a.target.name
    ))
}

/// Whether the node `inner` sits inside `outer`, across shadow roots.
async fn covers(c: &mut Conn, session: &str, outer: i64, inner: i64) -> bool {
    let resolve = async |c: &mut Conn, b: i64| -> Option<String> {
        c.call(
            "DOM.resolveNode",
            json!({"backendNodeId": b}),
            Some(session),
        )
        .await
        .ok()?["object"]["objectId"]
            .as_str()
            .map(String::from)
    };
    let (Some(o), Some(i)) = (resolve(c, outer).await, resolve(c, inner).await) else {
        return false;
    };
    c.call(
        "Runtime.callFunctionOn",
        json!({
            "objectId": o,
            "functionDeclaration": "function(h){for(let n=h;n;n=n.parentNode||n.host){if(n===this)return true}return false}",
            "arguments": [{"objectId": i}],
            "returnByValue": true,
        }),
        Some(session),
    )
    .await
    .is_ok_and(|r| r["result"]["value"] == true)
}

/// Replace a field's text with `text`, as typed input.
pub async fn fill(
    snaps: &Snapshots,
    port: u16,
    snapshot: Option<&str>,
    r: &str,
    text: &str,
) -> Result<String> {
    let (mut a, _snap) = aim(snaps, port, snapshot, r).await?;
    if !matches!(
        a.target.role.as_str(),
        "textbox" | "searchbox" | "combobox" | "spinbutton"
    ) {
        bail!("{r} is a {}, not a field", a.target.role);
    }
    let s = a.session.clone();
    let backend = a.target.backend;
    a.conn
        .call("DOM.focus", json!({"backendNodeId": backend}), Some(&s))
        .await
        .map_err(|_| anyhow!("{r} cannot take focus"))?;
    let obj = a
        .conn
        .call(
            "DOM.resolveNode",
            json!({"backendNodeId": backend}),
            Some(&s),
        )
        .await?;
    if let Some(o) = obj["object"]["objectId"].as_str() {
        a.conn
            .call(
                "Runtime.callFunctionOn",
                json!({
                    "objectId": o,
                    "functionDeclaration": "function(){if(typeof this.select==='function'){this.select()}else{const r=document.createRange();r.selectNodeContents(this);const s=getSelection();s.removeAllRanges();s.addRange(r)}}",
                }),
                Some(&s),
            )
            .await?;
    }
    if text.is_empty() {
        a.conn
            .call(
                "Input.dispatchKeyEvent",
                json!({"type": "keyDown", "key": "Delete", "code": "Delete", "windowsVirtualKeyCode": 46}),
                Some(&s),
            )
            .await?;
        a.conn
            .call(
                "Input.dispatchKeyEvent",
                json!({"type": "keyUp", "key": "Delete", "code": "Delete", "windowsVirtualKeyCode": 46}),
                Some(&s),
            )
            .await?;
    } else {
        a.conn
            .call("Input.insertText", json!({"text": text}), Some(&s))
            .await?;
    }
    Ok(format!(
        "Filled {r} {} \"{}\" with {} characters",
        a.target.role,
        a.target.name,
        text.chars().count()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, role: &str, name: &str, backend: i64, children: &[&str]) -> Value {
        json!({"nodeId": id, "role": {"value": role}, "name": {"value": name},
            "backendDOMNodeId": backend, "childIds": children})
    }

    #[test]
    fn renders_roles_refs_and_frames() {
        let nodes = vec![
            node("1", "RootWebArea", "Page", 1, &["2", "3", "4", "7", "5"]),
            node("2", "button", "Go", 10, &["8"]),
            node("8", "StaticText", "Go", 16, &[]),
            node("9", "StaticText", "Saved 3 items", 17, &[]),
            node("3", "generic", "", 11, &["6", "9"]),
            json!({"nodeId": "4", "role": {"value": "textbox"}, "name": {"value": "PIN"},
                "backendDOMNodeId": 15, "value": {"value": "••••"}}),
            json!({"nodeId": "7", "role": {"value": "textbox"}, "name": {"value": "Password"},
                "backendDOMNodeId": 12, "value": {"value": "hunter2"},
                "properties": [{"name": "protected", "value": {"type": "boolean", "value": true}}]}),
            node("5", "Iframe", "", 13, &[]),
            json!({"nodeId": "6", "role": {"value": "checkbox"}, "name": {"value": "Remember"},
                "backendDOMNodeId": 14,
                "properties": [{"name": "checked", "value": {"type": "tristate", "value": "true"}}]}),
        ];
        let mut refs = HashMap::new();
        let mut frames = HashMap::new();
        frames.insert(13, vec![(0, "- button \"Inside\" [e9]".to_string())]);
        let mut out = Vec::new();
        render(&nodes, "T", &mut refs, &mut frames, &mut out, 0);
        let text: Vec<String> = out
            .iter()
            .map(|(d, l)| format!("{}{l}", "  ".repeat(*d)))
            .collect();
        assert_eq!(
            text,
            [
                "- button \"Go\" [e1]",
                "- checkbox \"Remember\" [checked=true] [e2]",
                "- text \"Saved 3 items\"",
                "- textbox \"PIN\" (password) [e3]",
                "- textbox \"Password\" (password) [e4]",
                "- Iframe \"\" [e5]",
                "  - button \"Inside\" [e9]",
            ]
        );
        assert!(!text.join("\n").contains("hunter2"));
        assert_eq!(refs["e1"].backend, 10);
        assert_eq!(refs["e3"].role, "textbox");
    }

    #[test]
    fn refs_live_with_their_snapshot() {
        let s = Snapshots::default();
        let r = Ref {
            target: "P".into(),
            backend: 5,
            role: "button".into(),
            name: "Go".into(),
        };
        let refs = HashMap::from([("e1".to_string(), r.clone())]);
        let a = s.keep("P".into(), refs.clone(), HashMap::new());
        assert_eq!(s.find(None, "e1").unwrap().1, r);
        assert!(s.find(None, "e2").is_err());
        // A newer snapshot of the page retires the old one's refs.
        let b = s.keep("P".into(), refs.clone(), HashMap::new());
        assert!(
            s.find(Some(&a), "e1")
                .unwrap_err()
                .contains("not the latest")
        );
        assert!(s.find(Some(&b), "e1").is_ok());
        // Another page's snapshot does not.
        s.keep("Q".into(), refs, HashMap::new());
        assert!(s.find(Some(&b), "e1").is_ok());
        s.invalidate();
        assert!(
            s.find(Some(&b), "e1")
                .unwrap_err()
                .contains("control changed")
        );
        assert!(s.find(Some("snap_99"), "e1").is_err());
    }
}
