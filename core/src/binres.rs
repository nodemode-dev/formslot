use std::env;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use crate::config;

pub fn env_name(name: &str) -> String {
    let upper: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
    format!("FORMSLOT_{upper}_BIN")
}

fn runnable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn in_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let plain = dir.join(name);
    if runnable(&plain) {
        return Some(plain);
    }
    if cfg!(windows) {
        for ext in ["exe", "cmd", "bat"] {
            let candidate = dir.join(format!("{name}.{ext}"));
            if runnable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn on_path(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path).filter(|dir| !dir.as_os_str().is_empty()).find_map(|dir| in_dir(&dir, name))
}

#[cfg(unix)]
fn trusted(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    let me = std::fs::metadata("/proc/self").or_else(|_| std::fs::metadata(config::data_dir())).map(|m| m.uid());
    meta.mode() & 0o022 == 0 && me.is_ok_and(|uid| uid == meta.uid())
}

#[cfg(not(unix))]
fn trusted(_path: &Path) -> bool {
    true
}

fn data_bin() -> PathBuf {
    config::data_dir_path().join("bin")
}

fn in_data_bin(name: &str) -> Option<PathBuf> {
    let dir = data_bin();
    if dir.exists() && !trusted(&dir) {
        return None;
    }
    in_dir(&dir, name).filter(|p| trusted(p))
}

pub fn refused(name: &str) -> Option<PathBuf> {
    let found = in_dir(&data_bin(), name)?;
    in_data_bin(name).is_none().then_some(found)
}

pub fn install_dirs(name: &str) -> Vec<PathBuf> {
    if name != "grok" {
        return Vec::new();
    }
    let mut dirs: Vec<PathBuf> = crate::setup::home_dir().map(|h| h.join(".grok").join("bin")).into_iter().collect();
    if cfg!(windows)
        && let Some(local) = env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty())
    {
        dirs.push(PathBuf::from(local).join("Programs").join("grok"));
    }
    dirs
}

fn in_install_dirs(name: &str) -> Option<PathBuf> {
    install_dirs(name).iter().find_map(|dir| in_dir(dir, name))
}

pub fn find(name: &str) -> Option<PathBuf> {
    if let Some(value) = env::var_os(env_name(name)).filter(|v| !v.is_empty()) {
        let given = PathBuf::from(value);
        return runnable(&given).then_some(given);
    }
    in_data_bin(name).or_else(|| on_path(name)).or_else(|| in_install_dirs(name))
}

pub fn command(name: &str) -> PathBuf {
    find(name).unwrap_or_else(|| PathBuf::from(name))
}

pub fn source(name: &str) -> &'static str {
    if env::var_os(env_name(name)).is_some_and(|v| !v.is_empty()) {
        "environment"
    } else if in_data_bin(name).is_some() {
        "data folder"
    } else if on_path(name).is_some() {
        "PATH"
    } else if in_install_dirs(name).is_some() {
        "install folder"
    } else {
        "not found"
    }
}

const SHIM_OWN_VARS: [&str; 4] = ["dp0", "_prog", "pathext", "node_path"];
const DP0: &str = r#""%(?:~dp0|dp0%)\\?([^"%\r\n]+?\.EXT)""#;
const RUNNER: &str = r#"(?:"%_prog%"|(node|bun)(?:\.exe)?|"%(?:~dp0|dp0%)\\?(node|bun)\.exe")"#;

struct ShimWords {
    script: regex::Regex,
    exe: regex::Regex,
    sets: regex::Regex,
    prog: regex::Regex,
    prog_value: regex::Regex,
    stream: regex::Regex,
}

fn shim_words() -> &'static ShimWords {
    static WORDS: OnceLock<ShimWords> = OnceLock::new();
    WORDS.get_or_init(|| {
        let line = |middle: String| regex::Regex::new(&format!(r"(?im)(?:^|&)[ \t]*@?{middle}[ \t]+%\*[ \t\r]*$")).expect("shim pattern");
        ShimWords {
            script: line(format!(r"{RUNNER}[ \t]+{}", DP0.replace("EXT", "(?:js|cjs|mjs)"))),
            exe: line(DP0.replace("EXT", "exe")),
            sets: regex::Regex::new(r#"(?i)\bset[ \t]+"?([A-Za-z_]\w*)="#).expect("set pattern"),
            prog: regex::Regex::new(r#"(?i)\bset[ \t]+"?_prog=([^"\r\n]*)"#).expect("prog pattern"),
            prog_value: regex::Regex::new(r"(?i)^(?:%(?:~dp0|dp0%)\\?)?(node|bun)(?:\.exe)?$").expect("runner pattern"),
            stream: regex::Regex::new(r"(?i)(?:::\$data)?[ .]*$").expect("stream pattern"),
        }
    })
}

pub fn plain_name(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    shim_words().stream.replace(&name, "").to_lowercase()
}

pub fn batch_file(path: &Path) -> bool {
    let name = plain_name(path);
    name.ends_with(".cmd") || name.ends_with(".bat")
}

fn beside(folder: &Path, rel: &str) -> PathBuf {
    rel.replace('\\', "/")
        .split('/')
        .filter(|part| !part.is_empty())
        .fold(folder.to_path_buf(), |path, part| path.join(part))
}

pub fn shim_target(shim: &Path) -> Option<Vec<PathBuf>> {
    let words = shim_words();
    let folder = shim.parent()?;
    let bytes = std::fs::read(shim).ok()?;
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(65536)]).into_owned();
    if words.sets.captures_iter(&text).any(|c| !SHIM_OWN_VARS.contains(&c[1].to_lowercase().as_str())) {
        return None;
    }
    let lines: Vec<regex::Captures> = words.script.captures_iter(&text).collect();
    let scripts: Vec<PathBuf> = lines.iter().map(|c| beside(folder, &c[3])).collect();
    let exes: Vec<PathBuf> = words.exe.captures_iter(&text).map(|c| beside(folder, &c[1])).collect();
    let one = |list: &[PathBuf]| list.iter().all(|p| *p == list[0]);
    if !scripts.is_empty() && exes.is_empty() && one(&scripts) && scripts[0].is_file() {
        let named: Vec<String> = lines
            .iter()
            .map(|c| c.get(1).or_else(|| c.get(2)).map(|m| m.as_str().to_lowercase()).unwrap_or_default())
            .collect();
        let mut stems: Vec<String> = named.iter().filter(|n| !n.is_empty()).cloned().collect();
        if named.iter().any(String::is_empty) {
            for value in words.prog.captures_iter(&text) {
                stems.push(words.prog_value.captures(value[1].trim())?[1].to_lowercase());
            }
        }
        stems.sort();
        stems.dedup();
        let [runner] = stems.as_slice() else { return None };
        let near = folder.join(format!("{runner}.exe"));
        let found = if near.is_file() { Some(near) } else { on_path(runner) };
        return found.map(|exe| vec![exe, scripts[0].clone()]);
    }
    if !exes.is_empty()
        && scripts.is_empty()
        && one(&exes)
        && !["node.exe", "bun.exe"].contains(&plain_name(&exes[0]).as_str())
        && exes[0].is_file()
    {
        return Some(vec![exes[0].clone()]);
    }
    None
}

fn needs_quotes(word: &str) -> bool {
    word.contains([' ', '\t'])
}

pub fn cmd_safe(words: &[String], name: &str) -> Result<(), String> {
    let refusal = format!(
        "Windows starts this program through the command interpreter (cmd.exe), which would change or act on the text, so it was not started. Set {} to the program's .exe so it starts without the command interpreter",
        env_name(name)
    );
    for (index, word) in words.iter().enumerate() {
        if word.chars().any(|c| "&|<>^()!%\"".contains(c) || c.is_control()) {
            let what = if index == 0 { "The path of this program" } else { "A word for this program" };
            return Err(format!("{what} has one of & | < > ^ ( ) ! % \" or a control character. {refusal}"));
        }
    }
    let (first, rest) = words.split_first().ok_or("there is no program to start")?;
    if needs_quotes(first) && (first.contains('@') || rest.iter().any(|w| w.is_empty() || needs_quotes(w))) {
        return Err(format!(
            "The path of this program has a space, and the command interpreter would drop its quotes when an @ is in it or another word has a space or is empty. {refusal}"
        ));
    }
    Ok(())
}

#[cfg(windows)]
pub fn short_name(path: &str) -> String {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetShortPathNameW(long: *const u16, short: *mut u16, size: u32) -> u32;
    }
    if !Path::new(path).exists() {
        return path.to_string();
    }
    let wide: Vec<u16> = std::ffi::OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let size = unsafe { GetShortPathNameW(wide.as_ptr(), std::ptr::null_mut(), 0) };
    if size == 0 {
        return path.to_string();
    }
    let mut buffer = vec![0u16; size as usize];
    let written = unsafe { GetShortPathNameW(wide.as_ptr(), buffer.as_mut_ptr(), size) } as usize;
    if written == 0 || written >= buffer.len() {
        return path.to_string();
    }
    let short = OsString::from_wide(&buffer[..written]).to_string_lossy().into_owned();
    if short.is_empty() || needs_quotes(&short) { path.to_string() } else { short }
}

#[cfg(not(windows))]
pub fn short_name(path: &str) -> String {
    path.to_string()
}

pub fn start<S: AsRef<OsStr>>(name: &str, exe: &Path, args: &[S]) -> crate::Result<Command> {
    if !cfg!(windows) || !batch_file(exe) {
        let mut started = Command::new(exe);
        started.args(args);
        return Ok(started);
    }
    if let Some(direct) = shim_target(exe).filter(|d| !batch_file(&d[0])) {
        let mut started = Command::new(&direct[0]);
        started.args(&direct[1..]).args(args);
        return Ok(started);
    }
    let mut words: Vec<String> = Vec::with_capacity(args.len() + 1);
    for word in std::iter::once(exe.as_os_str()).chain(args.iter().map(AsRef::as_ref)) {
        let text = word.to_str().ok_or_else(|| format!("A word for this program is not valid text, and Windows would start it through the command interpreter (cmd.exe). Set {} to the program's .exe", env_name(name)))?;
        words.push(text.to_string());
    }
    if let Err(refused) = cmd_safe(&words, name) {
        let shorter: Vec<String> = words.iter().map(|w| if needs_quotes(w) { short_name(w) } else { w.clone() }).collect();
        if shorter == words {
            return Err(refused);
        }
        cmd_safe(&shorter, name)?;
        words = shorter;
    }
    let mut started = Command::new(&words[0]);
    started.args(&words[1..]);
    Ok(started)
}
