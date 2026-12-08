//! The account of a project and Nextcloud's browser login.

use std::path::Path;

use serde::{Deserialize, Serialize};

use klappe_remote::{Login, Trust};

use crate::abgleich::problem::SyncProblem;
use crate::error::ServiceError;

/// The account of one project on this machine (D-73), without the password: the window keeps
/// that in the system's keystore under `key()` and hands it over when it connects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Konto {
    /// The WebDAV address, e.g. `https://cloud.example/remote.php/dav/files/anna/`.
    pub url: String,
    pub user: String,
    /// Names this project's account in the keystore: random, made with the account, so two
    /// projects on one server and user keep a password each (D-73) and it stays when the
    /// project's folder moves (the account file moves with it).
    id: String,
}

impl Konto {
    /// A new account of its own, with a key nobody else has.
    pub fn new(url: &str, user: &str) -> Self {
        Self {
            url: url.to_string(),
            user: user.to_string(),
            id: uuid::Uuid::new_v4().to_string(),
        }
    }

    /// What the window shows for the account: `anna@cloud.example` for
    /// `https://cloud.example/remote.php/dav/files/anna/`.
    pub fn label(&self) -> String {
        let rest = self
            .url
            .split_once("://")
            .map_or(&*self.url, |(_, rest)| rest);
        let host = rest.split('/').next().unwrap_or(rest);

        format!("{}@{host}", self.user)
    }

    /// The account's name in the system's keystore.
    pub fn key(&self) -> String {
        self.id.clone()
    }
}

/// The account of project `dir`; `None` if none is set up.
pub fn read_konto(dir: &Path) -> Result<Option<Konto>, ServiceError> {
    let file = klappe_store::konto_file(dir)?;
    let Some(bytes) = klappe_store::read_konto(&file)? else {
        return Ok(None);
    };

    serde_norway::from_slice(&bytes)
        .map(Some)
        .map_err(|e| SyncProblem::Konto(e.to_string()).into())
}

pub fn write_konto(dir: &Path, konto: &Konto) -> Result<(), ServiceError> {
    let text = serde_norway::to_string(konto).map_err(|e| SyncProblem::Konto(e.to_string()))?;

    Ok(klappe_store::write_konto(
        &klappe_store::konto_file(dir)?,
        text.as_bytes(),
    )?)
}

/// Forgets the account of project `dir` and its sync state: the project is local again.
pub fn remove_konto(dir: &Path) -> Result<(), ServiceError> {
    klappe_store::remove_konto(&klappe_store::konto_file(dir)?)?;
    klappe_store::remove_state(&klappe_store::state_file(dir)?)?;

    Ok(())
}

/// A Nextcloud login begun on the server, waiting for the person in the browser.
#[derive(Debug)]
pub struct NextcloudLogin(Login);

impl NextcloudLogin {
    /// Asks `server` (`cloud.example`) to begin a login, trusting the system's certificates.
    pub fn start(server: &str) -> Result<Self, ServiceError> {
        let roots = klappe_remote::system_roots()?;

        Self::with_roots(server, &roots)
    }

    /// Like `start`, trusting the PEM `roots_pem` instead of the system's certificates: for
    /// tests against a server with a CA of its own.
    #[doc(hidden)]
    pub fn with_roots(server: &str, roots_pem: &[u8]) -> Result<Self, ServiceError> {
        Ok(Self(Login::start(server, roots_pem, Trust::Roots)?))
    }

    /// The page to open in the browser.
    pub fn browser_url(&self) -> &str {
        self.0.browser_url()
    }

    /// The account and its app password once the person has granted access; `None` until then.
    pub fn poll(&self) -> Result<Option<(Konto, String)>, ServiceError> {
        let Some(account) = self.0.poll()? else {
            return Ok(None);
        };
        let konto = Konto::new(&account.url, &account.user);

        Ok(Some((konto, account.password)))
    }
}
