//! The app password of a sync account (D-73), in the system's keystore: Secret Service or
//! KWallet on Linux, the stores of Windows and macOS. It lives nowhere else: in no file, log,
//! error text or property.

use keyring::Entry;

/// The service name every entry is filed under.
const SERVICE: &str = "Klappe";

fn entry(key: &str) -> Result<Entry, keyring::Error> {
    Entry::new(SERVICE, key)
}

/// Keeps `password` under `key`, replacing an earlier one.
pub fn save(key: &str, password: &str) -> Result<(), keyring::Error> {
    put(&entry(key)?, password)
}

/// The password under `key`; `None` when there is none or the store cannot be read.
pub fn load(key: &str) -> Option<String> {
    fetch(&entry(key).ok()?)
}

/// Removes the password under `key`; none there is fine.
pub fn forget(key: &str) -> Result<(), keyring::Error> {
    drop_from(&entry(key)?)
}

fn put(entry: &Entry, password: &str) -> Result<(), keyring::Error> {
    entry.set_password(password)
}

fn fetch(entry: &Entry) -> Option<String> {
    entry.get_password().ok()
}

fn drop_from(entry: &Entry) -> Result<(), keyring::Error> {
    match entry.delete_credential() {
        Err(keyring::Error::NoEntry) => Ok(()),
        other => other,
    }
}

/// Makes every entry of this process a mock: tests never touch the real store.
#[cfg(test)]
pub fn use_mock() {
    keyring::set_default_credential_builder(keyring::mock::default_credential_builder());
}

#[cfg(test)]
mod tests {
    use super::*;

    // A mock entry keeps its password for itself, so one entry stands for the round trip.
    fn mock_entry() -> Entry {
        use_mock();
        entry("anna@cloud.example").unwrap()
    }

    #[test]
    fn a_saved_password_is_loaded() {
        let e = mock_entry();

        put(&e, "app-pass").unwrap();

        assert_eq!(fetch(&e).as_deref(), Some("app-pass"));
    }

    #[test]
    fn nothing_saved_loads_none() {
        let e = mock_entry();

        assert_eq!(fetch(&e), None);
    }

    #[test]
    fn a_forgotten_password_is_gone_and_forgetting_twice_is_fine() {
        let e = mock_entry();
        put(&e, "app-pass").unwrap();

        drop_from(&e).unwrap();
        drop_from(&e).unwrap();

        assert_eq!(fetch(&e), None);
    }

    #[test]
    fn the_public_calls_work_on_the_mock() {
        use_mock();

        assert!(save("k", "p").is_ok());
        assert_eq!(load("never-saved"), None);
        assert!(forget("k").is_ok());
    }
}
