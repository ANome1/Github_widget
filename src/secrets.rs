use keyring_core::{Entry, Error};

const SERVICE: &str = "contrib-widget";
const USER: &str = "github-token";

pub fn init() -> Result<(), Error> {
    let store = windows_native_keyring_store::Store::new()?;
    keyring_core::set_default_store(store);
    Ok(())
}

pub fn load() -> Option<String> {
    Entry::new(SERVICE, USER).ok()?.get_password().ok()
}

pub fn save(token: &str) -> Result<(), Error> {
    Entry::new(SERVICE, USER)?.set_password(token)
}

pub fn forget() {
    if let Ok(entry) = Entry::new(SERVICE, USER) {
        let _ = entry.delete_credential();
    }
}
