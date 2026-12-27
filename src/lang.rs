use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const LANGS: [(&str, &str); 6] = [("de", "Deutsch"), ("en", "English"), ("fr", "Français"), ("es", "Español"), ("pl", "Polski"), ("tr", "Türkçe")];

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static TABLES: OnceLock<Vec<HashMap<String, String>>> = OnceLock::new();

fn tables() -> &'static Vec<HashMap<String, String>> {
    TABLES.get_or_init(|| {
        let raw = [
            "",
            include_str!("../assets/lang/en.json"),
            include_str!("../assets/lang/fr.json"),
            include_str!("../assets/lang/es.json"),
            include_str!("../assets/lang/pl.json"),
            include_str!("../assets/lang/tr.json"),
        ];
        raw.iter().map(|text| serde_json::from_str(text).unwrap_or_default()).collect()
    })
}

fn system_language() -> &'static str {
    let mut buf = [0u16; 85];
    let n = unsafe { windows_sys::Win32::Globalization::GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if n <= 0 {
        return "en";
    }
    let name = String::from_utf16_lossy(&buf[..n as usize - 1]).to_lowercase();
    LANGS.iter().map(|l| l.0).find(|code| name.starts_with(code)).unwrap_or("en")
}

pub fn set(choice: &str) {
    crate::kit::sprache::start(include_str!("../assets/sprachen.txt"));
    crate::kit::sprache::set(choice);
    let code = if choice == "auto" { system_language() } else { choice };
    CURRENT.store(LANGS.iter().position(|l| l.0 == code).unwrap_or(1), Ordering::Relaxed);
}

pub fn tr(text: &'static str) -> &'static str {
    let index = CURRENT.load(Ordering::Relaxed);
    if index == 0 {
        return text;
    }
    tables()[index].get(text).map_or_else(|| crate::kit::sprache::tr(text), |v| v.as_str())
}

pub fn fill(template: &str, named: &[(&str, String)], positional: &[String]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut next = 0;
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let Some(end) = rest.find('}') else { break };
        let name = &rest[1..end];
        if name.is_empty() {
            if let Some(v) = positional.get(next) {
                out.push_str(v);
            }
            next += 1;
        } else if let Some((_, v)) = named.iter().find(|(k, _)| *k == name) {
            out.push_str(v);
        } else {
            out.push_str(&rest[..=end]);
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

#[macro_export]
macro_rules! tf {
    ($template:expr $(, $value:expr)* $(; $($name:ident = $named:expr),+)? $(,)?) => {
        $crate::lang::fill(
            $crate::lang::tr($template),
            &[$($((stringify!($name), $named.to_string())),+)?],
            &[$($value.to_string()),*],
        )
    };
}
