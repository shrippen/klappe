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
    entry(key)?.set_password(password)
}

/// The password under `key`; `None` when there is none or the store cannot be read.
pub fn load(key: &str) -> Option<String> {
    entry(key).ok()?.get_password().ok()
}

/// Removes the password under `key`; none there is fine.
pub fn forget(key: &str) -> Result<(), keyring::Error> {
    match entry(key)?.delete_credential() {
        Err(keyring::Error::NoEntry) => Ok(()),
        other => other,
    }
}

/// Makes every entry of this process a store in memory: tests never touch the real one.
#[cfg(test)]
pub(crate) fn use_mock() {
    mock::install();
}

/// A store that keeps what is saved, one password per service and user, as the system's does.
/// The mock of `keyring` keeps one password per entry, which cannot show two entries meeting,
/// and a builder set once serves every test of the process.
#[cfg(test)]
mod mock {
    use keyring::credential::{
        Credential, CredentialApi, CredentialBuilderApi, CredentialPersistence,
    };
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};

    fn store() -> &'static Mutex<HashMap<String, Vec<u8>>> {
        static STORE: OnceLock<Mutex<HashMap<String, Vec<u8>>>> = OnceLock::new();
        STORE.get_or_init(Default::default)
    }

    #[derive(Debug)]
    struct Slot(String);

    impl CredentialApi for Slot {
        fn set_secret(&self, secret: &[u8]) -> keyring::Result<()> {
            store()
                .lock()
                .unwrap()
                .insert(self.0.clone(), secret.to_vec());
            Ok(())
        }

        fn get_secret(&self) -> keyring::Result<Vec<u8>> {
            let found = store().lock().unwrap().get(&self.0).cloned();
            found.ok_or(keyring::Error::NoEntry)
        }

        fn delete_credential(&self) -> keyring::Result<()> {
            let gone = store().lock().unwrap().remove(&self.0);
            gone.map(|_| ()).ok_or(keyring::Error::NoEntry)
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    struct Builder;

    impl CredentialBuilderApi for Builder {
        fn build(
            &self,
            _target: Option<&str>,
            service: &str,
            user: &str,
        ) -> keyring::Result<Box<Credential>> {
            Ok(Box::new(Slot(format!("{service}/{user}"))))
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn persistence(&self) -> CredentialPersistence {
            CredentialPersistence::ProcessOnly
        }
    }

    pub fn install() {
        keyring::set_default_credential_builder(Box::new(Builder));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_services::Konto;

    #[test]
    fn a_saved_password_is_loaded() {
        use_mock();

        save("saved", "app-pass").unwrap();

        assert_eq!(load("saved").as_deref(), Some("app-pass"));
    }

    #[test]
    fn nothing_saved_loads_none() {
        use_mock();

        assert_eq!(load("never-saved"), None);
    }

    #[test]
    fn a_forgotten_password_is_gone_and_forgetting_twice_is_fine() {
        use_mock();
        save("forgotten", "app-pass").unwrap();

        forget("forgotten").unwrap();
        forget("forgotten").unwrap();

        assert_eq!(load("forgotten"), None);
    }

    /// D-73 (3): two projects on one account keep a password each; signing out of one leaves
    /// the other's.
    #[test]
    fn signing_out_of_one_project_keeps_the_password_of_another() {
        use_mock();
        let url = "https://cloud.example/remote.php/dav/files/anna/";
        let a = Konto::new(url, "anna");
        let b = Konto::new(url, "anna");
        save(&a.key(), "pass-a").unwrap();
        save(&b.key(), "pass-b").unwrap();

        forget(&b.key()).unwrap();

        assert_eq!(load(&a.key()).as_deref(), Some("pass-a"));
        assert_eq!(load(&b.key()), None);
    }
}
