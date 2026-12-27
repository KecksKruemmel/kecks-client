use crate::lang::tr;
use crate::net::{Ctx, Result, safe_join};
use crate::store::{ROOT, recycle};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub enabled: bool,
}

pub fn list(dir: &Path, extensions: &[&str]) -> Vec<Entry> {
    let mut out: Vec<Entry> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            let file = e.file_name().to_string_lossy().into_owned();
            let (name, enabled) = match file.strip_suffix(".disabled") {
                Some(n) => (n.to_string(), false),
                None => (file.clone(), true),
            };
            let fits = extensions.is_empty() && meta.is_dir() || extensions.iter().any(|x| name.to_lowercase().ends_with(x));
            fits.then(|| Entry { path: e.path(), name, size: meta.len(), enabled })
        })
        .collect();
    out.sort_by_key(|e| e.name.to_lowercase());
    out
}

pub fn toggle(entry: &Entry) -> Result<()> {
    let target = if entry.enabled {
        let mut p = entry.path.clone().into_os_string();
        p.push(".disabled");
        PathBuf::from(p)
    } else {
        entry.path.with_extension("")
    };
    if target.exists() {
        return Err(tr("Die Datei gibt es schon").into());
    }
    crate::store::rename(&entry.path, &target).ctx(tr("Umschalten"))
}

pub fn add_file(source: &Path, dir: &Path) -> Result<()> {
    fs::create_dir_all(dir).ctx(tr("Ordner anlegen"))?;
    let target = dir.join(source.file_name().ok_or(tr("Ungültige Datei"))?);
    if target.exists() {
        return Err(tr("Die Datei gibt es schon").into());
    }
    fs::copy(source, target).ctx(tr("Kopieren"))?;
    Ok(())
}

pub fn in_use(world: &Path) -> bool {
    const ERROR_LOCK_VIOLATION: i32 = 33;
    fs::read(world.join("session.lock")).is_err_and(|e| e.raw_os_error() == Some(ERROR_LOCK_VIOLATION))
}

fn zip_dir(zip: &mut zip::ZipWriter<fs::File>, base: &Path, dir: &Path) -> Result<()> {
    for entry in fs::read_dir(dir).ctx(tr("Welt lesen"))? {
        let entry = entry.ctx(tr("Welt lesen"))?;
        let path = entry.path();
        let kind = entry.file_type().ctx(tr("Welt lesen"))?;
        if kind.is_dir() {
            zip_dir(zip, base, &path)?;
        } else if kind.is_file() && entry.file_name() != "session.lock" {
            let name = path.strip_prefix(base).ctx(tr("Welt lesen"))?.to_string_lossy().replace('\\', "/");
            zip.start_file(name, zip::write::SimpleFileOptions::default().large_file(true)).ctx(tr("Backup"))?;
            std::io::copy(&mut fs::File::open(&path).ctx(tr("Welt lesen"))?, zip).ctx(tr("Backup"))?;
        }
    }
    Ok(())
}

pub fn backup_world(instance_id: &str, world: &Entry) -> Result<PathBuf> {
    if in_use(&world.path) {
        return Err(tr("Die Welt ist gerade in Minecraft offen").into());
    }
    let dir = ROOT.join("backups").join(instance_id);
    fs::create_dir_all(&dir).ctx(tr("Backup-Ordner"))?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let target = dir.join(format!("{}__{stamp}.zip", world.name));
    let part = target.with_extension("part");
    let mut zip = zip::ZipWriter::new(fs::File::create(&part).ctx(tr("Backup"))?);
    let result = zip_dir(&mut zip, &world.path, &world.path).and_then(|()| zip.finish().map(drop).ctx(tr("Backup")));
    if let Err(e) = result {
        let _ = fs::remove_file(&part);
        return Err(e);
    }
    crate::store::rename(&part, &target).ctx(tr("Backup"))?;
    Ok(target)
}

pub fn restore_world(backup: &Path, saves: &Path) -> Result<String> {
    let stem = backup.file_stem().ok_or(tr("Ungültiges Backup"))?.to_string_lossy().into_owned();
    let world = stem.rsplit_once("__").map_or(stem.as_str(), |s| s.0);
    let mut name = world.to_string();
    let mut n = 2;
    while saves.join(&name).exists() {
        name = format!("{world} ({n})");
        n += 1;
    }
    let target = saves.join(&name);
    let mut zip = zip::ZipArchive::new(fs::File::open(backup).ctx(tr("Backup öffnen"))?).ctx(tr("Backup öffnen"))?;
    let result = (|| {
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).ctx(tr("Backup lesen"))?;
            if entry.is_dir() {
                continue;
            }
            let file = safe_join(&target, &entry.name().ctx(tr("Backup lesen"))?)?;
            fs::create_dir_all(file.parent().ok_or(tr("Backup"))?).ctx(tr("Wiederherstellen"))?;
            std::io::copy(&mut entry, &mut fs::File::create(file).ctx(tr("Wiederherstellen"))?).ctx(tr("Wiederherstellen"))?;
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = recycle(&target);
    }
    result.map(|()| name)
}

pub struct ServerStatus {
    pub online: u64,
    pub max: u64,
    pub millis: u128,
}

fn varint(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let byte = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

fn read_varint(r: &mut impl Read) -> Result<u32> {
    let mut v = 0;
    for shift in (0..35).step_by(7) {
        let mut b = [0];
        r.read_exact(&mut b).ctx(tr("Server"))?;
        v |= u32::from(b[0] & 0x7f) << shift;
        if b[0] & 0x80 == 0 {
            return Ok(v);
        }
    }
    Err(tr("Ungültige Antwort").into())
}

pub fn ping(address: &str) -> Result<ServerStatus> {
    let (host, port) = address.trim().split_once(':').unwrap_or((address.trim(), "25565"));
    let port: u16 = port.parse().ctx(tr("Port"))?;
    let addr = (host, port).to_socket_addrs().ctx(tr("Server"))?.next().ok_or(tr("Server nicht gefunden"))?;
    let started = std::time::Instant::now();
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5)).ctx(tr("Server"))?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ctx(tr("Server"))?;
    let millis = started.elapsed().as_millis();
    let mut hello = vec![0];
    varint(&mut hello, 767);
    varint(&mut hello, host.len() as u32);
    hello.extend(host.as_bytes());
    hello.extend(port.to_be_bytes());
    hello.push(1);
    let mut packet = Vec::new();
    varint(&mut packet, hello.len() as u32);
    packet.extend(hello);
    packet.extend([1, 0]);
    stream.write_all(&packet).ctx(tr("Server"))?;
    read_varint(&mut stream)?;
    read_varint(&mut stream)?;
    let len = read_varint(&mut stream)?;
    let mut json = vec![0; len.min(1 << 20) as usize];
    stream.read_exact(&mut json).ctx(tr("Server"))?;
    let v: serde_json::Value = serde_json::from_slice(&json).ctx(tr("Server"))?;
    Ok(ServerStatus { online: v["players"]["online"].as_u64().unwrap_or(0), max: v["players"]["max"].as_u64().unwrap_or(0), millis })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varints() {
        for v in [0, 1, 127, 128, 767, 25565, 2_097_151] {
            let mut out = Vec::new();
            varint(&mut out, v);
            assert_eq!(read_varint(&mut &out[..]).unwrap(), v);
        }
    }

    #[test]
    fn open_world_is_not_backed_up() {
        let path = ROOT.join("instances").join("test-lock").join("saves").join("Welt");
        fs::create_dir_all(&path).unwrap();
        assert!(!in_use(&path));
        fs::write(path.join("session.lock"), b"lock").unwrap();
        assert!(!in_use(&path));
        let lock = fs::OpenOptions::new().write(true).open(path.join("session.lock")).unwrap();
        lock.lock().unwrap();
        assert!(in_use(&path));
        let world = Entry { path, name: "Welt".into(), size: 0, enabled: true };
        assert!(backup_world("test-lock", &world).is_err());
    }

    #[test]
    fn world_backup_round_trip_and_mod_toggle() {
        let base = std::env::temp_dir().join(format!("kecks-test-{}", std::process::id()));
        let world = base.join("saves").join("Welt");
        fs::create_dir_all(world.join("region")).unwrap();
        fs::write(world.join("level.dat"), b"level").unwrap();
        fs::write(world.join("region").join("r.mca"), b"region").unwrap();
        let mut zip = zip::ZipWriter::new(fs::File::create(base.join("Welt__1.zip")).unwrap());
        zip_dir(&mut zip, &world, &world).unwrap();
        zip.finish().unwrap();
        let name = restore_world(&base.join("Welt__1.zip"), &base.join("saves")).unwrap();
        assert_eq!(name, "Welt (2)");
        assert_eq!(fs::read(base.join("saves").join(name).join("region").join("r.mca")).unwrap(), b"region");

        fs::write(base.join("a.jar"), b"x").unwrap();
        toggle(&list(&base, &[".jar"])[0]).unwrap();
        let off = list(&base, &[".jar"]).remove(0);
        assert!(!off.enabled && off.name == "a.jar");
        toggle(&off).unwrap();
        assert!(base.join("a.jar").exists());
        fs::remove_dir_all(base).unwrap();
    }
}
