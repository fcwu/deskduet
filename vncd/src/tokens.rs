//! Agent tokens: keys for agents that open only part of the agent API,
//! can expire, and can be revoked, instead of the web password, which
//! opens everything.
//!
//! A token reads `ddt_<id>_<secret>`. Only an MD5 of the 32 random bytes
//! of the secret is kept, in `tokens.json` under `VNCD_STATE_DIR`; the
//! token itself is shown once, when it is made.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use base64::Engine;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use tokio::sync::watch;
use tracing::warn;

use crate::auth::SessionEnd;

pub const PREFIX: &str = "ddt_";
pub const FILE: &str = "tokens.json";
pub const MAX_TOKENS: usize = 100;
pub const MAX_LABEL: usize = 80;

/// What a token opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Scope {
    /// Screenshots, the window list, `wait`, the journal.
    #[serde(rename = "desktop:observe")]
    DesktopObserve,
    /// Pointer and keyboard input, resolving journal actions.
    #[serde(rename = "desktop:act")]
    DesktopAct,
    /// Browser snapshots.
    #[serde(rename = "browser:observe")]
    BrowserObserve,
    /// Clicks and fills on browser snapshot refs.
    #[serde(rename = "browser:act")]
    BrowserAct,
    /// Tasks in named browser profiles, which keep their sign-ins.
    #[serde(rename = "browser:profiles")]
    BrowserProfiles,
    /// The Browser API: all of Chromium over CDP, its cookies included.
    #[serde(rename = "browser:cdp")]
    BrowserCdp,
    /// `exec`: anything the desktop user can do.
    #[serde(rename = "exec")]
    Exec,
    #[serde(rename = "file:read")]
    FileRead,
    #[serde(rename = "file:write")]
    FileWrite,
    #[serde(rename = "clipboard:read")]
    ClipboardRead,
    #[serde(rename = "clipboard:write")]
    ClipboardWrite,
}

impl Scope {
    pub const ALL: [Scope; 11] = [
        Scope::DesktopObserve,
        Scope::DesktopAct,
        Scope::BrowserObserve,
        Scope::BrowserAct,
        Scope::BrowserProfiles,
        Scope::BrowserCdp,
        Scope::Exec,
        Scope::FileRead,
        Scope::FileWrite,
        Scope::ClipboardRead,
        Scope::ClipboardWrite,
    ];

    pub fn name(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default()
    }

    /// The scope an MCP tool needs; `None` for an unknown tool.
    pub fn for_tool(name: &str) -> Option<Scope> {
        Some(match name {
            "screenshot" | "list_windows" | "wait" | "actions" => Scope::DesktopObserve,
            "click" | "move" | "drag" | "scroll" | "key" | "type" | "resolve_action" => {
                Scope::DesktopAct
            }
            "browser_snapshot" | "browser_wait" => Scope::BrowserObserve,
            "browser_click_ref" | "browser_fill_ref" | "browser_run" | "browser_task_start"
            | "browser_task_stop" => Scope::BrowserAct,
            "exec" => Scope::Exec,
            "read_file" => Scope::FileRead,
            "write_file" => Scope::FileWrite,
            "clipboard_get" => Scope::ClipboardRead,
            "clipboard_set" => Scope::ClipboardWrite,
            _ => return None,
        })
    }
}

/// Who a request comes from: the person, with the web password or a
/// session, may do everything; an agent token only its scopes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Grant {
    Person,
    Token {
        id: String,
        label: String,
        scopes: BTreeSet<Scope>,
    },
}

impl Grant {
    pub fn allows(&self, scope: Scope) -> bool {
        match self {
            Grant::Person => true,
            Grant::Token { scopes, .. } => scopes.contains(&scope),
        }
    }

    /// The token's label, for logs.
    pub fn label(&self) -> Option<&str> {
        match self {
            Grant::Person => None,
            Grant::Token { label, .. } => Some(label),
        }
    }
}

/// A token as kept and listed; the secret is only its hash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Token {
    pub id: String,
    pub label: String,
    pub scopes: BTreeSet<Scope>,
    pub created_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub expires_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub last_used_ms: Option<u64>,
    #[serde(skip_serializing, default)]
    secret_md5: String,
}

struct Live {
    token: Token,
    /// Set when the token is revoked or expires: its WebSockets close.
    ended: watch::Sender<bool>,
}

pub struct Tokens {
    live: Mutex<Vec<Live>>,
    path: Option<PathBuf>,
}

fn md5_hex(b: &[u8]) -> String {
    use md5::Digest;
    md5::Md5::digest(b)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn random(n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("no random numbers");
    b
}

impl Tokens {
    #[cfg(test)]
    pub fn memory() -> Self {
        Self {
            live: Mutex::default(),
            path: None,
        }
    }

    /// The tokens kept in `dir`.
    pub fn open(dir: &Path) -> Self {
        let path = dir.join(FILE);
        let kept: Vec<Token> = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str::<Vec<KeptToken>>(&t).ok())
            .map(|v| v.into_iter().map(Token::from).collect())
            .unwrap_or_default();
        Self {
            live: Mutex::new(
                kept.into_iter()
                    .map(|token| Live {
                        token,
                        ended: watch::Sender::new(false),
                    })
                    .collect(),
            ),
            path: Some(path),
        }
    }

    fn save(&self, live: &[Live]) {
        let Some(path) = &self.path else { return };
        let kept: Vec<KeptToken> = live.iter().map(|l| KeptToken::from(&l.token)).collect();
        let done = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| {
                let tmp = path.with_extension("tmp");
                {
                    use std::io::Write;
                    use std::os::unix::fs::OpenOptionsExt;
                    let mut f = std::fs::OpenOptions::new()
                        .write(true)
                        .create(true)
                        .truncate(true)
                        .mode(0o600)
                        .open(&tmp)?;
                    f.write_all(
                        serde_json::to_string_pretty(&kept)
                            .unwrap_or_default()
                            .as_bytes(),
                    )?;
                    f.sync_all()?;
                }
                std::fs::rename(&tmp, path)
            });
        if let Err(e) = done {
            warn!("agent tokens {}: {e}", path.display());
        }
    }

    /// Make a token; returns it with the secret, which is not kept.
    pub fn create(
        &self,
        label: &str,
        scopes: BTreeSet<Scope>,
        expires_ms: Option<u64>,
        now_ms: u64,
    ) -> Result<(Token, String), String> {
        let label = label.trim();
        if label.is_empty() || label.chars().count() > MAX_LABEL {
            return Err(format!("label must have 1 to {MAX_LABEL} characters"));
        }
        if scopes.is_empty() {
            return Err("a token needs at least one scope".into());
        }
        let mut live = self.live.lock().unwrap();
        if live.len() >= MAX_TOKENS {
            return Err(format!(
                "there are already {MAX_TOKENS} tokens; revoke one first"
            ));
        }
        let id: String = random(4).iter().map(|b| format!("{b:02x}")).collect();
        let secret = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(random(32));
        let token = Token {
            id: id.clone(),
            label: label.to_string(),
            scopes,
            created_ms: now_ms,
            expires_ms,
            last_used_ms: None,
            secret_md5: md5_hex(secret.as_bytes()),
        };
        live.push(Live {
            token: token.clone(),
            ended: watch::Sender::new(false),
        });
        self.save(&live);
        Ok((token, format!("{PREFIX}{id}_{secret}")))
    }

    pub fn list(&self) -> Vec<Token> {
        self.live
            .lock()
            .unwrap()
            .iter()
            .map(|l| l.token.clone())
            .collect()
    }

    /// Revoke a token; its open connections close. False when unknown.
    pub fn revoke(&self, id: &str) -> bool {
        let mut live = self.live.lock().unwrap();
        let Some(i) = live.iter().position(|l| l.token.id == id) else {
            return false;
        };
        let gone = live.remove(i);
        gone.ended.send_replace(true);
        self.save(&live);
        true
    }

    /// The grant of a presented token, and what ends with it. `None` for
    /// a token that is unknown, wrong or expired.
    pub fn check(&self, presented: &str, now_ms: u64) -> Option<(Grant, SessionEnd)> {
        let rest = presented.strip_prefix(PREFIX)?;
        let (id, secret) = rest.split_once('_')?;
        let mut live = self.live.lock().unwrap();
        let l = live.iter_mut().find(|l| l.token.id == id)?;
        let right: bool = md5_hex(secret.as_bytes())
            .as_bytes()
            .ct_eq(l.token.secret_md5.as_bytes())
            .into();
        if !right || l.token.expires_ms.is_some_and(|e| now_ms >= e) {
            return None;
        }
        l.token.last_used_ms = Some(now_ms);
        Some((
            Grant::Token {
                id: l.token.id.clone(),
                label: l.token.label.clone(),
                scopes: l.token.scopes.clone(),
            },
            SessionEnd::from_receiver(l.ended.subscribe()),
        ))
    }

    /// End the connections of expired tokens and drop them.
    pub fn sweep(&self, now_ms: u64) {
        let mut live = self.live.lock().unwrap();
        let before = live.len();
        live.retain(|l| {
            let expired = l.token.expires_ms.is_some_and(|e| now_ms >= e);
            if expired {
                l.ended.send_replace(true);
            }
            !expired
        });
        if live.len() != before {
            self.save(&live);
        }
    }

    /// Whether a presented secret looks like a token rather than the web
    /// password.
    pub fn looks_like(presented: &[u8]) -> bool {
        presented.starts_with(PREFIX.as_bytes())
    }
}

/// A token as written to the file, with its hash.
#[derive(Serialize, Deserialize)]
struct KeptToken {
    id: String,
    label: String,
    scopes: BTreeSet<Scope>,
    created_ms: u64,
    #[serde(default)]
    expires_ms: Option<u64>,
    secret_md5: String,
}

impl From<&Token> for KeptToken {
    fn from(t: &Token) -> Self {
        Self {
            id: t.id.clone(),
            label: t.label.clone(),
            scopes: t.scopes.clone(),
            created_ms: t.created_ms,
            expires_ms: t.expires_ms,
            secret_md5: t.secret_md5.clone(),
        }
    }
}

impl From<KeptToken> for Token {
    fn from(k: KeptToken) -> Self {
        Self {
            id: k.id,
            label: k.label,
            scopes: k.scopes,
            created_ms: k.created_ms,
            expires_ms: k.expires_ms,
            last_used_ms: None,
            secret_md5: k.secret_md5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scopes(s: &[Scope]) -> BTreeSet<Scope> {
        s.iter().copied().collect()
    }

    #[test]
    fn tools_need_scopes() {
        assert_eq!(Scope::for_tool("click"), Some(Scope::DesktopAct));
        assert_eq!(Scope::for_tool("screenshot"), Some(Scope::DesktopObserve));
        assert_eq!(Scope::for_tool("exec"), Some(Scope::Exec));
        assert_eq!(Scope::for_tool("clipboard_get"), Some(Scope::ClipboardRead));
        assert_eq!(Scope::for_tool("nope"), None);
        assert_eq!(Scope::BrowserCdp.name(), "browser:cdp");
        let s: Scope = serde_json::from_str("\"file:write\"").unwrap();
        assert_eq!(s, Scope::FileWrite);
    }

    #[test]
    fn create_check_and_revoke() {
        let t = Tokens::memory();
        let (tok, secret) = t
            .create("ci bot", scopes(&[Scope::DesktopObserve]), None, 1)
            .unwrap();
        assert!(secret.starts_with("ddt_"));
        assert!(Tokens::looks_like(secret.as_bytes()));
        let (grant, end) = t.check(&secret, 2).unwrap();
        assert!(grant.allows(Scope::DesktopObserve));
        assert!(!grant.allows(Scope::DesktopAct));
        assert!(!grant.allows(Scope::BrowserCdp));
        assert_eq!(grant.label(), Some("ci bot"));
        assert_eq!(t.list()[0].last_used_ms, Some(2));
        // A wrong secret with the right id fails.
        let wrong = format!("ddt_{}_{}", tok.id, "x".repeat(43));
        assert!(t.check(&wrong, 2).is_none());
        assert!(t.check("ddt_nope", 2).is_none());
        assert!(t.revoke(&tok.id));
        assert!(t.check(&secret, 3).is_none());
        assert!(!t.revoke(&tok.id));
        // Its connections end.
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
            tokio::time::timeout(std::time::Duration::from_secs(1), end.wait())
                .await
                .expect("ended");
        });
    }

    #[test]
    fn expiry() {
        let t = Tokens::memory();
        let (_, secret) = t
            .create("short", scopes(&[Scope::DesktopAct]), Some(100), 1)
            .unwrap();
        assert!(t.check(&secret, 99).is_some());
        assert!(t.check(&secret, 100).is_none());
        t.sweep(100);
        assert!(t.list().is_empty());
    }

    #[test]
    fn refusals() {
        let t = Tokens::memory();
        assert!(t.create(" ", scopes(&[Scope::Exec]), None, 1).is_err());
        assert!(t.create("x", BTreeSet::new(), None, 1).is_err());
        assert!(
            t.create(&"y".repeat(81), scopes(&[Scope::Exec]), None, 1)
                .is_err()
        );
    }

    #[test]
    fn kept_across_restarts_without_the_secret() {
        let dir = tempfile::tempdir().unwrap();
        let t = Tokens::open(dir.path());
        let (tok, secret) = t
            .create("kept", scopes(&[Scope::FileRead]), None, 1)
            .unwrap();
        let file = std::fs::read_to_string(dir.path().join(FILE)).unwrap();
        // The secret may itself hold underscores.
        let raw = secret.strip_prefix(&format!("ddt_{}_", tok.id)).unwrap();
        assert!(!file.contains(raw), "secret not on disk");
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(dir.path().join(FILE))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        drop(t);
        let t = Tokens::open(dir.path());
        assert_eq!(t.list()[0].id, tok.id);
        assert!(t.check(&secret, 2).is_some());
        // The listing does not carry the hash.
        let listed = serde_json::to_string(&t.list()).unwrap();
        assert!(!listed.contains("secret"), "{listed}");
    }
}
