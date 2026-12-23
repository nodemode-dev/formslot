use std::collections::BTreeMap;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};

use crate::{Result, config};

const MAGIC: &[u8] = b"FSS1";
const AAD: &[u8] = b"form-secrets:formslot";
const KEY_BYTES: usize = 32;
pub const FILE_NAME: &str = "secrets.sealed";
const KEY_NAME: &str = "secrets.key";

fn folder(name: &str) -> Option<PathBuf> {
    env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn config_dir() -> Result<PathBuf> {
    let home = || folder("HOME").or_else(|| folder("USERPROFILE"));
    let found = if cfg!(target_os = "windows") {
        folder("APPDATA")
            .or_else(|| home().map(|h| h.join("AppData").join("Roaming")))
            .map(|d| d.join("formslot-keys"))
    } else if cfg!(target_os = "macos") {
        home().map(|h| h.join("Library").join("Application Support").join("formslot-keys"))
    } else {
        folder("XDG_CONFIG_HOME").or_else(|| home().map(|h| h.join(".config"))).map(|d| d.join("formslot"))
    };
    let dir = found.ok_or("there is no home folder to keep the sealing key in, so the key was not saved")?;
    let same =
        |a: &Path, b: &Path| a.canonicalize().unwrap_or_else(|_| a.to_path_buf()) == b.canonicalize().unwrap_or_else(|_| b.to_path_buf());
    if same(&dir, &config::data_dir_path()) {
        return Err(format!(
            "{} is both the data folder and the key's folder; the sealing key must be kept apart",
            dir.display()
        ));
    }
    Ok(dir)
}

pub fn path() -> PathBuf {
    config::data_dir_path().join(FILE_NAME)
}

fn create(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut out = options.open(path)?;
    out.write_all(bytes)?;
    out.sync_all()
}

pub fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    let _ = config::data_dir();
    let temp = path.with_extension("tmp");
    let _ = fs::remove_file(&temp);
    create(&temp, bytes).map_err(|e| format!("{} could not be written ({e})", temp.display()))?;
    fs::rename(&temp, path).map_err(|e| format!("{} could not be replaced ({e})", path.display()))
}

fn key(make: bool) -> Result<LessSafeKey> {
    let dir = config_dir()?;
    let file = dir.join(KEY_NAME);
    if make && !file.exists() {
        if path().exists() {
            return Err(format!(
                "the key file {} is missing, so {} cannot be opened; restore it, or remove that file to start over",
                file.display(),
                path().display()
            ));
        }
        let mut fresh = [0u8; KEY_BYTES];
        getrandom::fill(&mut fresh).map_err(|e| format!("the system gave no random bytes ({e})"))?;
        fs::create_dir_all(&dir).map_err(|e| format!("{} could not be made ({e})", dir.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
        }
        match create(&file, &fresh) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(format!("{} could not be written ({e})", file.display())),
            _ => {}
        }
    }
    let raw = fs::read(&file).map_err(|e| format!("the key file {} cannot be read ({e})", file.display()))?;
    let unbound = UnboundKey::new(&AES_256_GCM, &raw)
        .map_err(|_| format!("the key file {} is not a {KEY_BYTES}-byte key; it was left as it is", file.display()))?;
    Ok(LessSafeKey::new(unbound))
}

fn read_map() -> Result<BTreeMap<String, String>> {
    let blob = match fs::read(path()) {
        Ok(blob) => blob,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(format!("{} cannot be read ({e})", path().display())),
    };
    let shut = || format!("{} does not open with its key; nothing was changed", path().display());
    let body = blob.strip_prefix(MAGIC).filter(|b| b.len() > NONCE_LEN).ok_or_else(shut)?;
    let (nonce, sealed) = body.split_at(NONCE_LEN);
    let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| shut())?;
    let mut sealed = sealed.to_vec();
    let plain = key(false)?.open_in_place(nonce, Aad::from(AAD), &mut sealed).map_err(|_| shut())?;
    serde_json::from_slice(plain).map_err(|_| shut())
}

fn write_map(values: &BTreeMap<String, String>) -> Result<()> {
    let key = key(true)?;
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce).map_err(|e| format!("the system gave no random bytes ({e})"))?;
    let mut sealed = serde_json::to_vec(values).map_err(|e| e.to_string())?;
    key.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::from(AAD), &mut sealed)
        .map_err(|_| "the key could not be sealed".to_string())?;
    write_private(&path(), &[MAGIC, &nonce, &sealed].concat())
}

pub fn get(name: &str) -> Result<Option<String>> {
    Ok(read_map()?.remove(name))
}

pub fn set(name: &str, value: &str) -> Result<()> {
    let mut all = read_map()?;
    all.insert(name.to_string(), value.to_string());
    write_map(&all)?;
    match get(name)? {
        Some(kept) if kept == value => Ok(()),
        _ => Err(format!("{} did not keep the key", path().display())),
    }
}

pub fn drop_key() {
    if path().exists() {
        return;
    }
    if let Ok(dir) = config_dir()
        && fs::remove_file(dir.join(KEY_NAME)).is_ok()
    {
        let _ = fs::remove_dir(dir);
    }
}

pub fn remove(name: &str) -> Result<bool> {
    let mut all = read_map()?;
    if all.remove(name).is_none() {
        return Ok(false);
    }
    if all.is_empty() {
        fs::remove_file(path()).map_err(|e| format!("{} could not be removed ({e})", path().display()))?;
        drop_key();
    } else {
        write_map(&all)?;
    }
    Ok(true)
}
