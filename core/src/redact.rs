use std::sync::{Mutex, OnceLock};

use regex::{Captures, Regex};
use serde_json::Value;

pub const MARK: &str = "[redacted by formslot]";
const SHORTEST_KNOWN: usize = 8;
const CHOSEN_KEY: usize = 4;

static KNOWN: Mutex<Vec<String>> = Mutex::new(Vec::new());

const SHAPES: [&str; 14] = [
    r"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----",
    r"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*",
    r"\bfmd_[A-Za-z0-9_\-]{16,}",
    r"\bsk-ant-[A-Za-z0-9_\-]{20,}",
    r"\bsk-(?:proj-)?[A-Za-z0-9_\-]{32,}",
    r"\bgh[pousr]_[A-Za-z0-9]{30,}",
    r"\bgithub_pat_[A-Za-z0-9_]{40,}",
    r"\bxox[abposr]-[A-Za-z0-9\-]{10,}",
    r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",
    r"\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}:[0-9a-f]{32}\b",
    r"\bAIza[0-9A-Za-z_\-]{35}",
    r"\beyJ[A-Za-z0-9_\-]{10,}\.eyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}",
    r"(://[^\s/:@]+:)()[^\s/]+(@)",
    r"(?i)((?:^|[^A-Za-z0-9])[A-Za-z0-9_]*(?:bearer|token|api[_-]?key|secret(?:[_-]?access)?(?:[_-]?key)?|password|passwd))([\x22']?\s*[:=]\s*[\x22']?|\s+)[A-Za-z0-9._~+/\-]{20,}=*()",
];

fn shapes() -> &'static Vec<Regex> {
    static BUILT: OnceLock<Vec<Regex>> = OnceLock::new();
    BUILT.get_or_init(|| SHAPES.iter().filter_map(|s| Regex::new(s).ok()).collect())
}

pub fn remember(value: &str) {
    let value = value.trim();
    if value.chars().count() < SHORTEST_KNOWN {
        return;
    }
    if let Ok(mut known) = KNOWN.lock()
        && !known.iter().any(|k| k == value)
    {
        known.push(value.to_string());
        known.sort_by_key(|k| std::cmp::Reverse(k.len()));
    }
}

pub fn text(input: &str) -> (String, usize) {
    let mut out = input.to_string();
    let mut found = 0;
    if let Ok(known) = KNOWN.lock() {
        for k in known.iter() {
            let n = out.matches(k.as_str()).count();
            if n > 0 {
                found += n;
                out = out.replace(k.as_str(), MARK);
            }
        }
    }
    for (i, shape) in shapes().iter().enumerate() {
        let mut n = shape.find_iter(&out).count();
        if n == 0 {
            continue;
        }
        out = if i == SHAPES.len() - 1 {
            shape
                .replace_all(&out, |hit: &Captures| {
                    if is_call(&out, hit) {
                        n -= 1;
                        hit[0].to_string()
                    } else {
                        format!("{}{}{MARK}", &hit[1], &hit[2])
                    }
                })
                .into_owned()
        } else if i == CHOSEN_KEY {
            shape
                .replace_all(&out, |hit: &Captures| {
                    if is_css_class(&out, hit) {
                        n -= 1;
                        hit[0].to_string()
                    } else {
                        MARK.to_string()
                    }
                })
                .into_owned()
        } else if i == SHAPES.len() - 2 {
            shape.replace_all(&out, format!("${{1}}${{2}}{MARK}${{3}}")).into_owned()
        } else {
            shape.replace_all(&out, MARK).into_owned()
        };
        found += n;
    }
    (out, found)
}

// A passphrase can read just like a call, so a call needs proof of code beside it. Loosening this shows literal secrets.
fn is_call(input: &str, hit: &Captures) -> bool {
    let (Some(all), Some(separator)) = (hit.get(0), hit.get(2)) else { return false };
    let separator_ok = separator.as_str().contains(['=', ':']) && !separator.as_str().contains(['"', '\'']);
    let name = &input[separator.end()..all.end()];
    let camel = name.starts_with(|c: char| c.is_ascii_lowercase()) && name.contains(|c: char| c.is_ascii_uppercase());
    let arguments = &input[all.end()..];
    separator_ok
        && name.chars().all(|c| c.is_ascii_alphabetic() || c == '_' || c == '.')
        && (camel || name.contains(['_', '.']))
        && arguments.starts_with('(')
        && (is_declared(&input[..all.start()], &hit[1]) || quoted_argument().is_match(arguments))
}

fn is_declared(before: &str, key: &str) -> bool {
    let words: &[&str] = match key.chars().next() {
        Some('.') => &["self", "this"],
        Some(' ' | '\t') => &["let", "let mut", "const", "var", "val"],
        _ => return false,
    };
    words.iter().any(|word| before.strip_suffix(word).is_some_and(starts_a_word))
}

fn quoted_argument() -> &'static Regex {
    static BUILT: OnceLock<Regex> = OnceLock::new();
    BUILT.get_or_init(|| {
        Regex::new(r#"^\(\\?["'`][A-Za-z0-9_#.\[][A-Za-z0-9_#.\[\]:/= \-]*\\?["'`][),]"#).expect("the argument shape compiles")
    })
}

// The text can be JSON already, where a line break is the two characters `\n`.
fn starts_a_word(before: &str) -> bool {
    before.is_empty() || before.ends_with(|c: char| c.is_whitespace() || c == '"') || before.ends_with("\\n") || before.ends_with("\\t")
}

// Loosening this lets a key chosen as plain words through: only `.sk-words {` can be nothing but a class.
fn is_css_class(input: &str, hit: &Captures) -> bool {
    let Some(all) = hit.get(0) else { return false };
    input[..all.start()].strip_suffix('.').is_some_and(starts_a_word)
        && all.as_str().chars().all(|c| c.is_ascii_lowercase() || c == '-')
        && input[all.end()..].trim_start_matches([' ', '\t']).starts_with('{')
}

pub fn value(v: &mut Value) -> usize {
    match v {
        Value::String(s) => {
            if s.len() > 8 * 1024 * 1024 {
                return 0;
            }
            let (clean, n) = text(s);
            if n > 0 {
                *s = clean;
            }
            n
        }
        Value::Array(items) => items.iter_mut().map(value).sum(),
        Value::Object(map) => map.iter_mut().map(|(_, v)| value(v)).sum(),
        _ => 0,
    }
}
