//! The account of this machine and Nextcloud's browser login.

use serde::{Deserialize, Serialize};

use klappe_remote::{Login, Trust};

use crate::abgleich::problem::SyncProblem;
use crate::error::ServiceError;

/// The account of this machine, without the password: the window keeps that in the system's
/// keystore and hands it over when it connects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Konto {
    /// The WebDAV address, e.g. `https://cloud.example/remote.php/dav/files/anna/`.
    pub url: String,
    pub user: String,
}

/// The account of this machine; `None` if none is set up.
pub fn read_konto() -> Result<Option<Konto>, ServiceError> {
    let file = klappe_store::konto_file()?;
    let Some(bytes) = klappe_store::read_konto(&file)? else {
        return Ok(None);
    };

    serde_norway::from_slice(&bytes)
        .map(Some)
        .map_err(|e| SyncProblem::Konto(e.to_string()).into())
}

pub fn write_konto(konto: &Konto) -> Result<(), ServiceError> {
    let text = serde_norway::to_string(konto).map_err(|e| SyncProblem::Konto(e.to_string()))?;

    Ok(klappe_store::write_konto(
        &klappe_store::konto_file()?,
        text.as_bytes(),
    )?)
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
        let konto = Konto {
            url: account.url,
            user: account.user,
        };

        Ok(Some((konto, account.password)))
    }
}
