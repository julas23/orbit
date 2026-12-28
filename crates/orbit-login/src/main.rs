//! Orbit-Login: the sessions of Orbit on seat0 (PLANO-CORE §7.4), a
//! small root service in the place of a display manager, as greetd is.
//!
//! At boot it opens the default user's session on its console, without a
//! password — the session starts locked (`orbit-core --locked`) and the
//! greet asks for it — as the getty's autologin did. When it ends after a
//! while (logging out, a crash) it opens again, locked; when it dies at
//! once, and nothing else is open, the service fails and the unit's
//! `OnFailure=` gives the console back to the getty.
//!
//! The greet asks it, on `orbit_login::SOCKET`, for the switch to another
//! user: `prepare` opens that user's session on a free console, behind
//! the one on screen (its services start, its core waits to be shown);
//! `switch` checks their password, shows their session (logind's
//! `Activate`) and tells its core to unlock — the core takes that only
//! from root. `station` checks the asker's own password and opens a
//! second session of theirs, on a free console, running the remote one
//! (`orbit-local-station`, pending §9); when it ends the screen goes back
//! to the locked local one. Only programs of the sessions it opened may
//! ask.
//!
//! With an encrypted `/home` (`home:`, docs/PLANO-DISTRO.md §6.4) no one's
//! session can start before it opens: while it is shut, the session at
//! boot is the greeter's (the system account `orbit-greeter`, running the
//! same command), whose greet shows the default user and sends `login`
//! with their password. That password opens the volume and mounts
//! `/home`; then their session opens, unlocked, and the greeter's ends.
//! From then on all is as without encryption: `/home` stays open until
//! the machine goes down.
//!
//! With `greeter: true` (a machine of a domain, or of many people) no one's
//! session waits at boot: the greeter's asks for a name and a password.
//! The password is checked, and the account allowed in, before anything of
//! that person is opened or made; when their session ends the greeter
//! comes back.
//!
//! Started again (an upgrade, a crash) with sessions open, it takes them
//! back as its own (`adopt.rs`) and opens nothing over them.
//!
//!   orbit-login                   the service, as root
//!   orbit-login --home-key        PAM's password stack (pam_exec): the
//!                                 new password becomes the user's keyslot
//!
//! `/etc/orbit/login.yaml`:
//!
//!   user: juliano                 opened at boot
//!   command: orbit-core --locked  run through the user's login shell
//!   vt: 1                         the default user's console
//!   greeter: false                ask for a name instead (then no `user`)
//!   station: orbit-local-station  the remote session's command
//!   home: home                    the /etc/crypttab entry of an encrypted
//!                                 /home (none: not encrypted)

mod adopt;
mod home;
mod pam;
mod worker;

use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read, Write},
    os::{
        fd::AsRawFd,
        unix::{
            fs::PermissionsExt,
            net::{UnixListener, UnixStream},
        },
    },
    path::PathBuf,
    process::{Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};

use home::Home;
use orbit_login::{DOMAIN_AWAY, GREETER, Reply, Request, SOCKET, User};
use serde::Deserialize;

const CONFIG: &str = "/etc/orbit/login.yaml";
/// A default session that lasted less than this died at start: it is not
/// opened again, or it would loop.
const RESTART_AFTER: Duration = Duration::from_secs(10);
/// How long a session may take to open.
const OPEN_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a core may take to listen once its session is shown.
const UNLOCK_TIMEOUT: Duration = Duration::from_secs(30);
/// Wrong passwords for a user that cost no wait; after them, 2, 4, 8… up
/// to 30 s, as the greet does for its own.
const FREE_TRIES: u32 = 3;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    user: String,
    command: String,
    vt: u32,
    station: String,
    home: Option<String>,
    greeter: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            user: String::new(),
            command: "orbit-core --locked".into(),
            vt: 1,
            station: "orbit-local-station".into(),
            home: None,
            greeter: false,
        }
    }
}

fn read_config() -> anyhow::Result<Config> {
    let text = std::fs::read_to_string(CONFIG).map_err(|e| anyhow::anyhow!("{CONFIG}: {e}"))?;
    serde_yaml_ng::from_str(&text).map_err(|e| anyhow::anyhow!("{CONFIG}: {e}"))
}

/// A session this service opened.
struct Session {
    uid: u32,
    vt: u32,
    /// logind's id.
    id: Option<String>,
    /// The command's pid: the core, which the login shell execs.
    core: Option<u32>,
}

struct Service {
    config: Config,
    exe: PathBuf,
    /// By the user's name, or `NAME:station` for a remote one.
    sessions: Mutex<HashMap<String, Session>>,
    /// Sessions open one at a time: each takes the next free console.
    opening: Mutex<()>,
    /// Wrong passwords per user, and the last one's time.
    failures: Mutex<HashMap<String, (u32, Instant)>>,
    /// The encrypted `/home`, if there is one.
    home: Option<Home>,
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => match serve() {
            Ok(()) => 0,
            Err(err) => {
                log::error!("{err:#}");
                1
            }
        },
        ["--session", user, vt, command] => worker::session(user, vt.parse().unwrap_or(0), command),
        ["--check", user] => worker::check(user),
        ["--home-key"] => home::home_key(read_config().ok().and_then(|c| c.home).as_deref()),
        ["-h" | "--help"] => {
            println!("Usage: orbit-login  (the service, as root; configured in {CONFIG})");
            0
        }
        _ => {
            eprintln!("orbit-login: unknown arguments: {args:?}");
            2
        }
    };
    std::process::exit(code);
}

fn serve() -> anyhow::Result<()> {
    // Safety: no arguments, no memory.
    if unsafe { libc::geteuid() } != 0 {
        anyhow::bail!("orbit-login runs as root (the service, orbit-login.service)");
    }
    let config = read_config()?;
    if !config.greeter {
        orbit_login::user(&config.user)
            .ok_or_else(|| anyhow::anyhow!("{CONFIG}: user {:?} cannot log in", config.user))?;
    }
    let home = match &config.home {
        Some(name) => {
            Some(Home::find(name).ok_or_else(|| anyhow::anyhow!("{CONFIG}: home {name:?} is not in /etc/crypttab"))?)
        }
        None => None,
    };
    if (home.is_some() || config.greeter) && orbit_login::account(GREETER).is_none() {
        anyhow::bail!("the greeter needs the account {GREETER} (orbit-login's postinst makes it)");
    }
    let service = Arc::new(Service {
        exe: std::env::current_exe()?,
        config,
        sessions: Mutex::default(),
        opening: Mutex::default(),
        failures: Mutex::default(),
        home,
    });

    let _ = std::fs::create_dir_all("/run/orbit");
    let _ = std::fs::remove_file(SOCKET);
    let listener = UnixListener::bind(SOCKET)?;
    // Anyone may connect; who asks is checked per request.
    std::fs::set_permissions(SOCKET, std::fs::Permissions::from_mode(0o666))?;

    service.adopt();
    // No one is asked to log in over a session taken back.
    if !service.greets() || service.anyone().is_none() {
        service.open_default().map_err(|e| anyhow::anyhow!(e))?;
    }
    log::info!("listening on {SOCKET}");
    // One request at a time: a check waits for PAM anyway.
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => service.handle(stream),
            Err(err) => log::warn!("accept: {err}"),
        }
    }
    Ok(())
}

/// Whether this machine is of a domain (orbit-domain, SSSD) that does not
/// answer.
fn domain_away() -> bool {
    let conf = std::fs::read_to_string("/etc/sssd/sssd.conf").unwrap_or_default();
    let Some(domain) = conf.lines().find_map(|l| l.strip_prefix("domains = ")) else {
        return false;
    };
    let status = Command::new("sssctl")
        .args(["domain-status", "--online", domain.trim()])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output();
    match status {
        Ok(out) => String::from_utf8_lossy(&out.stdout).contains("Online status: Offline"),
        Err(err) => {
            log::warn!("sssctl: {err}");
            false
        }
    }
}

impl Service {
    /// While an encrypted `/home` is shut.
    fn home_shut(&self) -> bool {
        self.home.as_ref().is_some_and(|h| !h.is_open())
    }

    /// Whether a login is asked for, with no one's session waiting.
    fn greets(&self) -> bool {
        self.config.greeter || self.home_shut()
    }

    /// Someone's session, the greeter's aside.
    fn anyone(&self) -> Option<String> {
        let sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        sessions.keys().find(|k| *k != GREETER).cloned()
    }

    /// The session of the screen at boot, on the default console: the
    /// default user's, or the greeter's.
    fn open_default(self: &Arc<Self>) -> Result<(), String> {
        let name = if self.greets() { GREETER } else { &self.config.user };
        let user = orbit_login::account(name).ok_or_else(|| format!("{name}: no such user"))?;
        self.open(&user, Some(self.config.vt))
    }

    /// Takes back the sessions an earlier run of the service left open.
    fn adopt(self: &Arc<Self>) {
        for worker in adopt::workers(&self.exe) {
            let (Some(user), Ok(handle)) = (orbit_login::account(&worker.user), worker.handle()) else {
                continue;
            };
            // Without its scope it is ending already.
            let Some(id) = worker.session_id() else { continue };
            let key = if worker.command == self.config.station {
                station_key(&user.name)
            } else {
                user.name.clone()
            };
            log::info!("{key}: session {id} on tty{}, open already", worker.vt);
            self.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(
                key.clone(),
                Session {
                    uid: user.uid,
                    vt: worker.vt,
                    id: Some(id),
                    core: worker.core(),
                },
            );
            let service = self.clone();
            std::thread::spawn(move || {
                let mut poll = libc::pollfd {
                    fd: handle.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                };
                let age = worker.age().unwrap_or_default();
                let since = Instant::now();
                // Safety: one pollfd, its descriptor open until the end.
                while unsafe { libc::poll(&mut poll, 1, -1) } < 0
                    && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
                {}
                service.ended(&key, age + since.elapsed(), "adopted");
            });
        }
    }

    /// The session on the default console, whichever it is.
    fn default_key(&self) -> Option<String> {
        let sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        sessions
            .iter()
            .find(|(_, s)| s.vt == self.config.vt)
            .map(|(k, _)| k.clone())
    }

    /// Opens `user`'s session on `vt`, or on the next free console.
    fn open(self: &Arc<Self>, user: &User, vt: Option<u32>) -> Result<(), String> {
        let command = self.config.command.clone();
        self.open_as(&user.name, user, vt, &command)
    }

    /// Opens a session of `user` running `command`, known as `key`.
    fn open_as(self: &Arc<Self>, key: &str, user: &User, vt: Option<u32>, command: &str) -> Result<(), String> {
        let _turn = self.opening.lock().unwrap_or_else(|e| e.into_inner());
        if self
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains_key(key)
        {
            return Ok(());
        }
        let vt = match vt {
            Some(vt) => vt,
            None => self.free_vt()?,
        };
        let mut child = Command::new(&self.exe)
            .args(["--session", &user.name, &vt.to_string(), command])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{}: {e}", self.exe.display()))?;
        let started = Instant::now();
        let stdout = child.stdout.take().expect("piped");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut line = String::new();
            let _ = BufReader::new(stdout).read_line(&mut line);
            let _ = tx.send(line);
        });
        let line = rx.recv_timeout(OPEN_TIMEOUT).unwrap_or_default();
        let mut words = line.split_whitespace();
        if words.next() != Some("ready") {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{}'s session did not open (the journal says why)", user.name));
        }
        let id = words.next().filter(|w| *w != "-").map(str::to_owned);
        let core = words.next().and_then(|w| w.parse().ok());
        log::info!("{key}: session {} on tty{vt}", id.as_deref().unwrap_or("?"));
        self.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(
            key.to_owned(),
            Session {
                uid: user.uid,
                vt,
                id,
                core,
            },
        );
        let service = self.clone();
        let name = key.to_owned();
        std::thread::spawn(move || {
            let status = child.wait();
            service.ended(&name, started.elapsed(), &format!("{status:?}"));
        });
        Ok(())
    }

    /// The lowest console no one holds and no session of this service
    /// was given (a core holds its console only once shown).
    fn free_vt(&self) -> Result<u32, String> {
        #[repr(C)]
        #[derive(Default)]
        struct VtStat {
            active: u16,
            signal: u16,
            state: u16,
        }
        const VT_GETSTATE: libc::c_ulong = 0x5603;
        let tty = std::fs::File::open("/dev/tty0").map_err(|e| format!("/dev/tty0: {e}"))?;
        let mut stat = VtStat::default();
        // Safety: VT_GETSTATE fills a struct vt_stat.
        if unsafe { libc::ioctl(tty.as_raw_fd(), VT_GETSTATE, &mut stat) } != 0 {
            return Err(format!("VT_GETSTATE: {}", std::io::Error::last_os_error()));
        }
        let given: Vec<u32> = self
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .map(|s| s.vt)
            .collect();
        (2..16)
            .find(|&vt| stat.state & (1 << vt) == 0 && !given.contains(&vt) && vt != self.config.vt)
            .ok_or_else(|| "no free console".to_owned())
    }

    fn ended(self: &Arc<Self>, name: &str, ran: Duration, status: &str) {
        self.sessions.lock().unwrap_or_else(|e| e.into_inner()).remove(name);
        log::info!("{name}: the session ended after {} s ({status})", ran.as_secs());
        if name == GREETER && (!self.greets() || self.anyone().is_some()) {
            // Ended by a login: the user's session is on screen.
            self.show_something();
            return;
        }
        if name == GREETER || (name == self.config.user && !self.config.greeter) {
            if ran < RESTART_AFTER {
                log::error!("{name}'s session died at start: not opened again");
                if self.sessions.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
                    // The unit's OnFailure= gives tty1 to the getty.
                    std::process::exit(1);
                }
                return;
            }
            if self.default_key().is_none()
                && let Err(err) = self.open_default()
            {
                log::error!("{err}");
            }
        }
        self.show_something();
    }

    /// After a session ended: if the screen shows none of this service's,
    /// the default user's comes back.
    fn show_something(self: &Arc<Self>) {
        let active = Command::new("loginctl")
            .args(["show-seat", "seat0", "--property=ActiveSession", "--value"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_default();
        if self
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .any(|s| s.id.as_deref() == Some(&active))
        {
            return;
        }
        if self.greets()
            && let Some(id) = self.anyone().and_then(|key| self.session_id(&key))
        {
            activate(&id);
            return;
        }
        if self.default_key().is_none()
            && let Err(err) = self.open_default()
        {
            log::error!("{err}");
            return;
        }
        if let Some(id) = self.default_key().and_then(|key| self.session_id(&key)) {
            activate(&id);
        }
    }

    fn session_id(&self, name: &str) -> Option<String> {
        self.sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(name)
            .and_then(|s| s.id.clone())
    }

    fn handle(self: &Arc<Self>, stream: UnixStream) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let reply = self.answer(&stream);
        let mut line = serde_json::to_vec(&reply).unwrap_or_default();
        line.push(b'\n');
        let mut stream = stream;
        let _ = stream.write_all(&line);
    }

    fn answer(self: &Arc<Self>, stream: &UnixStream) -> Reply {
        let Some(peer) = peer_uid(stream) else {
            return Reply::Error("who is asking?".into());
        };
        let mut line = String::new();
        if BufReader::new(stream.take(64 * 1024)).read_line(&mut line).is_err() {
            return Reply::Error("bad request".into());
        }
        let Ok(request) = serde_json::from_str::<Request>(&line) else {
            return Reply::Error("bad request".into());
        };
        if !self
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .any(|s| s.uid == peer)
        {
            log::warn!("uid {peer} asked, with no session of orbit-login");
            return Reply::Error("only the sessions of orbit-login may ask".into());
        }
        let target = match &request {
            Request::Prepare { user } | Request::Switch { user, .. } | Request::Login { user, .. } => {
                orbit_login::user(user).ok_or_else(|| format!("{user}: no such user"))
            }
            Request::Station { .. } => {
                orbit_login::user_by_uid(peer).ok_or_else(|| format!("uid {peer}: no such user"))
            }
        };
        let target = match target {
            Ok(target) => target,
            // Not told apart from a wrong password: who exists is no
            // business of whoever is at the screen.
            Err(err) if matches!(request, Request::Login { .. }) => {
                log::warn!("{err}");
                if domain_away() {
                    return Reply::Refused(DOMAIN_AWAY.into());
                }
                std::thread::sleep(Duration::from_secs(2));
                return Reply::Refused("Authentication failure".into());
            }
            Err(err) => return Reply::Error(err),
        };
        match request {
            Request::Station { password } => self.station(&target, password),
            Request::Login { password, .. } => {
                if orbit_login::account(GREETER).is_none_or(|g| g.uid != peer) {
                    return Reply::Error("only the greeter logs in".into());
                }
                self.login(&target, password)
            }
            Request::Prepare { .. } if self.home_shut() => Reply::Error("/home is shut".into()),
            Request::Prepare { .. } => {
                if target.uid == peer {
                    return Reply::Ok;
                }
                log::info!("uid {peer} prepares {}", target.name);
                match self.open(&target, None) {
                    Ok(()) => Reply::Ok,
                    Err(err) => Reply::Error(err),
                }
            }
            Request::Switch { password, .. } => {
                if target.uid == peer {
                    return Reply::Error("that is the session asking".into());
                }
                log::info!("uid {peer} switches to {}", target.name);
                if let Some(wait) = self.wait_left(&target.name) {
                    return Reply::Refused(format!("Too many tries: wait {wait} s"));
                }
                // Open first: the check unlocks the keyring of the session.
                if let Err(err) = self.open(&target, None) {
                    return Reply::Error(err);
                }
                if let Err(why) = self.check(&target, password) {
                    log::warn!("{}: password refused: {why}", target.name);
                    let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
                    let entry = failures.entry(target.name.clone()).or_insert((0, Instant::now()));
                    *entry = (entry.0 + 1, Instant::now());
                    return Reply::Refused(why);
                }
                self.failures
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&target.name);
                let (id, core) = {
                    let sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
                    let Some(session) = sessions.get(&target.name) else {
                        return Reply::Error("the session went away".into());
                    };
                    (session.id.clone(), session.core)
                };
                let Some(id) = id else {
                    return Reply::Error("the session has no logind id".into());
                };
                if !activate(&id) {
                    return Reply::Error("logind did not show the session".into());
                }
                let uid = target.uid;
                std::thread::spawn(move || unlock(uid, core));
                Reply::Ok
            }
        }
    }

    /// From the greeter: `user`'s password opens `/home` (unless it is
    /// open) and is checked, their session opens, its keyring unlocked, the
    /// password becomes their keyslot, and the session is shown unlocked.
    /// The greeter's ends.
    fn login(self: &Arc<Self>, user: &User, password: String) -> Reply {
        log::info!("the greeter logs {} in", user.name);
        if let Some(wait) = self.wait_left(&user.name) {
            return Reply::Refused(format!("Too many tries: wait {wait} s"));
        }
        let refused = |service: &Self, why: String| {
            log::warn!("{}: refused: {why}", user.name);
            // No one's fault: the domain's people have no one to ask.
            let local = orbit_login::users().iter().any(|u| u.name == user.name);
            if !local && domain_away() {
                return Reply::Refused(DOMAIN_AWAY.into());
            }
            let mut failures = service.failures.lock().unwrap_or_else(|e| e.into_inner());
            let entry = failures.entry(user.name.clone()).or_insert((0, Instant::now()));
            *entry = (entry.0 + 1, Instant::now());
            Reply::Refused(why)
        };
        if let Some(home) = &self.home
            && let Err(why) = home.open(&password)
        {
            return refused(self, why);
        }
        // Before their session: opening it makes a first-comer's home, and
        // is for those let in.
        if let Err(why) = self.check(user, password.clone()) {
            return refused(self, why);
        }
        let open = self.session_id(&user.name).is_some();
        if let Err(err) = self.open(user, None) {
            return Reply::Error(err);
        }
        // Again, now that the session has a keyring for it to unlock.
        if !open && let Err(why) = self.check(user, password.clone()) {
            log::warn!("{}: the keyring stays locked: {why}", user.name);
        }
        self.failures
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&user.name);
        if let Some(home) = &self.home
            && let Err(err) = home.follow(&user.name, &password)
        {
            log::error!("{}: the /home keyslot did not follow the password: {err}", user.name);
        }
        drop(password);
        let (id, core) = {
            let sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
            let Some(session) = sessions.get(&user.name) else {
                return Reply::Error("the session went away".into());
            };
            (session.id.clone(), session.core)
        };
        let Some(id) = id else {
            return Reply::Error("the session has no logind id".into());
        };
        if !activate(&id) {
            return Reply::Error("logind did not show the session".into());
        }
        let uid = user.uid;
        let greeter = self
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(GREETER)
            .and_then(|s| s.core);
        std::thread::spawn(move || {
            unlock(uid, core);
            if let Some(pid) = greeter {
                // Safety: a signal to the greeter's core, which this
                // service started.
                unsafe { libc::kill(pid as i32, libc::SIGTERM) };
            }
        });
        Reply::Ok
    }

    /// `user`'s remote session: their password, then orbit-local-station
    /// on a free console, shown.
    fn station(self: &Arc<Self>, user: &User, password: String) -> Reply {
        log::info!("{} asks for the remote session", user.name);
        if let Some(wait) = self.wait_left(&user.name) {
            return Reply::Refused(format!("Too many tries: wait {wait} s"));
        }
        if let Err(why) = self.check(user, password) {
            log::warn!("{}: password refused: {why}", user.name);
            let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
            let entry = failures.entry(user.name.clone()).or_insert((0, Instant::now()));
            *entry = (entry.0 + 1, Instant::now());
            return Reply::Refused(why);
        }
        self.failures
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&user.name);
        let key = station_key(&user.name);
        let command = self.config.station.clone();
        if let Err(err) = self.open_as(&key, user, None, &command) {
            return Reply::Error(err);
        }
        let Some(id) = self.session_id(&key) else {
            return Reply::Error("the session has no logind id".into());
        };
        if !activate(&id) {
            return Reply::Error("logind did not show the session".into());
        }
        Reply::Ok
    }

    /// The seconds still to wait before `user`'s password is tried again.
    fn wait_left(&self, user: &str) -> Option<u64> {
        let failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let (count, at) = *failures.get(user)?;
        let wait = count.checked_sub(FREE_TRIES).map(|n| 30u64.min(2 << n.min(4)))?;
        let left = wait.saturating_sub(at.elapsed().as_secs());
        (left > 0).then_some(left)
    }

    /// `user`'s password, checked by a program of its own (`--check`).
    fn check(&self, user: &User, password: String) -> Result<(), String> {
        let mut child = Command::new(&self.exe)
            .args(["--check", &user.name])
            .env("XDG_RUNTIME_DIR", format!("/run/user/{}", user.uid))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut password = password.into_bytes();
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(&password);
        }
        password.iter_mut().for_each(|b| *b = 0);
        let output = child.wait_with_output().map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok(())
        } else {
            let why = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            Err(if why.is_empty() {
                "Authentication failure".into()
            } else {
                why
            })
        }
    }
}

/// What a remote session of `user` is known by.
fn station_key(user: &str) -> String {
    format!("{user}:station")
}

/// Shows session `id` (logind switches to its console).
fn activate(id: &str) -> bool {
    let ok = Command::new("loginctl")
        .args(["activate", id])
        .status()
        .is_ok_and(|s| s.success());
    if !ok {
        log::error!("loginctl activate {id} failed");
    }
    ok
}

/// Tells the core of `uid`'s session to unlock, once it listens: shown
/// only now, it is still taking the screen.
fn unlock(uid: u32, core: Option<u32>) {
    let runtime = PathBuf::from(format!("/run/user/{uid}"));
    let start = Instant::now();
    while start.elapsed() < UNLOCK_TIMEOUT {
        let path = match core {
            Some(pid) => Some(runtime.join(format!("orbit-ipc.{uid}.{pid}.sock"))),
            None => std::fs::read_dir(&runtime).ok().and_then(|entries| {
                entries.flatten().map(|e| e.path()).find(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with(&format!("orbit-ipc.{uid}.")))
                })
            }),
        };
        if let Some(path) = path
            && let Ok(mut stream) = UnixStream::connect(&path)
        {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            if stream
                .write_all(&orbit_ipc::encode(orbit_ipc::RUN_COMMAND, b"unlock"))
                .is_ok()
            {
                let mut buffer = Vec::new();
                let mut chunk = [0u8; 1024];
                while let Ok(n) = stream.read(&mut chunk) {
                    if n == 0 {
                        break;
                    }
                    buffer.extend_from_slice(&chunk[..n]);
                    if let Ok(Some((_, reply))) = orbit_ipc::decode(&mut buffer) {
                        log::info!("uid {uid}: the core says {}", String::from_utf8_lossy(&reply));
                        return;
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    log::error!("uid {uid}: the core never listened; its greet asks for the password");
}

/// The uid of the process at the other end.
fn peer_uid(stream: &UnixStream) -> Option<u32> {
    let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // Safety: SO_PEERCRED fills a struct ucred of that length.
    let rc = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            &mut cred as *mut _ as *mut libc::c_void,
            &mut len,
        )
    };
    (rc == 0).then_some(cred.uid)
}
