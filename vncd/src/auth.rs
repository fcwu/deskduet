//! The web password: sessions for browsers, the password itself for
//! scripts, and a per-address limit on wrong guesses.
//!
//! Sessions live only in memory, so a restart logs everybody out.

use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine;
use subtle::ConstantTimeEq;
use tokio::sync::watch;
use tokio::time::Instant;

pub const SESSION_COOKIE: &str = "deskduet_session";
pub const SESSION_IDLE: Duration = Duration::from_secs(7 * 24 * 3600);
const MAX_SESSIONS: usize = 10_000;
/// A wrong password is answered no sooner than this after it arrived.
pub const FAILURE_DELAY: Duration = Duration::from_secs(1);
pub const FAILURE_WINDOW: Duration = Duration::from_secs(15 * 60);
pub const FAILURE_LIMIT: usize = 10;

struct Session {
    last_used: Instant,
    ended: watch::Sender<bool>,
}

/// Resolves when the session it came from ends; never for requests that
/// carried the password itself.
#[derive(Clone)]
pub struct SessionEnd(Option<watch::Receiver<bool>>);

impl SessionEnd {
    pub fn never() -> Self {
        Self(None)
    }

    /// Ends once `rx` reads `true`.
    pub fn from_receiver(rx: watch::Receiver<bool>) -> Self {
        Self(Some(rx))
    }

    pub async fn wait(mut self) {
        match &mut self.0 {
            Some(rx) => {
                let _ = rx.wait_for(|ended| *ended).await;
            }
            None => std::future::pending().await,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Guess {
    Right,
    Wrong,
    /// Too many wrong guesses from this address; not checked.
    Blocked,
}

pub struct Auth {
    password: Vec<u8>,
    sessions: Mutex<HashMap<String, Session>>,
    failures: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
    /// `COOKIE_NAME`, used instead of the name from the port.
    cookie_name: Option<String>,
}

impl Auth {
    #[cfg(test)]
    pub fn new(password: &str) -> Arc<Self> {
        Self::with_cookie_name(password, None)
    }

    pub fn with_cookie_name(password: &str, cookie_name: Option<String>) -> Arc<Self> {
        Arc::new(Self {
            password: password.as_bytes().to_vec(),
            sessions: Mutex::default(),
            failures: Mutex::default(),
            cookie_name,
        })
    }

    /// The session cookie's name for a request with this `Host` header.
    /// Browsers share cookies between the ports of a host name, so each
    /// port gets its own name, or `COOKIE_NAME` when set.
    pub fn cookie_name(&self, host: Option<&str>) -> String {
        if let Some(n) = &self.cookie_name {
            return n.clone();
        }
        let port = host
            .and_then(|h| h.parse::<axum::http::uri::Authority>().ok())
            .and_then(|a| a.port_u16());
        match port {
            Some(p) => format!("{SESSION_COOKIE}_{p}"),
            None => SESSION_COOKIE.into(),
        }
    }

    fn matches(&self, guess: &[u8]) -> bool {
        guess.len() == self.password.len() && bool::from(guess.ct_eq(&self.password))
    }

    /// Check a password from `ip`, slowing down and then refusing an address
    /// that keeps guessing wrong.
    pub async fn guess(&self, ip: IpAddr, password: &[u8]) -> Guess {
        let start = Instant::now();
        {
            let mut f = self.failures.lock().unwrap();
            if let Some(q) = f.get_mut(&ip) {
                while q.front().is_some_and(|t| start - *t >= FAILURE_WINDOW) {
                    q.pop_front();
                }
                if q.is_empty() {
                    f.remove(&ip);
                } else if q.len() >= FAILURE_LIMIT {
                    return Guess::Blocked;
                }
            }
        }
        if self.matches(password) {
            return Guess::Right;
        }
        self.failures
            .lock()
            .unwrap()
            .entry(ip)
            .or_default()
            .push_back(start);
        tokio::time::sleep_until(start + FAILURE_DELAY).await;
        Guess::Wrong
    }

    pub fn create_session(&self) -> String {
        let mut b = [0u8; 32];
        getrandom::fill(&mut b).expect("no random numbers");
        let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b);
        let mut s = self.sessions.lock().unwrap();
        if s.len() >= MAX_SESSIONS
            && let Some(oldest) = s
                .iter()
                .min_by_key(|(_, v)| v.last_used)
                .map(|(k, _)| k.clone())
        {
            s.remove(&oldest);
        }
        s.insert(
            token.clone(),
            Session {
                last_used: Instant::now(),
                ended: watch::channel(false).0,
            },
        );
        token
    }

    /// Look up a session and renew its idle time.
    pub fn use_session(&self, token: &str) -> Option<SessionEnd> {
        let now = Instant::now();
        let mut s = self.sessions.lock().unwrap();
        let session = s.get_mut(token)?;
        if now - session.last_used >= SESSION_IDLE {
            if let Some(old) = s.remove(token) {
                let _ = old.ended.send(true);
            }
            return None;
        }
        session.last_used = now;
        Some(SessionEnd(Some(session.ended.subscribe())))
    }

    pub fn end_session(&self, token: &str) {
        if let Some(s) = self.sessions.lock().unwrap().remove(token) {
            let _ = s.ended.send(true);
        }
    }

    /// Drop idle sessions and old failures.
    pub fn sweep(&self) {
        let now = Instant::now();
        self.sessions.lock().unwrap().retain(|_, s| {
            let keep = now - s.last_used < SESSION_IDLE;
            if !keep {
                let _ = s.ended.send(true);
            }
            keep
        });
        self.failures.lock().unwrap().retain(|_, q| {
            q.retain(|t| now - *t < FAILURE_WINDOW);
            !q.is_empty()
        });
    }
}

/// The values of every cookie called `name` in a `Cookie` header; a
/// browser sends one per matching path.
pub fn session_cookies<'a>(header: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    header
        .split(';')
        .filter_map(|kv| kv.trim().split_once('='))
        .filter(move |(k, _)| *k == name)
        .map(|(_, v)| v)
}

/// A cookie name as RFC 6265 allows: an HTTP token.
pub fn is_cookie_name(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

/// The password in `Authorization: Bearer P` or `Authorization: Basic`
/// with any user name.
pub fn header_password(value: &str) -> Option<Vec<u8>> {
    let (scheme, rest) = value.split_once(' ')?;
    if scheme.eq_ignore_ascii_case("bearer") {
        return Some(rest.trim().as_bytes().to_vec());
    }
    if scheme.eq_ignore_ascii_case("basic") {
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(rest.trim())
            .ok()?;
        let i = decoded.iter().position(|b| *b == b':')?;
        return Some(decoded[i + 1..].to_vec());
    }
    None
}

/// `Set-Cookie` for a new session, or with `None` one that clears it.
pub fn set_cookie(name: &str, token: Option<&str>, path: &str, secure: bool) -> String {
    let (value, age) = match token {
        Some(t) => (t, SESSION_IDLE.as_secs()),
        None => ("", 0),
    };
    let secure = if secure { "; Secure" } else { "" };
    format!("{name}={value}; Path={path}; Max-Age={age}; HttpOnly; SameSite=Strict{secure}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const IP: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(10, 0, 0, 1));
    const OTHER: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(10, 0, 0, 2));

    #[tokio::test(start_paused = true)]
    async fn wrong_guesses_are_slow_then_blocked() {
        let a = Auth::new("secret");
        let t = Instant::now();
        assert_eq!(a.guess(IP, b"secret").await, Guess::Right);
        assert_eq!(Instant::now(), t);
        for _ in 0..FAILURE_LIMIT {
            let t = Instant::now();
            assert_eq!(a.guess(IP, b"nope").await, Guess::Wrong);
            assert!(Instant::now() - t >= FAILURE_DELAY);
        }
        assert_eq!(a.guess(IP, b"secret").await, Guess::Blocked);
        // Another address is not affected.
        assert_eq!(a.guess(OTHER, b"secret").await, Guess::Right);
        // The block ends 15 minutes after the first of the ten.
        tokio::time::advance(FAILURE_WINDOW - Duration::from_secs(10)).await;
        assert_eq!(a.guess(IP, b"secret").await, Guess::Right);
    }

    #[test]
    fn full_length_compare() {
        let a = Auth::new("secret");
        assert!(a.matches(b"secret"));
        assert!(!a.matches(b"secre"));
        assert!(!a.matches(b"secretX"));
    }

    #[tokio::test(start_paused = true)]
    async fn sessions_expire_when_idle() {
        let a = Auth::new("pw");
        let t = a.create_session();
        assert!(t.len() >= 43);
        assert!(a.use_session(&t).is_some());
        tokio::time::advance(SESSION_IDLE - Duration::from_secs(1)).await;
        // Use renews the idle time.
        assert!(a.use_session(&t).is_some());
        tokio::time::advance(SESSION_IDLE - Duration::from_secs(1)).await;
        assert!(a.use_session(&t).is_some());
        tokio::time::advance(SESSION_IDLE).await;
        assert!(a.use_session(&t).is_none());
        assert!(a.use_session("nope").is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn ending_a_session_signals_its_connections() {
        let a = Auth::new("pw");
        let t = a.create_session();
        let end = a.use_session(&t).unwrap();
        let waiter = tokio::spawn(end.wait());
        tokio::task::yield_now().await;
        assert!(!waiter.is_finished());
        a.end_session(&t);
        waiter.await.unwrap();
        assert!(a.use_session(&t).is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn sweep_drops_idle_sessions() {
        let a = Auth::new("pw");
        let t = a.create_session();
        tokio::time::advance(SESSION_IDLE).await;
        a.sweep();
        assert!(a.sessions.lock().unwrap().is_empty());
        assert!(a.use_session(&t).is_none());
    }

    #[test]
    fn parsing() {
        let all = |h, n| session_cookies(h, n).collect::<Vec<_>>();
        assert_eq!(
            all("a=1; deskduet_session=tok; b=2", SESSION_COOKIE),
            ["tok"]
        );
        assert!(all("a=1", SESSION_COOKIE).is_empty());
        // One per path, and other instances' cookies ignored.
        assert_eq!(
            all(
                "deskduet_session=a; deskduet_session_6081=b; deskduet_session=c",
                SESSION_COOKIE
            ),
            ["a", "c"]
        );
        assert_eq!(
            all(
                "deskduet_session=a; deskduet_session_6081=b",
                "deskduet_session_6081"
            ),
            ["b"]
        );
        assert_eq!(header_password("Bearer s3"), Some(b"s3".to_vec()));
        assert_eq!(header_password("bearer s3"), Some(b"s3".to_vec()));
        // dXNlcjpwOnc= is "user:p:w"
        assert_eq!(header_password("Basic dXNlcjpwOnc="), Some(b"p:w".to_vec()));
        assert_eq!(header_password("Digest x"), None);
    }

    #[test]
    fn cookies() {
        assert_eq!(
            set_cookie(SESSION_COOKIE, Some("t"), "/desk/", true),
            "deskduet_session=t; Path=/desk/; Max-Age=604800; HttpOnly; SameSite=Strict; Secure"
        );
        assert_eq!(
            set_cookie(SESSION_COOKIE, None, "/", false),
            "deskduet_session=; Path=/; Max-Age=0; HttpOnly; SameSite=Strict"
        );
        assert_eq!(
            set_cookie("deskduet_session_6081", None, "/", false),
            "deskduet_session_6081=; Path=/; Max-Age=0; HttpOnly; SameSite=Strict"
        );
    }

    #[test]
    fn cookie_names() {
        let name = |h| Auth::new("pw").cookie_name(h);
        assert_eq!(name(Some("localhost:6081")), "deskduet_session_6081");
        assert_eq!(name(Some("127.0.0.1:16082")), "deskduet_session_16082");
        assert_eq!(name(Some("[::1]:16083")), "deskduet_session_16083");
        // No port: 80 or 443, the name before #373.
        assert_eq!(name(Some("localhost")), "deskduet_session");
        assert_eq!(name(Some("[::1]")), "deskduet_session");
        assert_eq!(name(None), "deskduet_session");
        assert_eq!(name(Some("bad host:x")), "deskduet_session");
        let fixed = Auth::with_cookie_name("pw", Some("desk_alice".into()));
        assert_eq!(fixed.cookie_name(Some("localhost:6081")), "desk_alice");
        assert_eq!(fixed.cookie_name(None), "desk_alice");
    }

    #[test]
    fn cookie_name_syntax() {
        for ok in ["deskduet", "desk_alice", "a-1.b", "x!#$%&'*+^`|~"] {
            assert!(is_cookie_name(ok), "{ok}");
        }
        for bad in ["", "a b", "a;b", "a=b", "a,b", "\"a\"", "d\u{e9}sk", "a\tb"] {
            assert!(!is_cookie_name(bad), "{bad}");
        }
    }
}
