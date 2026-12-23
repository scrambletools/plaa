//! Sending files to plaa from a phone: a page plaa serves over HTTPS on
//! the local network, at an address with a key, where a phone picks
//! videos and sound and sends them. Each is saved in the folder Settings
//! keeps its kind in, and plaa plays it.

use std::io::{self, Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use scramble_ui::scheme::Scheme;

use crate::playlist::{self, Kind};

/// The page, with its text and the extensions it sends put in as served.
const PAGE: &str = include_str!("phone.html");
/// The largest file a phone may send.
const MOST_BYTES: u64 = 64 << 30;
/// How much of a file is read at a time.
const CHUNK_BYTES: usize = 256 * 1024;
/// A request's head may be no longer than this.
const MAX_HEAD_BYTES: usize = 16 * 1024;
/// How long a connection may go without sending anything.
const QUIET_TIMEOUT: Duration = Duration::from_secs(30);
/// How often a file's progress is told while it comes.
const PROGRESS_EVERY: Duration = Duration::from_millis(250);
/// The longest file name kept, in characters.
const MAX_NAME_CHARS: usize = 120;

type Tls = StreamOwned<ServerConnection, TcpStream>;

/// Where each kind of file is saved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Folders {
    pub video: PathBuf,
    pub sound: PathBuf,
}

/// What the server tells the app.
#[derive(Debug, Clone)]
pub enum Event {
    /// A file is coming: how much of it has.
    Receiving {
        name: String,
        received: u64,
        size: u64,
    },
    /// A file came whole and was saved at `path`, one of those the page
    /// sent together as `batch`.
    Received { path: PathBuf, batch: String },
    /// A file stopped coming before it was whole.
    Incomplete { name: String },
}

/// What Settings show of the page's last file.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Receiving { name: String, percent: u8 },
    Received(String),
    Incomplete(String),
}

/// The page's colors, taken from plaa's own scheme.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    dark: bool,
    background: String,
    css: String,
}

impl Look {
    pub fn of(scheme: &Scheme) -> Self {
        let hex = scramble_ui::appearance::color_to_hex;
        let css = [
            ("bg", scheme.surface),
            ("card", scheme.surface_container),
            ("line", scheme.outline_variant),
            ("text", scheme.on_surface),
            ("dim", scheme.on_surface_variant),
            ("accent", scheme.primary),
            ("on-accent", scheme.on_primary),
            ("bad", scheme.error),
        ]
        .iter()
        .map(|(name, color)| format!("--{name}: {};", hex(*color)))
        .collect::<Vec<_>>()
        .join(" ");
        Self {
            dark: scheme.dark,
            background: hex(scheme.surface),
            css,
        }
    }

    /// Fills the page's color placeholders.
    fn fill(&self, page: &str) -> String {
        page.replace("{{scheme}}", if self.dark { "dark" } else { "light" })
            .replace("{{background}}", &self.background)
            .replace("{{colors}}", &self.css)
    }
}

impl Default for Look {
    fn default() -> Self {
        Self::of(&Scheme::new(scramble_ui::scheme::DEFAULT_SEED, true))
    }
}

struct Shared {
    key: Mutex<String>,
    folders: Mutex<Folders>,
    look: Mutex<Look>,
    tell: Box<dyn Fn(Event) + Send + Sync>,
}

/// The page's server, running while this lives.
pub struct Server {
    shared: Arc<Shared>,
    /// Where phones reach it, by number first, as a phone may not find
    /// this computer by name.
    urls: Vec<String>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Serves on `port`, with the certificate kept in `cert_dir` (made
    /// there when there is none for this computer's names), telling the
    /// app what comes through `tell`.
    pub fn start(
        port: u16,
        key: String,
        folders: Folders,
        cert_dir: &Path,
        tell: impl Fn(Event) + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let listener = TcpListener::bind(("0.0.0.0", port)).map_err(|err| err.to_string())?;
        let address = lan_address();
        let host = hostname();
        let mut names = vec!["localhost".to_owned()];
        if let Some(ip) = address {
            names.push(ip.to_string());
        }
        if let Some(host) = &host {
            names.push(format!("{host}.local"));
            names.push(host.clone());
        }
        let tls = tls_config(cert_dir, &names)?;
        let port = listener.local_addr().map_or(port, |a| a.port());
        let mut urls: Vec<String> = address
            .map(|ip| format!("https://{ip}:{port}/"))
            .into_iter()
            .chain(host.map(|host| format!("https://{host}.local:{port}/")))
            .collect();
        if urls.is_empty() {
            urls.push(format!("https://localhost:{port}/"));
        }
        let shared = Arc::new(Shared {
            key: Mutex::new(key),
            folders: Mutex::new(folders),
            look: Mutex::new(Look::default()),
            tell: Box::new(tell),
        });
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let (shared, stop) = (Arc::clone(&shared), Arc::clone(&stop));
            std::thread::Builder::new()
                .name("phone".into())
                .spawn(move || run(&listener, &tls, &shared, &stop))
                .map_err(|err| err.to_string())?
        };
        Ok(Self {
            shared,
            urls,
            stop,
            thread: Some(thread),
        })
    }

    /// The page's addresses with its key, by number first.
    pub fn addresses(&self) -> Vec<String> {
        let key = lock(&self.shared.key).clone();
        self.urls
            .iter()
            .map(|url| format!("{url}?key={key}"))
            .collect()
    }

    pub fn set_key(&self, key: &str) {
        key.clone_into(&mut lock(&self.shared.key));
    }

    pub fn set_folders(&self, folders: Folders) {
        *lock(&self.shared.folders) = folders;
    }

    pub fn set_look(&self, look: Look) {
        *lock(&self.shared.look) = look;
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A key for the page's address: 20 random hex digits.
pub fn new_key() -> String {
    let mut bytes = [0u8; 10];
    let provider = rustls::crypto::aws_lc_rs::default_provider();
    if provider.secure_random.fill(&mut bytes).is_err() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        bytes.copy_from_slice(&nanos.to_le_bytes()[..10]);
    }
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Whether this computer's firewall lets nothing in on `port`, where
/// that can be told: ufw on, dropping what it isn't told to let in, and
/// no rule of its own for the port.
pub fn firewall_blocks(port: u16) -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    let enabled = std::fs::read_to_string("/etc/ufw/ufw.conf")
        .is_ok_and(|conf| conf.lines().any(|line| line.trim() == "ENABLED=yes"));
    let dropping = std::fs::read_to_string("/etc/default/ufw").is_ok_and(|defaults| {
        defaults.lines().any(|line| {
            line.trim().starts_with("DEFAULT_INPUT_POLICY=") && !line.contains("ACCEPT")
        })
    });
    let Ok(rules) = std::fs::read_to_string("/etc/ufw/user.rules") else {
        return false;
    };
    enabled && dropping && !rules_allow(&rules, port)
}

/// Whether ufw's `rules` let TCP in on `port`.
fn rules_allow(rules: &str, port: u16) -> bool {
    rules
        .lines()
        .filter(|line| line.starts_with("-A ufw-user-input") && line.ends_with("-j ACCEPT"))
        .filter(|line| !line.contains("-p udp"))
        .any(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let after = |flag: &str| {
                words
                    .iter()
                    .position(|word| *word == flag)
                    .and_then(|at| words.get(at + 1))
                    .copied()
            };
            match (after("--dport"), after("--dports")) {
                (Some(one), _) => covers(one, port),
                (None, Some(many)) => many.split(',').any(|part| covers(part, port)),
                (None, None) => true,
            }
        })
}

/// Whether a rule's port, or range of them as `from:to`, takes in `port`.
fn covers(ports: &str, port: u16) -> bool {
    match ports.split_once(':') {
        Some((from, to)) => {
            from.parse::<u16>().is_ok_and(|from| from <= port)
                && to.parse::<u16>().is_ok_and(|to| port <= to)
        }
        None => ports.parse::<u16>() == Ok(port),
    }
}

/// The address this computer reaches the local network from.
fn lan_address() -> Option<IpAddr> {
    let socket = UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    // Nothing is sent: connecting a UDP socket only picks the route.
    socket.connect(("192.0.2.1", 9)).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

/// This computer's name, which phones that look names up on the
/// network find it by.
fn hostname() -> Option<String> {
    let name = if cfg!(target_os = "macos") {
        let output = std::process::Command::new("scutil")
            .args(["--get", "LocalHostName"])
            .output()
            .ok()?;
        String::from_utf8(output.stdout).ok()?
    } else if cfg!(target_os = "linux") {
        std::fs::read_to_string("/etc/hostname").ok()?
    } else {
        return None;
    };
    let name = name.trim();
    (!name.is_empty() && !name.contains(char::is_whitespace)).then(|| name.to_owned())
}

/// The TLS setup: the certificate in `dir` when it names every one of
/// `names`, or a new self-signed one for them, kept there for next time.
fn tls_config(dir: &Path, names: &[String]) -> Result<Arc<ServerConfig>, String> {
    let (cert, key) = certificate(dir, names)?;
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|err| err.to_string())?
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .map_err(|err| err.to_string())?;
    Ok(Arc::new(config))
}

fn certificate(
    dir: &Path,
    names: &[String],
) -> Result<(CertificateDer<'static>, PrivateKeyDer<'static>), String> {
    let cert_path = dir.join("cert.der");
    let key_path = dir.join("key.der");
    let names_path = dir.join("names.txt");
    let kept = std::fs::read_to_string(&names_path).unwrap_or_default();
    let kept: Vec<&str> = kept.lines().collect();
    if names.iter().all(|name| kept.contains(&name.as_str()))
        && let (Ok(cert), Ok(key)) = (std::fs::read(&cert_path), std::fs::read(&key_path))
    {
        return Ok((
            CertificateDer::from(cert),
            PrivatePkcs8KeyDer::from(key).into(),
        ));
    }
    // Every name it was made for before too, so an address that comes and
    // goes keeps the certificate a phone was told to trust.
    let mut all: Vec<String> = kept.iter().map(|name| (*name).to_owned()).collect();
    for name in names {
        if !all.contains(name) {
            all.push(name.clone());
        }
    }
    let made = rcgen::generate_simple_self_signed(all.clone()).map_err(|err| err.to_string())?;
    let cert = made.cert.der().to_vec();
    let key = made.signing_key.serialize_der();
    std::fs::create_dir_all(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    write_private(&key_path, &key)?;
    std::fs::write(&cert_path, &cert).map_err(|err| err.to_string())?;
    std::fs::write(&names_path, all.join("\n") + "\n").map_err(|err| err.to_string())?;
    Ok((
        CertificateDer::from(cert),
        PrivatePkcs8KeyDer::from(key).into(),
    ))
}

/// Writes a private key only its owner may read.
fn write_private(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(path)
        .and_then(|mut file| file.write_all(bytes))
        .map_err(|err| format!("{}: {err}", path.display()))
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Accepts connections until told to stop, each on a thread of its own.
fn run(listener: &TcpListener, tls: &Arc<ServerConfig>, shared: &Arc<Shared>, stop: &AtomicBool) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, _)) => {
                let (tls, shared) = (Arc::clone(tls), Arc::clone(shared));
                let _ = std::thread::Builder::new()
                    .name("phone-client".into())
                    .spawn(move || {
                        let _ = serve(stream, tls, &shared);
                    });
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

/// A request's method, path, query and headers (names in lower case).
#[derive(Debug, PartialEq)]
struct Request {
    method: String,
    path: String,
    query: String,
    headers: Vec<(String, String)>,
}

impl Request {
    fn parse(head: &str) -> Option<Self> {
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split_whitespace();
        let method = first.next()?.to_owned();
        let target = first.next()?;
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let headers = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_owned()))
            .collect();
        Some(Self {
            method,
            path: path.to_owned(),
            query: query.to_owned(),
            headers,
        })
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

fn serve(stream: TcpStream, tls: Arc<ServerConfig>, shared: &Shared) -> io::Result<()> {
    // On macOS and Windows a connection takes the listener's non-blocking
    // mode.
    stream.set_nonblocking(false)?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(QUIET_TIMEOUT))?;
    let connection = ServerConnection::new(tls).map_err(io::Error::other)?;
    let mut stream = StreamOwned::new(connection, stream);
    let head = read_head(&mut stream)?;
    let Some(request) = Request::parse(&head) else {
        return respond(&mut stream, "400 Bad Request", TEXT, b"bad request");
    };
    let pairs = query_pairs(&request.query);
    let given = request
        .header("x-key")
        .or_else(|| query_value(&pairs, "key"))
        .unwrap_or_default();
    if !key_matches(&lock(&shared.key), given) {
        let page = refused_page(&lock(&shared.look));
        return respond(&mut stream, "403 Forbidden", HTML, page.as_bytes());
    }
    match (request.path.as_str(), request.method.as_str()) {
        ("/", "GET") => {
            let page = page(&lock(&shared.look));
            respond(&mut stream, "200 OK", HTML, page.as_bytes())
        }
        ("/send", "POST") => receive(stream, &request, &pairs, shared),
        _ => respond(&mut stream, "404 Not Found", TEXT, b"not found"),
    }
}

const HTML: &str = "text/html; charset=utf-8";
const JSON: &str = "application/json; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";

/// Whether `given` is the page's key, compared in the same time however
/// much of it matches.
fn key_matches(key: &str, given: &str) -> bool {
    !key.is_empty()
        && key.len() == given.len()
        && key
            .bytes()
            .zip(given.bytes())
            .fold(0u8, |differ, (a, b)| differ | (a ^ b))
            == 0
}

/// Takes the file a page sends, saving it in the folder for its kind
/// under its own name, and tells the app once it has all come.
fn receive(
    mut stream: Tls,
    request: &Request,
    pairs: &[(String, String)],
    shared: &Shared,
) -> io::Result<()> {
    let size: u64 = request
        .header("content-length")
        .and_then(|size| size.parse().ok())
        .unwrap_or(0);
    let name = file_name(query_value(pairs, "name").unwrap_or_default());
    let batch = query_value(pairs, "batch").unwrap_or_default().to_owned();
    let refuse = |stream: &mut Tls, problem: String| {
        respond_json(
            stream,
            "400 Bad Request",
            &serde_json::json!({ "error": problem }),
        )
    };
    let Some(kind) = playlist::kind_of(&name) else {
        return refuse(&mut stream, crate::fl!("phone-page-not-media"));
    };
    if size == 0 || size > MOST_BYTES {
        return refuse(&mut stream, crate::fl!("phone-page-too-big"));
    }
    let folders = lock(&shared.folders).clone();
    let folder = match kind {
        Kind::Video => folders.video,
        Kind::Sound => folders.sound,
    };
    if let Err(err) = std::fs::create_dir_all(&folder) {
        return refuse(
            &mut stream,
            crate::fl!("phone-page-not-saved", reason = err.to_string()),
        );
    }
    // Hidden while it comes, so a folder's list doesn't take it half there.
    let partial = folder.join(format!(".{name}.{}.part", std::process::id()));
    if request
        .header("expect")
        .is_some_and(|expect| expect.eq_ignore_ascii_case("100-continue"))
    {
        stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
        stream.flush()?;
    }
    let mut told = Instant::now();
    (shared.tell)(Event::Receiving {
        name: name.clone(),
        received: 0,
        size,
    });
    let whole = copy_body(&mut stream, &partial, size, |received| {
        if told.elapsed() >= PROGRESS_EVERY {
            told = Instant::now();
            (shared.tell)(Event::Receiving {
                name: name.clone(),
                received,
                size,
            });
        }
    })
    .and_then(|()| keep(&partial, &folder, &name));
    match whole {
        Ok(path) => {
            let saved = path
                .file_name()
                .map_or(name, |saved| saved.to_string_lossy().into_owned());
            (shared.tell)(Event::Received { path, batch });
            respond_json(&mut stream, "200 OK", &serde_json::json!({ "name": saved }))
        }
        Err(err) => {
            let _ = std::fs::remove_file(&partial);
            (shared.tell)(Event::Incomplete { name });
            let problem = if err.kind() == io::ErrorKind::UnexpectedEof
                || err.kind() == io::ErrorKind::TimedOut
                || err.kind() == io::ErrorKind::WouldBlock
            {
                crate::fl!("phone-page-incomplete")
            } else {
                crate::fl!("phone-page-not-saved", reason = err.to_string())
            };
            refuse(&mut stream, problem)
        }
    }
}

/// Writes the `size` bytes of a request's body to `path`, saying how many
/// have come as they do.
fn copy_body(
    stream: &mut Tls,
    path: &Path,
    size: u64,
    mut progress: impl FnMut(u64),
) -> io::Result<()> {
    let mut file = io::BufWriter::new(std::fs::File::create(path)?);
    let mut buffer = vec![0u8; CHUNK_BYTES];
    let mut received = 0u64;
    while received < size {
        let want =
            usize::try_from(size - received).map_or(buffer.len(), |left| left.min(buffer.len()));
        let read = stream.read(&mut buffer[..want])?;
        if read == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        file.write_all(&buffer[..read])?;
        received += read as u64;
        progress(received);
    }
    file.into_inner()
        .map_err(io::IntoInnerError::into_error)?
        .sync_all()
}

/// Moves a file that came whole from `partial` to `name` in `folder`, or
/// to "name (2)" and on where that is taken.
fn keep(partial: &Path, folder: &Path, name: &str) -> io::Result<PathBuf> {
    let path = Path::new(name);
    let stem = path
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let extension = path.extension().map_or_else(String::new, |extension| {
        extension.to_string_lossy().into_owned()
    });
    for number in 1..10_000 {
        let candidate = if number == 1 {
            folder.join(name)
        } else {
            folder.join(format!("{stem} ({number}).{extension}"))
        };
        // Linking fails where the name is taken, as renaming wouldn't.
        match std::fs::hard_link(partial, &candidate) {
            Ok(()) => {
                std::fs::remove_file(partial)?;
                return Ok(candidate);
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(_) if !candidate.exists() => {
                // A folder that can't link, as some network ones can't.
                std::fs::rename(partial, &candidate)?;
                return Ok(candidate);
            }
            Err(err) => return Err(err),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// A name sent with a file, made safe to save under: its last part only,
/// without characters folders refuse, and not hidden.
fn file_name(sent: &str) -> String {
    let last = sent.rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = last
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned
        .trim()
        .trim_start_matches('.')
        .trim_end_matches(['.', ' ']);
    let path = Path::new(cleaned);
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().into_owned());
    let stem: String = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .take(MAX_NAME_CHARS)
        .collect();
    let stem = if stem.trim().is_empty() {
        crate::fl!("phone-file-name")
    } else {
        stem
    };
    match extension {
        Some(extension) => format!("{stem}.{extension}"),
        None => stem,
    }
}

/// The page in the interface's language, with the extensions it may send.
fn page(look: &Look) -> String {
    let text = serde_json::json!({
        "title": crate::fl!("phone-page-title"),
        "intro": crate::fl!("phone-page-intro"),
        "pick": crate::fl!("phone-page-pick"),
        "waiting": crate::fl!("phone-page-waiting"),
        "sending": crate::fl!("phone-page-sending", done = "{done}", total = "{total}"),
        "sent": crate::fl!("phone-page-sent"),
        "keepOpen": crate::fl!("phone-page-keep-open"),
        "allSent": crate::fl!("phone-page-all-sent"),
        "notMedia": crate::fl!("phone-page-not-media"),
        "incomplete": crate::fl!("phone-page-incomplete"),
        "unreachable": crate::fl!("phone-page-unreachable"),
    });
    let extensions: Vec<&str> = playlist::VIDEO
        .iter()
        .chain(playlist::SOUND)
        .copied()
        .collect();
    let (language, right_to_left) = crate::i18n::current();
    look.fill(PAGE)
        .replace("{{lang}}", &language)
        .replace("{{dir}}", if right_to_left { "rtl" } else { "ltr" })
        .replace("{{title}}", &escape_html(&crate::fl!("phone-page-title")))
        .replace("{{text}}", &script_json(&text))
        .replace(
            "{{extensions}}",
            &script_json(&serde_json::json!(extensions)),
        )
}

/// What an address without the page's key gets.
fn refused_page(look: &Look) -> String {
    let (language, right_to_left) = crate::i18n::current();
    let page = format!(
        "<!doctype html><html lang=\"{language}\" dir=\"{}\"><meta charset=utf-8>\
         <meta name=viewport content=\"width=device-width, initial-scale=1\">\
         <meta name=color-scheme content={{{{scheme}}}}>\
         <meta name=theme-color content=\"{{{{background}}}}\"><title>plaa</title>\
         <style>:root {{ {{{{colors}}}} }} body {{ margin: 24px; background: var(--bg); \
         color: var(--text); font: 17px/1.5 system-ui, sans-serif; }}</style><p>{}</p>",
        if right_to_left { "rtl" } else { "ltr" },
        escape_html(&crate::fl!("phone-page-wrong-key"))
    );
    look.fill(&page)
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// `value` as JSON that can sit inside a script element.
fn script_json(value: &serde_json::Value) -> String {
    value
        .to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

fn respond_json(stream: &mut Tls, status: &str, body: &serde_json::Value) -> io::Result<()> {
    respond(stream, status, JSON, body.to_string().as_bytes())
}

/// A query's names and values, with `+` and `%XX` decoded.
fn query_pairs(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decoded(name), decoded(value))
        })
        .collect()
}

fn query_value<'a>(pairs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => out.push(b' '),
            b'%' => {
                let hex = text.get(index + 1..index + 3);
                if let Some(byte) = hex.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
                    out.push(byte);
                    index += 3;
                    continue;
                }
                out.push(b'%');
            }
            byte => out.push(byte),
        }
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Reads up to the blank line that ends a request's head.
fn read_head(stream: &mut Tls) -> io::Result<String> {
    let mut head = Vec::with_capacity(1024);
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= MAX_HEAD_BYTES {
            return Err(io::Error::other("request head too long"));
        }
        if stream.read(&mut byte)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        head.push(byte[0]);
    }
    String::from_utf8(head).map_err(io::Error::other)
}

fn respond(stream: &mut Tls, status: &str, kind: &str, body: &[u8]) -> io::Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.conn.send_close_notify();
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
    use rustls::pki_types::{ServerName, UnixTime};
    use rustls::{ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme};

    #[derive(Debug)]
    struct TrustAll;

    impl ServerCertVerifier for TrustAll {
        fn verify_server_cert(
            &self,
            _: &CertificateDer<'_>,
            _: &[CertificateDer<'_>],
            _: &ServerName<'_>,
            _: &[u8],
            _: UnixTime,
        ) -> Result<ServerCertVerified, rustls::Error> {
            Ok(ServerCertVerified::assertion())
        }

        fn verify_tls12_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }

        fn verify_tls13_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }

        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            rustls::crypto::aws_lc_rs::default_provider()
                .signature_verification_algorithms
                .supported_schemes()
        }
    }

    fn ask(port: u16, request: &[u8]) -> String {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(TrustAll))
            .with_no_client_auth();
        let name = ServerName::try_from("localhost").unwrap();
        let connection = ClientConnection::new(Arc::new(config), name).unwrap();
        let socket = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let mut stream = StreamOwned::new(connection, socket);
        stream.write_all(request).unwrap();
        let mut answer = Vec::new();
        let _ = stream.read_to_end(&mut answer);
        String::from_utf8_lossy(&answer).into_owned()
    }

    fn free_port() -> u16 {
        TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    #[test]
    fn a_phone_sends_a_video_and_a_sound_and_each_lands_in_its_folder() {
        let dir = std::env::temp_dir().join(format!("plaa-phone-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let folders = Folders {
            video: dir.join("video"),
            sound: dir.join("sound"),
        };
        let (sender, heard) = std::sync::mpsc::channel();
        let sender = Mutex::new(sender);
        let port = free_port();
        let server = Server::start(
            port,
            "k3y".to_owned(),
            folders.clone(),
            &dir.join("certificate"),
            move |event| {
                let _ = lock(&sender).send(event);
            },
        )
        .unwrap();
        assert!(server.addresses()[0].ends_with("/?key=k3y"));

        assert!(ask(port, b"GET /?key=nope HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 403"));
        let page = ask(port, b"GET /?key=k3y HTTP/1.1\r\n\r\n");
        assert!(page.starts_with("HTTP/1.1 200"));
        assert!(page.contains("\"mov\""));

        let sent = ask(
            port,
            b"POST /send?name=IMG_0001.MOV&batch=b1 HTTP/1.1\r\nX-Key: k3y\r\n\
              Content-Length: 5\r\n\r\nvideo",
        );
        assert!(sent.starts_with("HTTP/1.1 200"), "{sent}");
        let again = ask(
            port,
            b"POST /send?name=IMG_0001.MOV&batch=b1 HTTP/1.1\r\nX-Key: k3y\r\n\
              Content-Length: 5\r\n\r\nagain",
        );
        assert!(again.starts_with("HTTP/1.1 200"), "{again}");
        assert!(again.contains("IMG_0001 (2).MOV"), "{again}");
        let sound = ask(
            port,
            b"POST /send?name=..%2Fmemo.m4a HTTP/1.1\r\nX-Key: k3y\r\n\
              Content-Length: 5\r\n\r\nsound",
        );
        assert!(sound.starts_with("HTTP/1.1 200"), "{sound}");
        let text = ask(
            port,
            b"POST /send?name=notes.txt HTTP/1.1\r\nX-Key: k3y\r\n\
              Content-Length: 5\r\n\r\nnotes",
        );
        assert!(text.starts_with("HTTP/1.1 400"), "{text}");

        assert_eq!(
            std::fs::read(folders.video.join("IMG_0001.MOV")).unwrap(),
            b"video"
        );
        assert_eq!(
            std::fs::read(folders.video.join("IMG_0001 (2).MOV")).unwrap(),
            b"again"
        );
        assert_eq!(
            std::fs::read(folders.sound.join("memo.m4a")).unwrap(),
            b"sound"
        );
        let received: Vec<PathBuf> = heard
            .try_iter()
            .filter_map(|event| match event {
                Event::Received { path, .. } => Some(path),
                _ => None,
            })
            .collect();
        assert_eq!(received.len(), 3);
        let leftovers = std::fs::read_dir(&folders.video)
            .unwrap()
            .filter(|entry| {
                entry
                    .as_ref()
                    .is_ok_and(|entry| entry.file_name().to_string_lossy().starts_with('.'))
            })
            .count();
        assert_eq!(leftovers, 0);

        server.set_key("new");
        assert!(ask(port, b"GET /?key=k3y HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 403"));
        drop(server);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn names_are_made_safe() {
        assert_eq!(file_name("IMG_0001.MOV"), "IMG_0001.MOV");
        assert_eq!(file_name("../../etc/passwd.mp4"), "passwd.mp4");
        assert_eq!(file_name("C:\\Users\\a\\clip.mp4"), "clip.mp4");
        assert_eq!(file_name(".hidden.mp3"), "hidden.mp3");
        assert_eq!(file_name("a:b?.wav"), "a_b_.wav");
        assert_eq!(file_name(".mp4"), "mp4");
        assert_eq!(file_name("/"), crate::fl!("phone-file-name"));
    }

    #[test]
    fn pages_take_plaas_colors() {
        let hex = scramble_ui::appearance::color_to_hex;
        let light = Scheme::new(iced::Color::from_rgb8(0xd0, 0x40, 0x40), false);
        let shown = page(&Look::of(&light));
        assert!(shown.contains(r#"<meta name="color-scheme" content="light">"#));
        assert!(shown.contains(&format!("--accent: {};", hex(light.primary))));
        assert!(!shown.contains("{{"));
        let dark = Scheme::new(iced::Color::from_rgb8(0x40, 0x80, 0xd0), true);
        let refused = refused_page(&Look::of(&dark));
        assert!(refused.contains("content=dark"));
        assert!(refused.contains(&format!("--bg: {};", hex(dark.surface))));
        assert!(!refused.contains("{{"));
    }

    #[test]
    fn keys_are_compared_whole() {
        assert!(key_matches("abc", "abc"));
        assert!(!key_matches("abc", "abd"));
        assert!(!key_matches("abc", "ab"));
        assert!(!key_matches("", ""));
        assert_eq!(new_key().len(), 20);
    }

    #[test]
    fn ufw_rules_are_read_for_the_port() {
        let rules = "-A ufw-user-input -p udp --dport 8444 -j ACCEPT\n\
                     -A ufw-user-input -p tcp --dport 8443 -s 192.168.4.0/22 -j ACCEPT\n";
        assert!(!rules_allow(rules, 8444));
        assert!(rules_allow(rules, 8443));
        let ranged = "-A ufw-user-input -p tcp -m multiport --dports 8000:8500 -j ACCEPT\n";
        assert!(rules_allow(ranged, 8444));
        let open = "-A ufw-user-input -s 192.168.4.0/22 -j ACCEPT\n";
        assert!(rules_allow(open, 8444));
    }
}
