use std::env;
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_PORT: u16 = 5645;

pub fn port() -> u16 {
    env::var("FORMSLOT_PORT").ok().and_then(|v| v.trim().parse::<u16>().ok()).unwrap_or(DEFAULT_PORT)
}

pub const DATA_DIR_ENV: &str = "FORMSLOT_DATA_DIR";

fn set(name: &str) -> Option<PathBuf> {
    env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub fn data_dir_path() -> PathBuf {
    if let Some(dir) = set(DATA_DIR_ENV) {
        return dir;
    }
    if let Some(home) = set("HOME").or_else(|| set("USERPROFILE")) {
        return home.join(".formslot");
    }
    match set("XDG_DATA_HOME") {
        Some(data) => data.join("formslot"),
        None => PathBuf::from(".formslot"),
    }
}

pub fn data_dir() -> PathBuf {
    let dir = data_dir_path();
    if !dir.exists() {
        let _ = fs::create_dir_all(&dir);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
        }
    }
    dir
}

pub fn corpus_db() -> PathBuf {
    data_dir().join("corpus.sqlite")
}

pub fn log_file() -> PathBuf {
    data_dir().join("formslot.log")
}
