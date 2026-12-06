//! The certificates this system trusts, as the PEM `Client::new` and `Login::start` take.
//! On Android the app hands its own over; this is for the desktop.

use base64::Engine as _;

use crate::RemoteError;

const PEM_LINE: usize = 64;

/// Every root certificate of the system store (on Linux the bundle `openssl` would read), as
/// PEM. `NoCertificates` if there is none, so a sync never runs trusting nothing.
pub fn system_roots() -> Result<Vec<u8>, RemoteError> {
    let found = rustls_native_certs::load_native_certs();
    if found.certs.is_empty() {
        return Err(RemoteError::NoCertificates);
    }

    let mut pem = Vec::new();
    for cert in &found.certs {
        pem.extend(pem_of(cert));
    }
    Ok(pem)
}

/// DER → `-----BEGIN CERTIFICATE-----`, base64 in lines of 64 (RFC 7468).
pub(crate) fn pem_of(der: &[u8]) -> Vec<u8> {
    let text = base64::engine::general_purpose::STANDARD.encode(der);
    let mut pem = String::from("-----BEGIN CERTIFICATE-----\n");
    for line in text.as_bytes().chunks(PEM_LINE) {
        pem.push_str(std::str::from_utf8(line).unwrap_or_default());
        pem.push('\n');
    }
    pem.push_str("-----END CERTIFICATE-----\n");
    pem.into_bytes()
}
