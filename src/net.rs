use crate::lang::tr;
use crate::tf;
use serde::de::DeserializeOwned;
use sha1::{Digest, Sha1};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

pub type Result<T> = std::result::Result<T, String>;

pub trait Ctx<T> {
    fn ctx(self, what: &str) -> Result<T>;
}

impl<T, E: std::fmt::Display> Ctx<T> for std::result::Result<T, E> {
    fn ctx(self, what: &str) -> Result<T> {
        self.map_err(|e| format!("{what}: {e}"))
    }
}

pub static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder()
        .user_agent(concat!("KecksKruemmel/kecks-client/", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_recv_body(Some(Duration::from_secs(600)))
        .build()
        .into()
});

pub fn get_json<T: DeserializeOwned>(url: &str) -> Result<T> {
    AGENT.get(url).call().ctx(url)?.body_mut().with_config().limit(64 << 20).read_json().ctx(url)
}

pub fn get_bytes(url: &str) -> Result<Vec<u8>> {
    let mut res = AGENT.get(url).call().ctx(url)?;
    let mut out = Vec::new();
    res.body_mut().as_reader().take(256 << 20).read_to_end(&mut out).ctx(url)?;
    Ok(out)
}

pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn sha1_hex(data: &[u8]) -> String {
    Sha1::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Clone)]
pub struct Download {
    pub url: String,
    pub path: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
}

impl Download {
    fn present(&self) -> bool {
        fs::metadata(&self.path).is_ok_and(|m| self.size.is_none_or(|s| s == m.len()))
    }

    pub fn fetch(&self) -> Result<()> {
        if self.present() {
            return Ok(());
        }
        let mut last = String::new();
        for _ in 0..3 {
            match self.try_fetch() {
                Ok(()) => return Ok(()),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn try_fetch(&self) -> Result<()> {
        let dir = self.path.parent().ok_or(tr("Ungültiger Zielpfad"))?;
        fs::create_dir_all(dir).ctx(tr("Ordner anlegen"))?;
        let mut part = self.path.clone().into_os_string();
        part.push(".part");
        let part = PathBuf::from(part);
        let mut res = AGENT.get(&self.url).call().ctx(&self.url)?;
        let mut reader = res.body_mut().as_reader();
        let mut file = fs::File::create(&part).ctx(tr("Datei anlegen"))?;
        let mut hash = Sha1::new();
        let mut buf = vec![0; 64 * 1024];
        loop {
            let n = reader.read(&mut buf).ctx(&self.url)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
            file.write_all(&buf[..n]).ctx(tr("Schreiben"))?;
        }
        drop(file);
        if let Some(want) = &self.sha1 {
            let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
            if !got.eq_ignore_ascii_case(want) {
                let _ = fs::remove_file(&part);
                return Err(tf!("Prüfsumme falsch: {}", self.url));
            }
        }
        crate::store::rename(&part, &self.path).ctx(tr("Umbenennen"))
    }
}

#[derive(Clone, Default)]
pub struct Progress(Arc<Mutex<(String, usize, usize)>>);

impl Progress {
    pub fn set(&self, label: &str, done: usize, total: usize) {
        *self.0.lock().unwrap() = (label.into(), done, total);
    }

    pub fn get(&self) -> (String, usize, usize) {
        self.0.lock().unwrap().clone()
    }
}

pub fn fetch_all(label: &str, list: &[Download], progress: &Progress) -> Result<()> {
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let error = Mutex::new(None);
    progress.set(label, 0, list.len());
    std::thread::scope(|s| {
        for _ in 0..list.len().min(12) {
            s.spawn(|| {
                while error.lock().unwrap().is_none() {
                    let Some(item) = list.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                    match item.fetch() {
                        Ok(()) => progress.set(label, done.fetch_add(1, Ordering::Relaxed) + 1, list.len()),
                        Err(e) => *error.lock().unwrap() = Some(e),
                    }
                }
            });
        }
    });
    match error.into_inner().unwrap() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

pub fn safe_join(base: &Path, rel: &str) -> Result<PathBuf> {
    let ok = !rel.is_empty()
        && rel.split(['/', '\\']).all(|p| !p.is_empty() && p != "." && p != ".." && !p.contains(':'));
    if ok { Ok(base.join(rel)) } else { Err(format!("Unsicherer Pfad: {rel}")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_escaping_paths() {
        let base = Path::new("C:\\x");
        assert!(safe_join(base, "mods/a.jar").is_ok());
        for bad in ["../a", "mods/../../a", "C:/a", "/a", "\\\\server\\a", ""] {
            assert!(safe_join(base, bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn hashes() {
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }
}
