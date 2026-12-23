use std::fs;
use std::path::PathBuf;

use serde_json::{Map, Value, json};

use crate::{Result, config, redact, sealed};

const SERVICE: &str = "formslot";
pub const ANTHROPIC: &str = "anthropic";
pub const ANTHROPIC_ENV: &str = "ANTHROPIC_API_KEY";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    System,
    File,
}

impl Place {
    pub fn id(self) -> &'static str {
        match self {
            Place::System => "system",
            Place::File => "file",
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Place::System => "the system password store",
            Place::File => "an encrypted file only you can read",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Status {
    pub saved: bool,
    pub place: Option<Place>,
    pub last4: String,
    pub env: bool,
}

/// Reading where a key is never creates the data folder, so `setup --remove` can ask after the folder is gone.
pub fn index_path() -> PathBuf {
    config::data_dir_path().join("keys.json")
}

pub fn file_path(name: &str) -> PathBuf {
    config::data_dir_path().join(format!("{name}.key"))
}

pub fn file_left(name: &str) -> bool {
    sealed::path().is_file() || file_path(name).is_file()
}

fn index() -> Map<String, Value> {
    fs::read_to_string(index_path())
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default()
}

fn index_set(name: &str, place: Place, value: &str) -> Result<()> {
    let mut all = index();
    all.insert(name.to_string(), json!({ "where": place.id(), "last4": last4(value) }));
    sealed::write_private(&index_path(), Value::Object(all).to_string().as_bytes())
}

fn index_drop(name: &str) -> Result<()> {
    let mut all = index();
    if all.remove(name).is_none() {
        return Ok(());
    }
    sealed::write_private(&index_path(), Value::Object(all).to_string().as_bytes())
}

fn index_place(name: &str) -> Option<Place> {
    match index().get(name)?.get("where")?.as_str()? {
        "system" => Some(Place::System),
        "file" => Some(Place::File),
        _ => None,
    }
}

fn last4(value: &str) -> String {
    let count = value.chars().count();
    if count < 8 {
        return String::new();
    }
    value.chars().skip(count - 4).collect()
}

fn store_set(name: &str, value: &str) -> bool {
    let Ok(entry) = keyring::Entry::new(SERVICE, name) else {
        return false;
    };
    entry.set_password(value).is_ok() && entry.get_password().is_ok_and(|read| read == value)
}

fn store_get(name: &str) -> (Option<String>, bool) {
    let Ok(entry) = keyring::Entry::new(SERVICE, name) else {
        return (None, false);
    };
    match entry.get_password() {
        Ok(found) if !found.trim().is_empty() => (Some(found.trim().to_string()), true),
        Ok(_) | Err(keyring::Error::NoEntry) => (None, true),
        Err(_) => (None, false),
    }
}

fn store_delete(name: &str) -> bool {
    keyring::Entry::new(SERVICE, name).is_ok_and(|entry| entry.delete_credential().is_ok())
}

fn file_get(name: &str) -> Option<String> {
    let text = fs::read_to_string(file_path(name)).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// Versions before 0.22.0 kept the key in plain text where there is no password store; the plain copy goes only once the sealed one reads back.
fn seal_plain(name: &str) -> Result<()> {
    let Some(value) = file_get(name) else {
        return Ok(());
    };
    if sealed::get(name)?.is_none() {
        sealed::set(name, &value)?;
        index_set(name, Place::File, &value)?;
    }
    fs::remove_file(file_path(name)).map_err(|e| format!("{} could not be removed ({e})", file_path(name).display()))
}

fn sealed_get(name: &str) -> Result<Option<String>> {
    let value = match sealed::get(name) {
        Err(e) => return file_get(name).map(Some).ok_or(e),
        Ok(None) => file_get(name),
        Ok(found) => found,
    };
    if let Some(value) = &value
        && store_set(name, value)
        && index_set(name, Place::System, value).is_ok()
    {
        let _ = sealed::remove(name);
        let _ = fs::remove_file(file_path(name));
    }
    Ok(value)
}

pub fn set(name: &str, value: &str) -> Result<Place> {
    let value = value.trim();
    if value.is_empty() {
        return Err("no key was given".to_string());
    }
    if value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("a key is one line with no spaces".to_string());
    }
    redact::remember(value);
    if store_set(name, value) {
        index_set(name, Place::System, value)?;
        let _ = sealed::remove(name);
        let _ = fs::remove_file(file_path(name));
        return Ok(Place::System);
    }
    sealed::set(name, value)?;
    index_set(name, Place::File, value)?;
    let _ = fs::remove_file(file_path(name));
    Ok(Place::File)
}

pub fn remove(name: &str) -> Result<bool> {
    let listed = index().contains_key(name);
    let in_store = store_delete(name);
    let in_seal = sealed::remove(name)?;
    let in_file = fs::remove_file(file_path(name)).is_ok();
    index_drop(name)?;
    Ok(listed || in_store || in_seal || in_file)
}

pub fn status(name: &str, env: &str) -> Status {
    let _ = seal_plain(name);
    let entry = index().get(name).cloned();
    let place = index_place(name);
    Status {
        saved: place.is_some(),
        place,
        last4: entry.as_ref().and_then(|e| e.get("last4")).and_then(Value::as_str).unwrap_or("").to_string(),
        env: std::env::var(env).is_ok_and(|v| !v.trim().is_empty()),
    }
}

pub fn get(name: &str, env: &str) -> Result<String> {
    let _ = seal_plain(name);
    let found = match index_place(name) {
        Some(Place::System) => {
            let (value, answered) = store_get(name);
            if value.is_none() && answered {
                let _ = index_drop(name);
            }
            value
        }
        Some(Place::File) => {
            let value = sealed_get(name)?;
            if value.is_none() {
                let _ = index_drop(name);
            }
            value
        }
        None => {
            let (value, _) = store_get(name);
            if let Some(value) = &value {
                let _ = index_set(name, Place::System, value);
            }
            value
        }
    };
    if let Some(value) = found {
        redact::remember(&value);
        return Ok(value);
    }
    match std::env::var(env) {
        Ok(v) if !v.trim().is_empty() => {
            redact::remember(v.trim());
            Ok(v.trim().to_string())
        }
        _ => Err(format!("no key is saved: run `formslot key set`, or set {env}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The only test in this crate that sets FORMSLOT_DATA_DIR; it never reaches the password store.
    #[test]
    fn reading_the_key_place_leaves_a_missing_data_folder_missing() {
        let dir = std::env::temp_dir().join(format!("formslot-keys-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        // SAFETY: no other test in this crate reads or writes the environment.
        unsafe { std::env::set_var("FORMSLOT_DATA_DIR", &dir) };
        let before = status(ANTHROPIC, ANTHROPIC_ENV);
        let paths = (index_path(), file_path(ANTHROPIC));
        let created = dir.exists();
        let written = index_set(ANTHROPIC, Place::File, "sk-test-0000-1234");
        let after = status(ANTHROPIC, ANTHROPIC_ENV).place;
        let _ = fs::remove_dir_all(&dir);
        unsafe { std::env::remove_var("FORMSLOT_DATA_DIR") };
        assert_eq!(before.place, None);
        assert_eq!(paths, (dir.join("keys.json"), dir.join("anthropic.key")));
        assert!(!created, "reading the key place created the data folder");
        assert!(written.is_ok(), "writing the index creates the folder it needs");
        assert_eq!(after, Some(Place::File));
    }
}
