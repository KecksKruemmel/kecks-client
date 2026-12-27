use crate::lang::tr;
use crate::tf;
use crate::net::{Ctx, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{ErrorKind, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

pub static ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
    std::env::var_os("KECKSCLIENT_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if cfg!(test) {
                return std::env::temp_dir().join("kecks-client-test");
            }
            PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("KecksClient")
        })
});

static UNREADABLE: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub enum Loader {
    #[default]
    Vanilla,
    Fabric,
    Quilt,
}

impl Loader {
    pub const ALL: [Loader; 3] = [Loader::Vanilla, Loader::Fabric, Loader::Quilt];

    pub fn name(self) -> &'static str {
        match self {
            Loader::Vanilla => "Vanilla",
            Loader::Fabric => "Fabric",
            Loader::Quilt => "Quilt",
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub version: String,
    pub loader: Loader,
    pub loader_version: String,
    pub ram_mb: u32,
    pub last_played: u64,
}

impl Instance {
    pub fn dir(&self) -> PathBuf {
        ROOT.join("instances").join(&self.id)
    }

    pub fn label(&self) -> String {
        format!("{} {}", self.loader.name(), self.version)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ram_mb: u32,
    pub java_path: String,
    pub jvm_args: String,
    pub server: String,
    pub selected: String,
    pub hide_on_launch: bool,
    pub snapshots: bool,
    pub close_on_launch: bool,
    pub console_on_crash: bool,
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub client_mod: bool,
    pub theme: String,
    #[serde(skip_serializing)]
    pub other: String,
    pub accent: Option<u32>,
    pub zoom: f32,
    pub animations: bool,
    #[serde(rename = "pixel_headlines")]
    pub pixel_titles: bool,
    pub hero_shots: bool,
    pub home_skin: bool,
    pub skin_anim: String,
    pub check_updates: bool,
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            ram_mb: 4096,
            java_path: String::new(),
            jvm_args: "-XX:+UseG1GC -XX:MaxGCPauseMillis=50".into(),
            server: "kecks-network.mctun.net".into(),
            selected: String::new(),
            hide_on_launch: false,
            snapshots: false,
            close_on_launch: false,
            console_on_crash: true,
            width: 0,
            height: 0,
            fullscreen: false,
            client_mod: true,
            theme: "keks".into(),
            other: String::new(),
            accent: None,
            zoom: 1.0,
            animations: true,
            pixel_titles: false,
            hero_shots: true,
            home_skin: true,
            skin_anim: "mix".into(),
            check_updates: true,
            language: "auto".into(),
        }
    }
}

impl Settings {
    pub fn keep_look(&mut self) {
        let known = |id: &str| crate::theme::THEMES.iter().any(|t| t.0 == id);
        if !known(&self.theme) {
            self.theme = if known(&self.other) { self.other.clone() } else { Self::default().theme };
        }
    }
}

pub fn total_ram_mb() -> u64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 { 0 } else { status.ullTotalPhys >> 20 }
}

fn unreadable(name: &str) -> String {
    tf!("{name} ist gerade nicht lesbar und bleibt unverändert. Starte den Launcher neu."; name = name)
}

pub fn load<T: DeserializeOwned + Default>(name: &str) -> Result<T> {
    let path = ROOT.join(name);
    let mut tries = 0;
    let text = loop {
        match fs::read(&path) {
            Ok(text) => break text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(T::default()),
            Err(_) if tries < 5 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => {
                UNREADABLE.lock().unwrap().push(name.into());
                return Err(unreadable(name));
            }
        }
    };
    serde_json::from_slice(&text).map_err(|_| {
        let copy = path.with_extension("broken");
        if fs::copy(&path, &copy).is_err() {
            UNREADABLE.lock().unwrap().push(name.into());
            return unreadable(name);
        }
        tf!("{name} war beschädigt. Eine Kopie liegt unter {copy}."; name = name, copy = copy.display())
    })
}

pub fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    const ERROR_SHARING_VIOLATION: i32 = 32;
    for _ in 0..20 {
        match fs::rename(from, to) {
            Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => std::thread::sleep(Duration::from_millis(50)),
            done => return done,
        }
    }
    fs::rename(from, to)
}

pub fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    fs::create_dir_all(path.parent().ok_or(tr("Ungültiger Pfad"))?).ctx(tr("Ordner anlegen"))?;
    let tmp = path.with_extension("tmp");
    let mut file = fs::File::create(&tmp).ctx(tr("Speichern"))?;
    file.write_all(data).and_then(|()| file.sync_all()).ctx(tr("Speichern"))?;
    drop(file);
    rename(&tmp, path).ctx(tr("Speichern"))
}

pub fn save<T: Serialize>(name: &str, value: &T) -> Result<()> {
    if UNREADABLE.lock().unwrap().iter().any(|n| n == name) {
        return Err(unreadable(name));
    }
    write_atomic(&ROOT.join(name), &serde_json::to_vec_pretty(value).ctx(tr("Speichern"))?)
}

pub fn new_id(name: &str, existing: &[Instance]) -> String {
    let mut slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    slug.truncate(40);
    let slug = format!("i-{}", slug.trim_matches('-'));
    let mut id = slug.clone();
    let mut n = 2;
    while existing.iter().any(|i| i.id == id) || ROOT.join("instances").join(&id).exists() {
        id = format!("{slug}-{n}");
        n += 1;
    }
    id
}

pub fn recycle(path: &Path) -> Result<()> {
    use windows_sys::Win32::UI::Shell::{FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW, SHFileOperationW};
    if !path.starts_with(&*ROOT) || path == ROOT.as_path() {
        return Err(tr("Nur Dateien im Launcher-Ordner können gelöscht werden").into());
    }
    let mut from: Vec<u16> = path.as_os_str().encode_wide().map(|c| if c == b'/' as u16 { b'\\' as u16 } else { c }).collect();
    from.extend([0, 0]);
    let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
    op.wFunc = FO_DELETE;
    op.pFrom = from.as_ptr();
    op.fFlags = (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16;
    match unsafe { SHFileOperationW(&mut op) } {
        0 => Ok(()),
        code => Err(tf!("Löschen fehlgeschlagen (Code {code})"; code = code)),
    }
}

pub fn open(target: &str) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let wide: Vec<u16> = std::ffi::OsStr::new(target).encode_wide().chain([0]).collect();
    let verb: Vec<u16> = "open".encode_utf16().chain([0]).collect();
    unsafe {
        ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), wide.as_ptr(), std::ptr::null(), std::ptr::null(), 1);
    }
}

pub fn open_dir(path: &Path) {
    let _ = fs::create_dir_all(path);
    open(&path.to_string_lossy());
}

pub fn protect(data: &[u8], decrypt: bool) -> Result<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CryptProtectData, CryptUnprotectData};
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
    let null = std::ptr::null_mut();
    unsafe {
        let ok = if decrypt {
            CryptUnprotectData(&input, null as _, std::ptr::null(), null as _, std::ptr::null(), 0, &mut out)
        } else {
            CryptProtectData(&input, std::ptr::null(), std::ptr::null(), null as _, std::ptr::null(), 0, &mut out)
        };
        if ok == 0 {
            return Err(tr("Windows-Verschlüsselung fehlgeschlagen").into());
        }
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retro_themes_fall_back() {
        let theme = |json: &str| {
            let mut s: Settings = serde_json::from_str(json).unwrap();
            s.keep_look();
            s.theme
        };
        assert_eq!(theme(r#"{"theme":"minze","other":"funk"}"#), "minze");
        assert_eq!(theme(r#"{"theme":"nachtblau","other":"nacht"}"#), "nacht");
        assert_eq!(theme(r#"{"theme":"geraet"}"#), "keks");
        assert_eq!(theme(r#"{"theme":"silber","other":"creme"}"#), "keks");
    }

    #[test]
    fn broken_file_is_copied_and_missing_file_is_empty() {
        assert!(load::<Vec<Instance>>("test-missing.json").unwrap().is_empty());
        write_atomic(&ROOT.join("test-broken.json"), b"[{").unwrap();
        assert!(load::<Vec<Instance>>("test-broken.json").is_err());
        assert_eq!(fs::read(ROOT.join("test-broken.broken")).unwrap(), b"[{");
        save("test-broken.json", &Vec::<Instance>::new()).unwrap();
        assert!(load::<Vec<Instance>>("test-broken.json").unwrap().is_empty());
    }

    #[test]
    fn locked_file_is_never_overwritten() {
        use std::os::windows::fs::OpenOptionsExt;
        let path = ROOT.join("test-locked.json");
        write_atomic(&path, b"[]").unwrap();
        let lock = fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
        assert!(load::<Vec<Instance>>("test-locked.json").is_err());
        drop(lock);
        assert!(save("test-locked.json", &vec![Instance::default()]).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"[]");
    }

    #[test]
    fn dpapi_round_trip() {
        let secret = protect(b"token", false).unwrap();
        assert_ne!(secret, b"token");
        assert_eq!(protect(&secret, true).unwrap(), b"token");
    }

    #[test]
    fn recycle_stays_inside_root() {
        assert!(recycle(Path::new("C:\\Windows")).is_err());
        assert!(recycle(&ROOT).is_err());
    }
}
