//! Nextcloud's Login Flow v2: the person logs in in the browser, Klappe gets an app password,
//! and never sees the real one.
//!
//! ```text
//! Login::start("cloud.example")  POST https://cloud.example/index.php/login/v2
//!                                ◀── {login: <page for the browser>, poll: {token, endpoint}}
//! (window opens browser_url())
//! poll(), every few seconds      POST <endpoint>  token=<token>
//!                                ◀── 404 not yet │ 200 {server, loginName, appPassword}
//!                                GET  <server>/ocs/v2.php/cloud/user   (as that login)
//!                                ◀── {ocs: {data: {id}}}
//! Account { url: <server>/remote.php/dav/files/<id>/, user: loginName, password: appPassword }
//! ```

use std::fmt;
use std::sync::Mutex;

use percent_encoding::utf8_percent_encode;
use serde::Deserialize;
use ureq::http::{Method, Request};
use ureq::Agent;

use crate::{agent, basic_auth, read_body, status, without_userinfo, Account, RemoteError, Trust};
use crate::{NOT_FOUND, OK, SEGMENT, UNAUTHORIZED};

const START_PATH: &str = "/index.php/login/v2";
const USER_PATH: &str = "/ocs/v2.php/cloud/user?format=json";
const DAV_FILES_PATH: &str = "/remote.php/dav/files/";
const HTTPS: &str = "https://";

/// Shown on the page where Nextcloud asks whether to grant access, and in its device list.
const USER_AGENT: &str = "Klappe";

/// A login begun on the server and waiting for the person in the browser.
pub struct Login {
    agent: Agent,
    browser: String,
    endpoint: String,
    token: String,
    /// Nextcloud forgets the login at the first granted poll; kept here until the account is
    /// built, so a failure after the grant can be retried instead of lost.
    granted: Mutex<Option<Granted>>,
}

/// Never prints the poll token: whoever has it gets the app password.
impl fmt::Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Login")
            .field("browser", &self.browser)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct Started {
    login: String,
    poll: Poll,
}

#[derive(Deserialize)]
struct Poll {
    token: String,
    endpoint: String,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Granted {
    server: String,
    login_name: String,
    app_password: String,
}

#[derive(Deserialize)]
struct Ocs {
    ocs: OcsBody,
}

#[derive(Deserialize)]
struct OcsBody {
    data: OcsUser,
}

#[derive(Deserialize)]
struct OcsUser {
    id: String,
}

impl Login {
    /// Asks `server` (`cloud.example`, `https://cloud.example/nextcloud`) to begin a login.
    /// Only HTTPS, and only the certificates `trust` names, as for `Client`.
    pub fn start(server: &str, roots_pem: &[u8], trust: Trust) -> Result<Self, RemoteError> {
        let base = server_base(server)?;
        let agent = agent(roots_pem, trust)?;

        let request = Request::builder()
            .method(Method::POST)
            .uri(format!("{base}{START_PATH}"))
            .header("User-Agent", USER_AGENT)
            // An empty body with its length, not chunked: some proxies refuse a chunked POST.
            .body(Vec::new())
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        let mut response = agent.run(request)?;
        if status(&response) != OK {
            return Err(RemoteError::Status {
                method: "POST",
                path: START_PATH.to_string(),
                status: status(&response),
            });
        }

        let started: Started = json(&read_body(&mut response)?)?;
        // The window opens this page in the browser: never a `file:` or other local address.
        https_only(&started.login)?;
        https_only(&started.poll.endpoint)?;
        Ok(Self {
            agent,
            browser: started.login,
            endpoint: started.poll.endpoint,
            token: started.poll.token,
            granted: Mutex::new(None),
        })
    }

    /// The page to open in the browser, always `https://`.
    pub fn browser_url(&self) -> &str {
        &self.browser
    }

    /// The account, once the person has granted access in the browser; `None` until then.
    /// Nextcloud keeps a login open for 20 minutes, then answers `None` for ever, so the caller
    /// gives up on its own clock. An error after the grant (the user lookup failed) keeps the
    /// grant: the next call retries only the lookup.
    pub fn poll(&self) -> Result<Option<Account>, RemoteError> {
        let kept = self.kept().clone();
        if let Some(granted) = kept {
            return self.account(granted).map(Some);
        }

        let body = format!("token={}", form_encoded(&self.token));
        let request = Request::builder()
            .method(Method::POST)
            .uri(&self.endpoint)
            .header("User-Agent", USER_AGENT)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body.into_bytes())
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        let mut response = self.agent.run(request)?;

        match status(&response) {
            OK => {}
            NOT_FOUND => return Ok(None),
            other => {
                return Err(RemoteError::Status {
                    method: "POST",
                    path: without_userinfo(&self.endpoint),
                    status: other,
                })
            }
        }
        let granted: Granted = json(&read_body(&mut response)?)?;
        *self.kept() = Some(granted.clone());
        self.account(granted).map(Some)
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, Option<Granted>> {
        self.granted.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The WebDAV address needs the user's id, which may differ from the name typed at login
    /// (an e-mail address, say).
    fn account(&self, granted: Granted) -> Result<Account, RemoteError> {
        https_only(&granted.server)?;
        let server = granted.server.trim_end_matches('/');
        let request = Request::builder()
            .method(Method::GET)
            .uri(format!("{server}{USER_PATH}"))
            .header("User-Agent", USER_AGENT)
            .header("OCS-APIRequest", "true")
            .header(
                "Authorization",
                basic_auth(&granted.login_name, &granted.app_password),
            )
            .body(())
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        let mut response = self.agent.run(request)?;

        match status(&response) {
            OK => {}
            UNAUTHORIZED => return Err(RemoteError::Login),
            other => {
                return Err(RemoteError::Status {
                    method: "GET",
                    path: USER_PATH.to_string(),
                    status: other,
                })
            }
        }
        let user: Ocs = json(&read_body(&mut response)?)?;
        let id = utf8_percent_encode(&user.ocs.data.id, SEGMENT);
        Ok(Account {
            url: format!("{server}{DAV_FILES_PATH}{id}/"),
            user: granted.login_name,
            password: granted.app_password,
        })
    }
}

/// `cloud.example/` → `https://cloud.example`; an `http://` address is refused, as is one
/// with a user in it.
pub(crate) fn server_base(server: &str) -> Result<String, RemoteError> {
    let server = server.trim();
    let rest = match server.split_once("://") {
        Some(_) if !server.starts_with(HTTPS) => {
            return Err(RemoteError::Address(without_userinfo(server)))
        }
        Some((_, rest)) => rest,
        None => server,
    };

    let rest = rest.trim_end_matches('/');
    let authority = rest.split('/').next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err(RemoteError::Address(without_userinfo(server)));
    }
    Ok(format!("{HTTPS}{rest}"))
}

fn https_only(url: &str) -> Result<(), RemoteError> {
    if url.starts_with(HTTPS) {
        return Ok(());
    }
    Err(RemoteError::Address(without_userinfo(url)))
}

fn json<T: for<'de> Deserialize<'de>>(bytes: &[u8]) -> Result<T, RemoteError> {
    serde_json::from_slice(bytes).map_err(|e| RemoteError::Answer(e.to_string()))
}

/// A form value: everything but letters, digits and `-._~` percent-encoded.
fn form_encoded(value: &str) -> String {
    const FORM: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~');
    utf8_percent_encode(value, FORM).to_string()
}
