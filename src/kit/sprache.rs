use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

pub const LANGS: [(&str, &str); 7] = [("auto", "Automatisch"), ("de", "Deutsch"), ("en", "English"), ("fr", "Français"), ("es", "Español"), ("pl", "Polski"), ("tr", "Türkçe")];

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static TABLE: OnceLock<HashMap<&'static str, Vec<&'static str>>> = OnceLock::new();

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
}

pub fn parse(text: &'static str) -> HashMap<&'static str, Vec<&'static str>> {
    let cell = |c: &'static str| if c.contains("\\n") { Box::leak(c.replace("\\n", "\n").into_boxed_str()) } else { c };
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let row: Vec<_> = line.split('|').map(cell).collect();
            (row[0], row)
        })
        .collect()
}

pub fn start(text: &'static str) {
    TABLE.get_or_init(|| parse(text));
}

fn system() -> usize {
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    let name = String::from_utf16_lossy(&buf[..(n.max(1) - 1) as usize]).to_lowercase();
    LANGS[1..].iter().position(|l| name.starts_with(l.0)).unwrap_or(1)
}

pub fn set(choice: &str) {
    let own = LANGS[1..].iter().position(|l| l.0 == choice);
    CURRENT.store(own.unwrap_or_else(system), Relaxed);
}

pub fn code() -> &'static str {
    LANGS[CURRENT.load(Relaxed) + 1].0
}

pub fn tr(text: &str) -> &str {
    match CURRENT.load(Relaxed) {
        0 => text,
        i => TABLE.get().and_then(|t| t.get(text)).and_then(|row| row.get(i)).copied().unwrap_or(text),
    }
}

pub fn upper(text: &str) -> String {
    if code() == "tr" { text.replace('i', "İ").to_uppercase() } else { text.to_uppercase() }
}

#[allow(dead_code)]
pub fn fill(template: &str, named: &[(&str, String)], positional: &[String]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut next = positional.iter();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let Some(end) = rest.find('}') else { break };
        let name = &rest[1..end];
        match if name.is_empty() { next.next() } else { named.iter().find(|n| n.0 == name).map(|n| &n.1) } {
            Some(v) => out.push_str(v),
            None => out.push_str(&rest[..=end]),
        }
        rest = &rest[end + 1..];
    }
    out + rest
}

#[allow(unused_macros)]
macro_rules! tf {
    ($text:expr $(, $value:expr)* $(; $($name:ident),+)? $(,)?) => {
        $crate::kit::sprache::fill(
            $crate::kit::sprache::tr($text),
            &[$($((stringify!($name), $name.to_string())),+)?],
            &[$($value.to_string()),*],
        )
    };
}
#[allow(unused_imports)]
pub(crate) use tf;
