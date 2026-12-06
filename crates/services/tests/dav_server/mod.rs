//! A small WebDAV server on localhost for the sync tests: HTTPS with a test CA of its own, files
//! in memory, ETags that change with every write, and the parts of Nextcloud's login flow.
#![allow(clippy::unwrap_used, dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};

const PREFIX: &str = "/dav/";
pub const LOGIN_TOKEN: &str = "SECRETTOKEN";
pub const APP_PASSWORD: &str = "apppassword";

/// One request as the server saw it.
#[derive(Debug, Clone)]
pub struct Req {
    pub method: String,
    pub path: String,
    pub if_match: Option<String>,
    pub if_none_match: Option<String>,
    pub body: Vec<u8>,
}

struct File {
    bytes: Vec<u8>,
    etag: String,
}

#[derive(Default)]
struct State {
    files: BTreeMap<String, File>,
    folders: BTreeSet<String>,
    counter: u64,
    log: Vec<Req>,
    fail_put: BTreeSet<String>,
    no_put_etag: bool,
    /// Raw names the listing of a folder shows besides its entries.
    extra: Vec<(String, String)>,
    granted: bool,
    refuse: bool,
}

impl State {
    fn etag(&mut self) -> String {
        self.counter += 1;
        format!("\"e{}\"", self.counter)
    }

    fn put(&mut self, path: &str, bytes: &[u8]) -> String {
        let etag = self.etag();
        self.files.insert(
            path.to_string(),
            File {
                bytes: bytes.to_vec(),
                etag: etag.clone(),
            },
        );
        etag
    }
}

pub struct Dav {
    /// The WebDAV address of the account.
    pub url: String,
    /// The server's own address, as the login flow names it.
    pub base: String,
    pub ca: Vec<u8>,
    state: Arc<Mutex<State>>,
}

#[allow(deprecated)]
fn crypto() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

fn certificates() -> (
    rustls::pki_types::CertificateDer<'static>,
    PrivateKeyDer<'static>,
    Vec<u8>,
) {
    let ca_key = KeyPair::generate().unwrap();
    let mut ca_params = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca_cert = ca_params.self_signed(&ca_key).unwrap();
    let issuer = Issuer::new(ca_params, ca_key);

    let key = KeyPair::generate().unwrap();
    let params = CertificateParams::new(vec!["localhost".to_string()]).unwrap();
    let cert = params.signed_by(&key, &issuer).unwrap();
    let private = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der()));
    (cert.der().clone(), private, ca_cert.pem().into_bytes())
}

impl Dav {
    pub fn start() -> Dav {
        let (cert, key, ca) = certificates();
        let config = ServerConfig::builder_with_provider(crypto())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert], key)
            .unwrap();
        let config = Arc::new(config);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let base = format!("https://localhost:{port}");
        let state = Arc::new(Mutex::new(State::default()));

        let shared = Arc::clone(&state);
        let own = base.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                let conn = ServerConnection::new(Arc::clone(&config)).unwrap();
                let mut tls = StreamOwned::new(conn, stream);
                let Some(request) = read_request(&mut tls) else {
                    continue;
                };
                let (status, headers, body) = answer(&shared, &own, &request);
                let extra: String = headers
                    .iter()
                    .map(|(n, v)| format!("{n}: {v}\r\n"))
                    .collect();
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n",
                    body.len()
                );
                let _ = tls.write_all(head.as_bytes());
                let _ = tls.write_all(&body);
                let _ = tls.flush();
                tls.conn.send_close_notify();
                let _ = tls.flush();
            }
        });

        Dav {
            url: format!("{base}{PREFIX}"),
            base,
            ca,
            state,
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// Another user writes `path` (`Film/a.txt`): its folders are made, its ETag is new.
    pub fn put(&self, path: &str, bytes: &[u8]) {
        let mut state = self.lock();
        let mut folder = String::new();
        let parts: Vec<&str> = path.split('/').collect();
        for part in &parts[..parts.len() - 1] {
            folder = join(&folder, part);
            state.folders.insert(folder.clone());
        }
        state.put(path, bytes);
    }

    pub fn get(&self, path: &str) -> Option<Vec<u8>> {
        self.lock().files.get(path).map(|f| f.bytes.clone())
    }

    pub fn remove(&self, path: &str) {
        self.lock().files.remove(path);
    }

    pub fn paths(&self) -> Vec<String> {
        self.lock().files.keys().cloned().collect()
    }

    pub fn requests(&self) -> Vec<Req> {
        self.lock().log.clone()
    }

    pub fn puts(&self) -> Vec<Req> {
        self.requests()
            .into_iter()
            .filter(|r| r.method == "PUT")
            .collect()
    }

    /// The next PUT of `path` answers 412, as if someone had changed the file meanwhile.
    pub fn fail_next_put(&self, path: &str) {
        self.lock().fail_put.insert(path.to_string());
    }

    /// PUT answers without an ETag.
    pub fn no_put_etag(&self) {
        self.lock().no_put_etag = true;
    }

    /// The listing of `folder` also shows an entry with this raw (still encoded) name.
    pub fn inject(&self, folder: &str, raw_name: &str) {
        self.lock()
            .extra
            .push((folder.to_string(), raw_name.to_string()));
    }

    /// Every request to the files answers 401, as for a wrong password.
    pub fn refuse_login(&self) {
        self.lock().refuse = true;
    }

    /// The person grants the login in the browser.
    pub fn grant(&self) {
        self.lock().granted = true;
    }
}

fn join(a: &str, b: &str) -> String {
    match a.is_empty() {
        true => b.to_string(),
        false => format!("{a}/{b}"),
    }
}

fn read_request(stream: &mut impl Read) -> Option<Req> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();

    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).ok()?;
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        let (name, value) = header.split_once(':')?;
        headers.insert(name.trim().to_lowercase(), value.trim().to_string());
    }

    let length: usize = headers
        .get("content-length")
        .map_or(0, |v| v.parse().unwrap_or(0));
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    Some(Req {
        method,
        path,
        if_match: headers.get("if-match").cloned(),
        if_none_match: headers.get("if-none-match").cloned(),
        body,
    })
}

type Answer = (u16, Vec<(&'static str, String)>, Vec<u8>);

fn plain(status: u16) -> Answer {
    (status, Vec::new(), Vec::new())
}

fn json(body: String) -> Answer {
    (
        200,
        vec![("Content-Type", "application/json".into())],
        body.into_bytes(),
    )
}

fn answer(shared: &Mutex<State>, base: &str, request: &Req) -> Answer {
    let mut state = shared.lock().unwrap();
    state.log.push(request.clone());
    let path = request.path.as_str();

    if path == "/index.php/login/v2" {
        return json(format!(
            r#"{{"login":"{base}/login/flow","poll":{{"token":"{LOGIN_TOKEN}","endpoint":"{base}/poll"}}}}"#
        ));
    }
    if path == "/poll" {
        let body =
            format!(r#"{{"server":"{base}","loginName":"anna","appPassword":"{APP_PASSWORD}"}}"#);
        return match state.granted {
            true => json(body),
            false => plain(404),
        };
    }
    if path.starts_with("/ocs/") {
        return json(r#"{"ocs":{"data":{"id":"anna"}}}"#.to_string());
    }
    let Some(rest) = path
        .strip_prefix(PREFIX)
        .or_else(|| path.strip_prefix("/dav"))
    else {
        return plain(404);
    };
    if state.refuse {
        return plain(401);
    }
    let rest = decode(rest.trim_end_matches('/'));

    match request.method.as_str() {
        "PROPFIND" => propfind(&state, &rest),
        "GET" => match state.files.get(&rest) {
            Some(file) => (200, Vec::new(), file.bytes.clone()),
            None => plain(404),
        },
        "PUT" => put(&mut state, &rest, request),
        "DELETE" => delete(&mut state, &rest, request),
        "MKCOL" => mkcol(&mut state, &rest),
        _ => plain(501),
    }
}

fn decode(path: &str) -> String {
    path.replace("%20", " ")
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(p, _)| p)
}

fn put(state: &mut State, path: &str, request: &Req) -> Answer {
    if !parent(path).is_empty() && !state.folders.contains(parent(path)) {
        return plain(409);
    }
    let existing = state.files.get(path).map(|f| f.etag.clone());
    let refused = state.fail_put.remove(path)
        || request.if_none_match.as_deref() == Some("*") && existing.is_some()
        || request.if_match.is_some() && request.if_match != existing;
    if refused {
        return plain(412);
    }

    let etag = state.put(path, &request.body);
    let headers = match state.no_put_etag {
        true => Vec::new(),
        false => vec![("ETag", etag)],
    };
    let status = if existing.is_some() { 204 } else { 201 };
    (status, headers, Vec::new())
}

fn delete(state: &mut State, path: &str, request: &Req) -> Answer {
    let Some(file) = state.files.get(path) else {
        return plain(404);
    };
    if request.if_match.as_ref().is_some_and(|m| *m != file.etag) {
        return plain(412);
    }
    state.files.remove(path);
    plain(204)
}

fn mkcol(state: &mut State, path: &str) -> Answer {
    if state.folders.contains(path) {
        return plain(405);
    }
    if !parent(path).is_empty() && !state.folders.contains(parent(path)) {
        return plain(409);
    }
    state.folders.insert(path.to_string());
    plain(201)
}

fn propfind(state: &State, folder: &str) -> Answer {
    if !folder.is_empty() && !state.folders.contains(folder) {
        return plain(404);
    }

    let mut xml = String::from(r#"<d:multistatus xmlns:d="DAV:">"#);
    xml.push_str(&entry(&format!("{PREFIX}{folder}/"), true, "", 0));
    for name in state.folders.iter().filter(|f| parent(f) == folder) {
        xml.push_str(&entry(&format!("{PREFIX}{name}/"), true, "", 0));
    }
    for (name, file) in state.files.iter().filter(|(f, _)| parent(f) == folder) {
        let size = file.bytes.len();
        xml.push_str(&entry(&format!("{PREFIX}{name}"), false, &file.etag, size));
    }
    for (_, raw) in state.extra.iter().filter(|(f, _)| f == folder) {
        xml.push_str(&entry(&format!("{PREFIX}{folder}/{raw}"), false, "", 0));
    }
    xml.push_str("</d:multistatus>");

    (
        207,
        vec![("Content-Type", "application/xml".into())],
        xml.into_bytes(),
    )
}

fn entry(href: &str, folder: bool, etag: &str, size: usize) -> String {
    let kind = if folder { "<d:collection/>" } else { "" };
    format!(
        "<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:resourcetype>{kind}</d:resourcetype>\
         <d:getetag>{etag}</d:getetag><d:getcontentlength>{size}</d:getcontentlength>\
         <d:getlastmodified>Tue, 15 Nov 1994 08:12:31 GMT</d:getlastmodified></d:prop></d:propstat></d:response>"
    )
}
