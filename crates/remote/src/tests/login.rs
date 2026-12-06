//! Nextcloud's Login Flow v2 against the test server.

use super::*;

/// `https://localhost:<port>`, the server without the WebDAV path of `serve`.
fn base(server: &Server) -> String {
    server.url.trim_end_matches("/dav/").to_string()
}

fn host(seen: &Seen) -> String {
    format!("https://{}", seen.header("Host").unwrap())
}

/// The whole flow: start, granted, the user id; tokens with characters a form must encode.
fn nextcloud(seen: &Seen) -> (u16, Vec<u8>) {
    let json = match (seen.method.as_str(), seen.path.as_str()) {
        ("POST", "/index.php/login/v2") => format!(
            r#"{{"poll":{{"token":"t+k/1=","endpoint":"{0}/login/v2/poll"}},"login":"{0}/login/v2/flow/abc"}}"#,
            host(seen)
        ),
        ("POST", "/login/v2/poll") if seen.body == b"token=t%2Bk%2F1%3D" => format!(
            r#"{{"server":"{}","loginName":"anna@example.org","appPassword":"app-geheim"}}"#,
            host(seen)
        ),
        ("GET", "/ocs/v2.php/cloud/user?format=json") => {
            r#"{"ocs":{"meta":{"status":"ok"},"data":{"id":"anna 1","display-name":"Anna"}}}"#
                .into()
        }
        _ => return (404, Vec::new()),
    };
    (200, json.into_bytes())
}

#[test]
fn start_hands_back_the_browser_page() {
    let server = serve(nextcloud);
    let login = Login::start(&base(&server), &server.ca, Trust::Roots).unwrap();

    assert_eq!(
        login.browser_url(),
        format!("{}/login/v2/flow/abc", base(&server))
    );
    let first = &seen(&server)[0];
    assert_eq!(first.method, "POST");
    assert_eq!(first.header("User-Agent"), Some("Klappe"));
    assert_eq!(first.header("Content-Length"), Some("0"));
}

#[test]
fn poll_gives_the_account_with_the_user_id() {
    let server = serve(nextcloud);
    let login = Login::start(&base(&server), &server.ca, Trust::Roots).unwrap();
    let account = login.poll().unwrap().unwrap();

    assert_eq!(
        account.url,
        format!("{}/remote.php/dav/files/anna%201/", base(&server))
    );
    assert_eq!(account.user, "anna@example.org");
    assert_eq!(account.password, "app-geheim");

    let user = seen(&server).into_iter().last().unwrap();
    assert_eq!(user.header("OCS-APIRequest"), Some("true"));
    assert_eq!(
        user.header("Authorization"),
        Some(basic_auth("anna@example.org", "app-geheim").as_str())
    );
}

#[test]
fn poll_is_none_until_granted() {
    let server = serve(|seen| match seen.path.as_str() {
        "/index.php/login/v2" => nextcloud(seen),
        _ => (404, Vec::new()),
    });
    let login = Login::start(&base(&server), &server.ca, Trust::Roots).unwrap();

    assert!(login.poll().unwrap().is_none());
}

#[test]
fn a_browser_page_that_is_not_https_is_refused() {
    let server = serve(|_| {
        let json =
            r#"{"poll":{"token":"t","endpoint":"https://h/poll"},"login":"file:///etc/passwd"}"#;
        (200, json.as_bytes().to_vec())
    });

    let err = Login::start(&base(&server), &server.ca, Trust::Roots).unwrap_err();
    assert!(matches!(err, RemoteError::Address(_)), "{err:?}");
}

#[test]
fn a_granted_server_that_is_not_https_is_refused() {
    let server = serve(|seen| match seen.path.as_str() {
        "/index.php/login/v2" => nextcloud(seen),
        _ => {
            let json = r#"{"server":"http://h","loginName":"a","appPassword":"p"}"#;
            (200, json.as_bytes().to_vec())
        }
    });
    let login = Login::start(&base(&server), &server.ca, Trust::Roots).unwrap();

    let err = login.poll().unwrap_err();
    assert!(matches!(err, RemoteError::Address(_)), "{err:?}");
    // Nothing went to the plain address.
    assert_eq!(seen(&server).len(), 2);
}

#[test]
fn plain_http_and_users_in_the_address_are_refused_unsent() {
    let (_, _, ca) = certificates();
    for server in [
        "http://cloud.example",
        "https://anna:pw@cloud.example",
        "",
        "https://",
    ] {
        let err = Login::start(server, &ca, Trust::Roots).unwrap_err();
        assert!(matches!(err, RemoteError::Address(_)), "{server}: {err:?}");
    }
}

#[test]
fn a_bare_host_gets_https() {
    assert_eq!(
        crate::login::server_base(" cloud.example/nc/ ").unwrap(),
        "https://cloud.example/nc"
    );
}

#[test]
fn debug_never_shows_the_poll_token() {
    let server = serve(nextcloud);
    let login = Login::start(&base(&server), &server.ca, Trust::Roots).unwrap();

    assert!(!format!("{login:?}").contains("t+k/1="));
}

#[cfg(feature = "system-roots")]
#[test]
fn pem_of_reads_back_as_the_same_certificate() {
    let (cert, _, _) = certificates();
    let pem = crate::roots::pem_of(&cert);

    let back: Vec<_> = parse_pem(&pem).collect();
    assert_eq!(back.len(), 1);
    assert!(matches!(&back[0], Ok(PemItem::Certificate(c)) if c.der() == cert.as_ref()));
}

/// Nextcloud forgets a login at the first granted poll: a failure after that must not lose it.
#[test]
fn a_failure_after_the_grant_keeps_the_login() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static FAILED_ONCE: AtomicBool = AtomicBool::new(false);
    static GRANTED_ONCE: AtomicBool = AtomicBool::new(false);

    let server = serve(|seen| match seen.path.as_str() {
        "/login/v2/poll" if GRANTED_ONCE.swap(true, Ordering::SeqCst) => (404, Vec::new()),
        "/ocs/v2.php/cloud/user?format=json" if !FAILED_ONCE.swap(true, Ordering::SeqCst) => {
            (503, Vec::new())
        }
        _ => nextcloud(seen),
    });
    let login = Login::start(&base(&server), &server.ca, Trust::Roots).unwrap();

    assert!(login.poll().is_err());
    let account = login.poll().unwrap().expect("the granted login is kept");
    assert_eq!(account.password, "app-geheim");
}
