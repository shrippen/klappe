//! Requests against a small HTTPS server on localhost with its own test CA.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};

use super::*;

/// One request as the server saw it.
#[derive(Debug, Clone)]
struct Seen {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Seen {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

type Answer = fn(&Seen) -> (u16, Vec<u8>);
/// An answer with extra response headers.
type Headed = fn(&Seen) -> (u16, Vec<(&'static str, &'static str)>, Vec<u8>);

struct Server {
    url: String,
    ca: Vec<u8>,
    seen: Arc<Mutex<Vec<Seen>>>,
}

/// A test CA, a certificate for `localhost` signed by it, and the CA as PEM.
fn certificates() -> (CertificateDer<'static>, PrivateKeyDer<'static>, Vec<u8>) {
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

/// Serves every connection with `answer`, one request each, and records what came.
fn serve(answer: Answer) -> Server {
    serve_inner(Box::new(move |r| {
        let (status, body) = answer(r);
        (status, Vec::new(), body)
    }))
}

/// Like `serve`, with response headers.
fn serve_headed(answer: Headed) -> Server {
    serve_inner(Box::new(move |r| {
        let (status, headers, body) = answer(r);
        (status, headers, body)
    }))
}

type Inner = Box<dyn Fn(&Seen) -> (u16, Vec<(&'static str, &'static str)>, Vec<u8>) + Send>;

fn serve_inner(answer: Inner) -> Server {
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
    let seen = Arc::new(Mutex::new(Vec::new()));

    let log = Arc::clone(&seen);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let conn = ServerConnection::new(Arc::clone(&config)).unwrap();
            let mut tls = StreamOwned::new(conn, stream);
            let Some(request) = read_request(&mut tls) else {
                continue;
            };
            log.lock().unwrap().push(request.clone());

            let (status, extra, body) = answer(&request);
            let extra: String = extra.iter().map(|(n, v)| format!("{n}: {v}\r\n")).collect();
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

    Server {
        url: format!("https://localhost:{port}/dav/"),
        ca,
        seen,
    }
}

fn read_request(stream: &mut impl Read) -> Option<Seen> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();

    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).ok()?;
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        let (name, value) = header.split_once(':')?;
        headers.push((name.trim().to_string(), value.trim().to_string()));
    }

    let mut seen = Seen {
        method,
        path,
        headers,
        body: Vec::new(),
    };
    let length: usize = seen
        .header("content-length")
        .map_or(0, |v| v.parse().unwrap_or(0));
    seen.body = vec![0; length];
    reader.read_exact(&mut seen.body).ok()?;
    Some(seen)
}

fn client(server: &Server) -> Client {
    let account = Account {
        url: server.url.clone(),
        user: "anna".into(),
        password: "geheim".into(),
    };
    Client::new(&account, &server.ca, Trust::Roots).unwrap()
}

fn seen(server: &Server) -> Vec<Seen> {
    server.seen.lock().unwrap().clone()
}

#[test]
fn get_fetches_bytes_with_login_and_encoded_path() {
    let server = serve(|_| (200, b"takes: []".to_vec()));

    let bytes = client(&server).get("Film 1/a.yaml").unwrap();

    assert_eq!(bytes, Some(b"takes: []".to_vec()));
    let request = &seen(&server)[0];
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, "/dav/Film%201/a.yaml");
    // "anna:geheim" in Base64.
    assert_eq!(
        request.header("authorization"),
        Some("Basic YW5uYTpnZWhlaW0=")
    );
}

#[test]
fn get_of_missing_file_is_none() {
    let server = serve(|_| (404, Vec::new()));

    assert_eq!(client(&server).get("x.yaml").unwrap(), None);
}

#[test]
fn refused_login_is_named() {
    let server = serve(|_| (401, Vec::new()));

    let result = client(&server).get("x.yaml");

    assert!(matches!(result, Err(RemoteError::Login)));
}

#[test]
fn other_status_is_an_error() {
    let server = serve(|_| (500, Vec::new()));

    let result = client(&server).put("x.yaml", b"a", Condition::Any);

    assert!(matches!(
        result,
        Err(RemoteError::Status { status: 500, .. })
    ));
}

#[test]
fn put_sends_the_bytes() {
    let server = serve(|_| (201, Vec::new()));

    client(&server)
        .put("unterwegs/vfx/g1.yaml", b"takes: []", Condition::Any)
        .unwrap();

    let request = &seen(&server)[0];
    assert_eq!(request.method, "PUT");
    assert_eq!(request.path, "/dav/unterwegs/vfx/g1.yaml");
    assert_eq!(request.body, b"takes: []");
}

#[test]
fn make_folder_makes_each_level_and_accepts_existing() {
    // The first level exists already (405), the second is new (201).
    let server = serve(|r| match r.path.as_str() {
        "/dav/unterwegs/" => (405, Vec::new()),
        _ => (201, Vec::new()),
    });

    client(&server).make_folder("unterwegs/vfx").unwrap();

    let paths: Vec<(String, String)> = seen(&server)
        .into_iter()
        .map(|r| (r.method, r.path))
        .collect();
    assert_eq!(
        paths,
        vec![
            ("MKCOL".to_string(), "/dav/unterwegs/".to_string()),
            ("MKCOL".to_string(), "/dav/unterwegs/vfx/".to_string()),
        ]
    );
}

#[test]
fn list_reads_the_folder() {
    let server = serve(|_| {
        let xml = r#"<d:multistatus xmlns:d="DAV:">
<d:response><d:href>/dav/unterwegs/vfx/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
<d:response><d:href>/dav/unterwegs/vfx/g1.yaml</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response>
</d:multistatus>"#;
        (207, xml.as_bytes().to_vec())
    });

    let entries = client(&server).list("unterwegs/vfx").unwrap();

    assert_eq!(
        entries,
        Some(vec![Entry {
            name: "g1.yaml".into(),
            kind: EntryKind::File,
            etag: String::new(),
            size: None,
            modified: String::new(),
        }])
    );
    let request = &seen(&server)[0];
    assert_eq!(request.method, "PROPFIND");
    assert_eq!(request.path, "/dav/unterwegs/vfx/");
    assert_eq!(request.header("depth"), Some("1"));
}

#[test]
fn list_of_missing_folder_is_none() {
    let server = serve(|_| (404, Vec::new()));

    assert_eq!(client(&server).list("unterwegs").unwrap(), None);
}

#[test]
fn certificate_not_handed_over_is_refused() {
    let server = serve(|_| (200, Vec::new()));
    let (_, _, other_ca) = certificates();
    let account = Account {
        url: server.url.clone(),
        user: "anna".into(),
        password: "geheim".into(),
    };

    let result = Client::new(&account, &other_ca, Trust::Roots)
        .unwrap()
        .get("x.yaml");

    assert!(matches!(result, Err(RemoteError::Network(_))));
    assert!(seen(&server).is_empty());
}

#[cfg(debug_assertions)]
#[test]
fn any_trust_takes_a_certificate_not_handed_over() {
    let server = serve(|_| (200, b"da".to_vec()));
    let account = Account {
        url: server.url.clone(),
        user: "anna".into(),
        password: "geheim".into(),
    };

    let got = Client::new(&account, b"", Trust::Any)
        .unwrap()
        .get("x.yaml");

    assert_eq!(got.unwrap(), Some(b"da".to_vec()));
}

#[test]
fn plain_http_and_missing_certificates_are_refused() {
    let account = Account {
        url: "http://h.example/dav/".into(),
        user: "anna".into(),
        password: "geheim".into(),
    };
    let https = Account {
        url: "https://h.example/dav/".into(),
        ..account.clone()
    };

    assert!(matches!(
        Client::new(&account, b"", Trust::Roots),
        Err(RemoteError::Address(_))
    ));
    assert!(matches!(
        Client::new(&https, b"no certificate", Trust::Roots),
        Err(RemoteError::NoCertificates)
    ));
}

#[test]
fn debug_never_shows_the_password() {
    let account = Account {
        url: "https://h.example/dav/".into(),
        user: "anna".into(),
        password: "geheim".into(),
    };
    let (_, _, ca) = certificates();
    let client = Client::new(&account, &ca, Trust::Roots).unwrap();

    let printed = format!("{account:?} {client:?}");

    assert!(!printed.contains("geheim"));
    assert!(!printed.contains("YW5uYTpnZWhlaW0"));
}

#[test]
fn get_reads_files_over_ten_megabytes() {
    // ureq stops reading at 10 MB unless told otherwise.
    let server = serve(|_| (200, vec![b'a'; 11 * 1024 * 1024]));

    let bytes = client(&server).get("big.yaml").unwrap();

    assert_eq!(bytes.map(|b| b.len()), Some(11 * 1024 * 1024));
}

#[test]
fn redirect_is_an_error_not_followed() {
    // A followed 301 turns PUT into GET; the upload would be lost silently.
    let server = serve(|r| match r.method.as_str() {
        "PUT" => (301, Vec::new()),
        _ => (200, Vec::new()),
    });

    let result = client(&server).put("x.yaml", b"a", Condition::Any);

    assert!(matches!(
        result,
        Err(RemoteError::Status { status: 301, .. })
    ));
    assert_eq!(seen(&server).len(), 1);
}

/// A project folder: one file, a folder with one file, and a folder to skip.
fn tree_answer(request: &Seen) -> (u16, Vec<u8>) {
    let folder = |href: &str| {
        format!("<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>")
    };
    let file = |href: &str| {
        format!("<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response>")
    };
    let listing = |responses: Vec<String>| {
        let xml = format!(
            r#"<d:multistatus xmlns:d="DAV:">{}</d:multistatus>"#,
            responses.concat()
        );
        (207, xml.into_bytes())
    };

    match (request.method.as_str(), request.path.as_str()) {
        ("PROPFIND", "/dav/Film%201.klappe/") => listing(vec![
            folder("/dav/Film%201.klappe/"),
            file("/dav/Film%201.klappe/projekt.toml"),
            folder("/dav/Film%201.klappe/szenen/"),
            folder("/dav/Film%201.klappe/bilder/"),
        ]),
        ("PROPFIND", "/dav/Film%201.klappe/szenen/") => listing(vec![
            folder("/dav/Film%201.klappe/szenen/"),
            file("/dav/Film%201.klappe/szenen/a.json"),
        ]),
        ("GET", "/dav/Film%201.klappe/projekt.toml") => (200, b"P".to_vec()),
        ("GET", "/dav/Film%201.klappe/szenen/a.json") => (200, b"A".to_vec()),
        _ => (404, Vec::new()),
    }
}

#[test]
fn fetch_tree_gets_every_file_below_but_skipped_ones() {
    let server = serve(tree_answer);

    let mut files = client(&server)
        .fetch_tree("Film 1.klappe", |path| path == "bilder")
        .unwrap()
        .unwrap();

    files.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(
        files,
        vec![
            Fetched {
                path: "projekt.toml".into(),
                bytes: b"P".to_vec()
            },
            Fetched {
                path: "szenen/a.json".into(),
                bytes: b"A".to_vec()
            },
        ]
    );
    let bilder = seen(&server).iter().any(|s| s.path.contains("bilder"));
    assert!(!bilder, "a skipped folder is never listed");
}

#[test]
fn fetch_tree_of_missing_folder_is_none() {
    let server = serve(tree_answer);

    assert_eq!(
        client(&server).fetch_tree("Fehlt", |_| false).unwrap(),
        None
    );
}

/// A 207 answer that names `href` inside the listed folder `/dav/a/`.
fn listing_with(href: &str) -> (u16, Vec<u8>) {
    let xml = format!(
        r#"<d:multistatus xmlns:d="DAV:">
<d:response><d:href>/dav/a/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response>
</d:multistatus>"#
    );
    (207, xml.into_bytes())
}

#[test]
fn list_refuses_names_that_leave_the_folder() {
    // Dot names, a separator hidden in one name, backslashes, a control character.
    let hrefs: [Answer; 6] = [
        |_| listing_with("/dav/a/%2E%2E"),
        |_| listing_with("/dav/a/%2e"),
        |_| listing_with("/dav/a/..%5C..%5Cevil.txt"),
        |_| listing_with("/dav/a/x%2Fy"),
        |_| listing_with("/dav/a/x%0Ay"),
        |_| listing_with("/dav/a/.."),
    ];

    for answer in hrefs {
        let server = serve(answer);

        let result = client(&server).list("a");

        assert!(matches!(result, Err(RemoteError::Answer(_))), "{result:?}");
    }
}

#[test]
fn fetch_tree_refuses_names_that_leave_the_folder() {
    let server = serve(|_| listing_with("/dav/a/..%5Cevil.txt"));

    let result = client(&server).fetch_tree("a", |_| false);

    assert!(matches!(result, Err(RemoteError::Answer(_))), "{result:?}");
    assert_eq!(seen(&server).len(), 1, "nothing fetched after the listing");
}

#[test]
fn paths_that_leave_the_account_are_refused_unsent() {
    let server = serve(|_| (200, b"x".to_vec()));
    let client = client(&server);

    for path in ["a/../../b", "..", "./a", "a\\b", "a/b\nc"] {
        assert!(
            matches!(client.get(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
        assert!(
            matches!(client.list(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
        assert!(
            matches!(client.make_folder(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
    }

    assert!(seen(&server).is_empty());
}

#[test]
fn list_reads_etag_size_and_date_and_asks_for_them() {
    let server = serve(|_| {
        let xml = r#"<d:multistatus xmlns:d="DAV:">
<d:response><d:href>/dav/a/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
<d:response><d:href>/dav/a/g1.yaml</d:href><d:propstat><d:prop><d:resourcetype/>
<d:getetag>&quot;abc123&quot;</d:getetag><d:getcontentlength>42</d:getcontentlength>
<d:getlastmodified>Tue, 15 Nov 1994 08:12:31 GMT</d:getlastmodified></d:prop></d:propstat></d:response>
<d:response><d:href>/dav/a/g2.yaml</d:href><d:propstat><d:prop><d:resourcetype/><d:getetag/></d:prop></d:propstat></d:response>
</d:multistatus>"#;
        (207, xml.as_bytes().to_vec())
    });

    let entries = client(&server).list("a").unwrap().unwrap();

    assert_eq!(entries[0].etag, "\"abc123\"");
    assert_eq!(entries[0].size, Some(42));
    assert_eq!(entries[0].modified, "Tue, 15 Nov 1994 08:12:31 GMT");
    assert_eq!(entries[1].etag, "");
    assert_eq!(entries[1].size, None);
    assert_eq!(entries[1].modified, "");
    let body = String::from_utf8(seen(&server)[0].body.clone()).unwrap();
    for property in ["getetag", "getcontentlength", "getlastmodified"] {
        assert!(body.contains(property), "{property}");
    }
}

#[test]
fn put_returns_the_new_etag() {
    let server = serve_headed(|_| (201, vec![("ETag", "\"v2\"")], Vec::new()));

    let etag = client(&server).put("a.yaml", b"x", Condition::Any).unwrap();

    assert_eq!(etag, Some("\"v2\"".to_string()));
    assert_eq!(seen(&server)[0].header("if-match"), None);
    assert_eq!(seen(&server)[0].header("if-none-match"), None);
}

#[test]
fn put_without_etag_in_answer_gives_none() {
    let server = serve(|_| (204, Vec::new()));

    assert_eq!(
        client(&server).put("a.yaml", b"x", Condition::Any).unwrap(),
        None
    );
}

#[test]
fn put_if_match_and_if_new_send_their_condition() {
    let server = serve(|_| (204, Vec::new()));
    let client = client(&server);

    client
        .put("a.yaml", b"x", Condition::IfMatch("\"v1\"".into()))
        .unwrap();
    client.put("b.yaml", b"x", Condition::IfNew).unwrap();

    let all = seen(&server);
    assert_eq!(all[0].header("if-match"), Some("\"v1\""));
    assert_eq!(all[1].header("if-none-match"), Some("*"));
}

#[test]
fn put_of_a_changed_file_is_changed_not_status() {
    let server = serve(|_| (412, Vec::new()));
    let client = client(&server);

    let match_ = client.put("a.yaml", b"x", Condition::IfMatch("\"v1\"".into()));
    let new = client.put("a.yaml", b"x", Condition::IfNew);

    assert!(
        matches!(match_, Err(RemoteError::Changed { .. })),
        "{match_:?}"
    );
    assert!(matches!(new, Err(RemoteError::Changed { .. })), "{new:?}");
}

#[test]
fn delete_sends_if_match_and_takes_gone_as_done() {
    let server = serve(|r| match r.path.as_str() {
        "/dav/gone.yaml" => (404, Vec::new()),
        _ => (204, Vec::new()),
    });
    let client = client(&server);

    client.delete("a.yaml", Some("\"v1\"")).unwrap();
    client.delete("b.yaml", None).unwrap();
    client.delete("gone.yaml", None).unwrap();

    let all = seen(&server);
    assert_eq!(all[0].method, "DELETE");
    assert_eq!(all[0].path, "/dav/a.yaml");
    assert_eq!(all[0].header("if-match"), Some("\"v1\""));
    assert_eq!(all[1].header("if-match"), None);
}

#[test]
fn delete_of_a_changed_file_is_changed_and_others_are_status() {
    let changed = serve(|_| (412, Vec::new()));
    let broken = serve(|_| (500, Vec::new()));

    let first = client(&changed).delete("a.yaml", Some("\"v1\""));
    let second = client(&broken).delete("a.yaml", None);

    assert!(
        matches!(first, Err(RemoteError::Changed { .. })),
        "{first:?}"
    );
    assert!(matches!(
        second,
        Err(RemoteError::Status { status: 500, .. })
    ));
}

#[test]
fn address_user_info_is_in_no_error_and_no_debug() {
    let account = |url: &str| Account {
        url: url.into(),
        user: "anna".into(),
        password: "geheim".into(),
    };
    let (_, _, ca) = certificates();
    let http = account("http://anna:geheim@h.example/dav/");
    let https = account("https://anna:geheim@127.0.0.1:1/dav/");

    let refused = Client::new(&http, &ca, Trust::Roots).unwrap_err();
    let client = Client::new(&https, &ca, Trust::Roots).unwrap();
    let unreachable = client.get("x.yaml").unwrap_err();

    let printed =
        format!("{refused} {refused:?} {unreachable} {unreachable:?} {https:?} {client:?}");
    assert!(!printed.contains("geheim"), "{printed}");
    assert!(printed.contains("h.example"));
}

#[test]
fn list_refuses_names_that_leave_the_folder_on_windows() {
    let hrefs: [Answer; 8] = [
        |_| listing_with("/dav/a/C%3Aevil"),
        |_| listing_with("/dav/a/x.txt%3Aads"),
        |_| listing_with("/dav/a/CON"),
        |_| listing_with("/dav/a/nul.txt"),
        |_| listing_with("/dav/a/LPT9.yaml"),
        |_| listing_with("/dav/a/x."),
        |_| listing_with("/dav/a/x%20"),
        |_| listing_with("/dav/a/x%3Ay%2A"),
    ];

    for answer in hrefs {
        let server = serve(answer);

        let result = client(&server).list("a");

        assert!(matches!(result, Err(RemoteError::Answer(_))), "{result:?}");
    }
}

#[test]
fn list_refuses_wildcards_but_not_lookalikes() {
    let bad: [Answer; 5] = [
        |_| listing_with("/dav/a/x%2Ay"),
        |_| listing_with("/dav/a/x%3Cy"),
        |_| listing_with("/dav/a/x%22y"),
        |_| listing_with("/dav/a/x%7Cy"),
        |_| listing_with("/dav/a/x%3Fy"),
    ];
    for answer in bad {
        let server = serve(answer);

        let result = client(&server).list("a");

        assert!(matches!(result, Err(RemoteError::Answer(_))), "{result:?}");
    }

    let server = serve(|_| listing_with("/dav/a/console.yaml"));

    assert!(client(&server).list("a").is_ok());
}

#[test]
fn windows_paths_are_refused_unsent() {
    let server = serve(|_| (200, b"x".to_vec()));
    let client = client(&server);

    for path in [
        "C:evil",
        "a/x.txt:ads",
        "CON",
        "a/aux.yaml",
        "a/COM1",
        "a/x.",
        "a/x ",
    ] {
        assert!(
            matches!(client.get(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
    }

    assert!(seen(&server).is_empty());
}

#[test]
fn files_need_a_name_and_no_trailing_slash() {
    let server = serve(|_| (200, b"x".to_vec()));
    let client = client(&server);

    for path in ["", "/", "a/", "//"] {
        assert!(
            matches!(client.get(path), Err(RemoteError::Path(_))),
            "{path:?}"
        );
        assert!(
            matches!(
                client.put(path, b"x", Condition::Any),
                Err(RemoteError::Path(_))
            ),
            "{path:?}"
        );
        assert!(
            matches!(client.delete(path, None), Err(RemoteError::Path(_))),
            "{path:?}"
        );
    }

    assert!(seen(&server).is_empty());
}

#[test]
fn list_refuses_bytes_that_are_not_utf8() {
    // An overlong `..` that a lossy decoding would turn into replacement characters.
    let server = serve(|_| listing_with("/dav/a/%C0%AE%C0%AE"));

    let result = client(&server).list("a");

    assert!(matches!(result, Err(RemoteError::Answer(_))), "{result:?}");
}
