//! The only block that talks to a server (ARCHITECTURE.md): WebDAV over HTTPS.
//!
//! ```text
//! services ──Account, certificates──▶ Client ──HTTPS, Basic auth──▶ WebDAV server
//!          ◀──bytes, folder entries──
//! ```
//! Paths are relative to the account's address, `/`-separated (`Film/unterwegs/vfx`); each
//! segment is percent-encoded here, so callers use plain names. Only the certificates handed
//! over are trusted, and only HTTPS is spoken.

mod listing;
mod login;
#[cfg(feature = "system-roots")]
mod roots;
mod tree;

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use percent_encoding::{utf8_percent_encode, AsciiSet, CONTROLS};
use ureq::http::{Method, Request, Response};
use ureq::tls::{parse_pem, Certificate, PemItem, RootCerts, TlsConfig};
use ureq::{Agent, Body};

pub use listing::{Entry, EntryKind, Listing};
pub use login::Login;
#[cfg(feature = "system-roots")]
pub use roots::system_roots;
pub use tree::{join, Fetched, Found, Tree};

/// A stalled connection on set gives up after this, so a sync never hangs.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);

/// The largest answer read; ureq's own default (10 MB) is too tight for a long production.
const MAX_BODY: u64 = 256 * 1024 * 1024;

// HTTP and WebDAV status codes (RFC 9110, RFC 4918).
const OK: u16 = 200;
const CREATED: u16 = 201;
const NO_CONTENT: u16 = 204;
const MULTI_STATUS: u16 = 207;
const UNAUTHORIZED: u16 = 401;
const NOT_FOUND: u16 = 404;
const METHOD_NOT_ALLOWED: u16 = 405;
const PRECONDITION_FAILED: u16 = 412;

const PROPFIND: &str = "PROPFIND";
const MKCOL: &str = "MKCOL";

/// The properties a folder listing asks for: folder or file, and what tells a changed file.
const PROPFIND_BODY: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getetag/><d:getcontentlength/><d:getlastmodified/></d:prop></d:propfind>"#;

/// What a path segment keeps literally; everything else is percent-encoded.
const SEGMENT: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'/')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'[')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

/// What can go wrong talking to the server.
#[derive(Debug, thiserror::Error)]
pub enum RemoteError {
    #[error("address is not https: {0:?}")]
    Address(String),
    #[error("path not allowed: {0:?}")]
    Path(String),
    #[error("no trusted certificate")]
    NoCertificates,
    #[error("user or password refused")]
    Login,
    #[error("server answered {status} to {method} {path:?}")]
    Status {
        method: &'static str,
        path: String,
        status: u16,
    },
    #[error("{path:?} was changed by someone else")]
    Changed { path: String },
    #[error("server answer unreadable: {0}")]
    Answer(String),
    #[error("network: {0}")]
    Network(#[from] ureq::Error),
}

impl RemoteError {
    /// Whether the server could not be reached at all (no network, name unknown, refused,
    /// timed out): a later run may simply work. A refused certificate or login is not.
    pub fn is_offline(&self) -> bool {
        matches!(
            self,
            RemoteError::Network(
                ureq::Error::Io(_)
                    | ureq::Error::Timeout(_)
                    | ureq::Error::HostNotFound
                    | ureq::Error::ConnectionFailed
            )
        )
    }
}

/// Which server certificates a client accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trust {
    /// Those that lead to one of the given roots.
    Roots,
    /// Any, also a self-signed one, for a test server. Debug builds only: a release build
    /// has no way to turn the check off.
    #[cfg(debug_assertions)]
    Any,
}

/// What a write needs to be true of the file on the server, so it never overwrites a version
/// it has not seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Condition {
    /// Nothing: replace or create.
    Any,
    /// The file still has this ETag (as listed or returned, quotes kept).
    IfMatch(String),
    /// The file does not exist yet.
    IfNew,
}

/// Where and as whom to log in. The password lives here in memory only.
#[derive(Clone)]
pub struct Account {
    /// The WebDAV address, e.g. `https://cloud.example/remote.php/dav/files/anna/`.
    pub url: String,
    pub user: String,
    pub password: String,
}

/// Never prints the password, so no log or panic message can carry it.
impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account")
            .field("url", &without_userinfo(&self.url))
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

/// A connection to one account.
pub struct Client {
    agent: Agent,
    base: String,
    auth: String,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base", &self.base)
            .finish_non_exhaustive()
    }
}

impl Client {
    /// Connects nothing yet; checks the address and keeps the trusted certificates, given as
    /// PEM (`-----BEGIN CERTIFICATE-----` blocks, as the platform hands them over).
    pub fn new(account: &Account, roots_pem: &[u8], trust: Trust) -> Result<Self, RemoteError> {
        if !account.url.starts_with("https://") {
            return Err(RemoteError::Address(without_userinfo(&account.url)));
        }

        let agent = agent(roots_pem, trust)?;
        let auth = basic_auth(&account.user, &account.password);
        // No `user:pass@` in the address: it would show in errors and `Debug`.
        let base = format!("{}/", without_userinfo(&account.url).trim_end_matches('/'));
        Ok(Self { agent, base, auth })
    }

    /// The entries of folder `path`, without the folder itself; `None` if it does not exist.
    /// Names that are not plain are left out (`list_all` names them).
    pub fn list(&self, path: &str) -> Result<Option<Vec<Entry>>, RemoteError> {
        Ok(self.list_all(path)?.map(|listing| listing.entries))
    }

    /// The listing of folder `path` with the names left out; `None` if it does not exist.
    pub fn list_all(&self, path: &str) -> Result<Option<Listing>, RemoteError> {
        let url = self.url(path, Kind::Folder)?;
        let request = self
            .request(dav_method(PROPFIND)?, &url)
            .header("Depth", "1")
            .header("Content-Type", "application/xml; charset=utf-8")
            .body(PROPFIND_BODY.as_bytes().to_vec())
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        let mut response = self.agent.run(request)?;

        match status(&response) {
            MULTI_STATUS => {}
            NOT_FOUND => return Ok(None),
            other => return Err(self.failed(PROPFIND, path, other)),
        }
        let xml = read_body(&mut response)?;
        listing::parse(&xml, &url).map(Some)
    }

    /// The bytes of file `path`; `None` if it does not exist.
    pub fn get(&self, path: &str) -> Result<Option<Vec<u8>>, RemoteError> {
        let url = self.file_url(path)?;
        let request = self
            .request(Method::GET, &url)
            .body(())
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        let mut response = self.agent.run(request)?;

        match status(&response) {
            OK => Ok(Some(read_body(&mut response)?)),
            NOT_FOUND => Ok(None),
            other => Err(self.failed("GET", path, other)),
        }
    }

    /// Writes file `path`, if `condition` holds. Its folder must exist (`make_folder`).
    /// Returns the new ETag, if the server sends one; `Changed` if the condition failed.
    pub fn put(
        &self,
        path: &str,
        bytes: &[u8],
        condition: Condition,
    ) -> Result<Option<String>, RemoteError> {
        let url = self.file_url(path)?;
        let mut builder = self.request(Method::PUT, &url);
        match &condition {
            Condition::Any => {}
            Condition::IfMatch(etag) => builder = builder.header("If-Match", etag),
            Condition::IfNew => builder = builder.header("If-None-Match", "*"),
        }
        let request = builder
            .body(bytes.to_vec())
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        let response = self.agent.run(request)?;

        match status(&response) {
            OK | CREATED | NO_CONTENT => Ok(response
                .headers()
                .get("ETag")
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)),
            PRECONDITION_FAILED => Err(RemoteError::Changed {
                path: path.to_string(),
            }),
            other => Err(self.failed("PUT", path, other)),
        }
    }

    /// Sends DELETE for `path`, if it still has ETag `if_match` (any, for `None`). A path
    /// without a trailing `/` may still be a folder on the server, which may delete it with
    /// its content: pass only paths the server listed as files. Gone already is fine;
    /// `Changed` if the ETag differs.
    pub fn delete(&self, path: &str, if_match: Option<&str>) -> Result<(), RemoteError> {
        let url = self.file_url(path)?;
        let mut builder = self.request(Method::DELETE, &url);
        if let Some(etag) = if_match {
            builder = builder.header("If-Match", etag);
        }
        let request = builder
            .body(())
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        let response = self.agent.run(request)?;

        match status(&response) {
            OK | NO_CONTENT | NOT_FOUND => Ok(()),
            PRECONDITION_FAILED => Err(RemoteError::Changed {
                path: path.to_string(),
            }),
            other => Err(self.failed("DELETE", path, other)),
        }
    }

    /// Makes folder `path` and every missing folder above it; an existing one is left as is.
    pub fn make_folder(&self, path: &str) -> Result<(), RemoteError> {
        // All of it first, so a bad path creates no folder at all.
        self.url(path, Kind::Folder)?;

        let mut done = String::new();
        for segment in path.split('/').filter(|s| !s.is_empty()) {
            done.push_str(segment);
            self.make_one(&done)?;
            done.push('/');
        }
        Ok(())
    }

    /// One MKCOL; 405 means the folder is already there (RFC 4918, 9.3.1).
    fn make_one(&self, path: &str) -> Result<(), RemoteError> {
        let url = self.url(path, Kind::Folder)?;
        let request = self
            .request(dav_method(MKCOL)?, &url)
            .body(())
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        let response = self.agent.run(request)?;

        match status(&response) {
            CREATED | METHOD_NOT_ALLOWED => Ok(()),
            other => Err(self.failed(MKCOL, path, other)),
        }
    }

    fn request(&self, method: Method, url: &str) -> ureq::http::request::Builder {
        Request::builder()
            .method(method)
            .uri(url)
            .header("Authorization", &self.auth)
    }

    /// `Film/Szene 1` → `<base>Film/Szene%201`, with a trailing `/` for a folder. A path
    /// that could leave the account (`..`) is refused before anything is sent.
    fn url(&self, path: &str, kind: Kind) -> Result<String, RemoteError> {
        let mut encoded = Vec::new();
        for segment in path.split('/').filter(|s| !s.is_empty()) {
            if !is_plain_name(segment) {
                return Err(RemoteError::Path(path.to_string()));
            }
            encoded.push(utf8_percent_encode(segment, SEGMENT).to_string());
        }

        let mut url = format!("{}{}", self.base, encoded.join("/"));
        if kind == Kind::Folder && !url.ends_with('/') {
            url.push('/');
        }
        Ok(url)
    }

    /// `url` for a file, which needs a name.
    fn file_url(&self, path: &str) -> Result<String, RemoteError> {
        if !names_file(path) {
            return Err(RemoteError::Path(path.to_string()));
        }
        self.url(path, Kind::File)
    }

    fn failed(&self, method: &'static str, path: &str, status: u16) -> RemoteError {
        if status == UNAUTHORIZED {
            return RemoteError::Login;
        }
        RemoteError::Status {
            method,
            path: path.to_string(),
            status,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    File,
    Folder,
}

/// The DOS device names (stem, uppercased) Windows opens instead of a file. The list is that
/// of `ntpath.isreserved` in Python 3.13: the numbered ones also with superscript digits.
const WINDOWS_DEVICES: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];
const WINDOWS_NUMBERED: [&str; 2] = ["COM", "LPT"];
const WINDOWS_DIGITS: &str = "123456789\u{b9}\u{b2}\u{b3}";
/// Characters Windows refuses in a name (`ntpath.isreserved`), path separators included.
const WINDOWS_FORBIDDEN: [char; 9] = ['/', '\\', ':', '"', '*', '<', '>', '?', '|'];

/// Whether `name` is one plain path segment: not `.` or `..`, and not reserved on Windows.
/// The rule follows `ntpath.isreserved` (Python 3.13): reserved are a name ending in `.` or
/// space, one with a control character or one of `"*/:<>?\|` (drive `C:evil`, stream
/// `x.txt:ads`), and one whose stem (before the first `.`, trailing spaces removed) is a
/// device name (`CON`, `nul .txt`, `COM¹`). Checked on every path sent and on every name the
/// server lists, so a later join on any system stays below its base.
pub(crate) fn is_plain_name(name: &str) -> bool {
    if name == "." || name == ".." || name.ends_with(['.', ' ']) {
        return false;
    }
    if name.contains(WINDOWS_FORBIDDEN) || name.chars().any(char::is_control) {
        return false;
    }

    let stem = name.split('.').next().unwrap_or("").trim_end_matches(' ');
    let stem = stem.to_uppercase();
    let numbered = WINDOWS_NUMBERED.iter().any(|prefix| {
        let mut digit = stem.strip_prefix(prefix).unwrap_or("").chars();
        matches!((digit.next(), digit.next()), (Some(d), None) if WINDOWS_DIGITS.contains(d))
    });
    !(WINDOWS_DEVICES.contains(&stem.as_str()) || numbered)
}

/// Whether `path` names a file: at least one segment, no trailing `/`. The account's root
/// and its folders are not files (a `DELETE` of one would remove everything below).
fn names_file(path: &str) -> bool {
    !path.trim_matches('/').is_empty() && !path.ends_with('/')
}

/// `https://anna:geheim@h/dav/` → `https://h/dav/`.
fn without_userinfo(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_string();
    };
    let end = rest.find('/').unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    format!("{scheme}://{host}{tail}")
}

/// An HTTPS client trusting what `trust` says: never plain HTTP, never a redirect.
fn agent(roots_pem: &[u8], trust: Trust) -> Result<Agent, RemoteError> {
    let tls = match trust {
        Trust::Roots => trusting(roots_pem)?,
        #[cfg(debug_assertions)]
        Trust::Any => TlsConfig::builder()
            .disable_verification(true)
            .unversioned_rustls_crypto_provider(crypto())
            .build(),
    };
    Ok(Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .http_status_as_error(false)
        .allow_non_standard_methods(true)
        // A redirect is an error: followed, it would turn PUT into GET and lose the upload.
        .max_redirects(0)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_global(Some(REQUEST_TIMEOUT))
        .build()
        .new_agent())
}

/// The `Authorization` value for HTTP Basic (RFC 7617).
fn basic_auth(user: &str, password: &str) -> String {
    let credentials = format!("{user}:{password}");
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(credentials)
    )
}

/// TLS that accepts only certificates leading to one of `roots_pem`.
fn trusting(roots_pem: &[u8]) -> Result<TlsConfig, RemoteError> {
    let certs: Vec<Certificate<'static>> = parse_pem(roots_pem)
        .filter_map(|item| match item {
            Ok(PemItem::Certificate(cert)) => Some(cert),
            _ => None,
        })
        .collect();
    if certs.is_empty() {
        return Err(RemoteError::NoCertificates);
    }

    Ok(TlsConfig::builder()
        .root_certs(RootCerts::new_with_certs(&certs))
        .unversioned_rustls_crypto_provider(crypto())
        .build())
}

/// The crypto of rustls: ring, which builds for Android with the NDK alone. rustls 0.23.48
/// deprecates it for lacking post-quantum key exchange; aws-lc-rs has it, but needs CMake for
/// every target.
#[allow(deprecated)]
fn crypto() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// A WebDAV method (`PROPFIND`, `MKCOL`), which `http` knows only by name.
fn dav_method(name: &str) -> Result<Method, RemoteError> {
    Method::from_bytes(name.as_bytes()).map_err(|e| RemoteError::Answer(e.to_string()))
}

fn read_body(response: &mut Response<Body>) -> Result<Vec<u8>, RemoteError> {
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_vec()?;
    Ok(bytes)
}

fn status(response: &Response<Body>) -> u16 {
    response.status().as_u16()
}

#[cfg(test)]
mod tests;
