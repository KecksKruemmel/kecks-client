use crate::lang::tr;
use crate::modrinth::{Hit, Kind};
use crate::net::{AGENT, Ctx, Download, Progress, Result, encode, fetch_all, safe_join};
use crate::store::{self, Instance, Loader, ROOT};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const API: &str = "https://api.curseforge.com/v1";
const GAME: &str = "432";
const HOSTS: [&str; 3] = ["https://edge.forgecdn.net/", "https://mediafilez.forgecdn.net/", "https://media.forgecdn.net/"];

static KEY: Mutex<String> = Mutex::new(String::new());

pub fn has_key() -> bool {
    !KEY.lock().unwrap().is_empty()
}

pub fn load_key() -> String {
    let key = fs::read(ROOT.join("curseforge.key"))
        .ok()
        .and_then(|data| store::protect(&data, true).ok())
        .and_then(|raw| String::from_utf8(raw).ok())
        .unwrap_or_default();
    *KEY.lock().unwrap() = key.clone();
    key
}

pub fn save_key(key: &str) -> Result<()> {
    let key = key.trim();
    let path = ROOT.join("curseforge.key");
    if key.is_empty() {
        let _ = fs::remove_file(path);
    } else {
        store::write_atomic(&path, &store::protect(key.as_bytes(), false)?)?;
    }
    *KEY.lock().unwrap() = key.into();
    Ok(())
}

fn request(path: &str, query: &[(&str, String)], body: Option<Value>) -> Result<Value> {
    let key = KEY.lock().unwrap().clone();
    if key.is_empty() {
        return Err(tr("CurseForge braucht einen API-Schlüssel").into());
    }
    let q: Vec<String> = query.iter().map(|(k, v)| format!("{k}={}", encode(v))).collect();
    let url = if q.is_empty() { format!("{API}/{path}") } else { format!("{API}/{path}?{}", q.join("&")) };
    let result = match body {
        Some(b) => AGENT.post(&url).header("x-api-key", &key).send_json(&b),
        None => AGENT.get(&url).header("x-api-key", &key).call(),
    };
    let mut res = result.map_err(|e| {
        let text = e.to_string();
        if text.contains("401") || text.contains("403") { tr("CurseForge lehnt den Schlüssel ab").to_string() } else { format!("CurseForge: {text}") }
    })?;
    res.body_mut().with_config().limit(32 << 20).read_json().ctx("CurseForge")
}

fn class(kind: Kind) -> &'static str {
    match kind {
        Kind::Mod => "6",
        Kind::ResourcePack => "12",
        Kind::Shader => "6552",
        Kind::Modpack => "4471",
    }
}

fn filters(kind: Kind, instance: Option<&Instance>) -> Vec<(&'static str, String)> {
    let mut q = Vec::new();
    if let Some(i) = instance.filter(|_| kind != Kind::Modpack) {
        q.push(("gameVersion", i.version.clone()));
        if kind == Kind::Mod && i.loader != Loader::Vanilla {
            q.push(("modLoaderType", "4".into()));
        }
    }
    q
}

pub fn search(text: &str, kind: Kind, instance: Option<&Instance>, sort: &str) -> Result<Vec<Hit>> {
    let field = match sort {
        "downloads" => "6",
        "updated" => "3",
        "newest" => "11",
        _ => "2",
    };
    let mut q = vec![
        ("gameId", GAME.to_string()),
        ("classId", class(kind).into()),
        ("searchFilter", text.trim().into()),
        ("sortField", field.into()),
        ("sortOrder", "desc".into()),
        ("pageSize", "30".into()),
    ];
    q.extend(filters(kind, instance));
    let res = request("mods/search", &q, None)?;
    Ok(res["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            Some(Hit {
                project_id: m["id"].as_u64()?.to_string(),
                title: m["name"].as_str()?.into(),
                description: m["summary"].as_str().unwrap_or_default().into(),
                author: m["authors"][0]["name"].as_str().unwrap_or_default().into(),
                downloads: m["downloadCount"].as_f64().unwrap_or(0.0) as u64,
                icon_url: m["logo"]["thumbnailUrl"].as_str().map(String::from),
            })
        })
        .collect())
}

fn project_id(id: &str) -> Result<u64> {
    id.parse().map_err(|_| tr("Ungültige Projekt-ID").to_string())
}

fn newest(project: u64, kind: Kind, instance: Option<&Instance>) -> Result<Value> {
    let mut q = vec![("pageSize", "50".to_string())];
    q.extend(filters(kind, instance));
    let res = request(&format!("mods/{project}/files"), &q, None)?;
    let mut files: Vec<Value> = res["data"].as_array().cloned().unwrap_or_default();
    files.retain(|f| f["isAvailable"] != false);
    files.sort_by(|a, b| b["fileDate"].as_str().cmp(&a["fileDate"].as_str()));
    files.iter().find(|f| f["releaseType"] == 1).or(files.first()).cloned().ok_or_else(|| tr("Keine passende Datei für diese Version").to_string())
}

fn download(file: &Value, dir: &Path) -> Result<Download> {
    let url = file["downloadUrl"].as_str().ok_or(tr("Der Autor erlaubt den Download nur auf CurseForge"))?;
    if !HOSTS.iter().any(|h| url.starts_with(h)) {
        return Err(tr("Download von einer fremden Adresse").into());
    }
    let name = file["fileName"].as_str().filter(|n| !n.contains(['/', '\\'])).ok_or(tr("Ungültiger Dateiname"))?;
    let sha1 = file["hashes"].as_array().into_iter().flatten().find(|h| h["algo"] == 1).and_then(|h| h["value"].as_str()).map(String::from);
    Ok(Download { url: url.into(), path: safe_join(dir, name)?, sha1, size: file["fileLength"].as_u64() })
}

pub fn install(project: &str, kind: Kind, instance: &Instance, progress: &Progress) -> Result<usize> {
    if kind == Kind::Mod && instance.loader == Loader::Vanilla {
        return Err(tr("Mods brauchen eine Fabric- oder Quilt-Instanz").into());
    }
    progress.set("CurseForge", 0, 0);
    let dir = instance.dir().join(kind.folder());
    let first = project_id(project)?;
    let mut seen = HashSet::new();
    let mut queue = vec![first];
    let mut files = Vec::new();
    while let Some(id) = queue.pop() {
        if !seen.insert(id) {
            continue;
        }
        let file = newest(id, kind, Some(instance))?;
        match download(&file, &dir) {
            Ok(d) => files.push(d),
            Err(e) if id == first => return Err(e),
            Err(_) => continue,
        }
        for dep in file["dependencies"].as_array().into_iter().flatten() {
            if dep["relationType"] == 3
                && let Some(m) = dep["modId"].as_u64()
            {
                queue.push(m);
            }
        }
    }
    fetch_all(tr("Download"), &files, progress)?;
    Ok(files.len())
}

pub fn modpack_file(project: &str, progress: &Progress) -> Result<PathBuf> {
    progress.set(tr("Modpack laden"), 0, 0);
    let file = newest(project_id(project)?, Kind::Modpack, None)?;
    let item = download(&file, &ROOT.join("downloads"))?;
    item.fetch()?;
    Ok(item.path)
}

pub fn is_pack(pack: &Path) -> bool {
    fs::File::open(pack).ok().and_then(|f| zip::ZipArchive::new(f).ok()).is_some_and(|mut z| z.by_name("manifest.json").is_ok() && z.by_name("modrinth.index.json").is_err())
}

fn manifest(pack: &Path) -> Result<(zip::ZipArchive<fs::File>, Value)> {
    let mut zip = zip::ZipArchive::new(fs::File::open(pack).ctx(tr("Modpack öffnen"))?).ctx(tr("Kein gültiges Modpack"))?;
    let manifest: Value = {
        let entry = zip.by_name("manifest.json").map_err(|_| tr("Kein gültiges Modpack"))?;
        serde_json::from_reader(entry.take(8 << 20)).ctx(tr("Modpack-Index"))?
    };
    Ok((zip, manifest))
}

fn resolve(manifest: &Value) -> Result<HashMap<u64, Value>> {
    let ids: Vec<u64> = manifest["files"].as_array().into_iter().flatten().filter_map(|f| f["fileID"].as_u64()).collect();
    let mut out = HashMap::new();
    for chunk in ids.chunks(100) {
        let res = request("mods/files", &[], Some(json!({ "fileIds": chunk })))?;
        for file in res["data"].as_array().into_iter().flatten() {
            if let Some(id) = file["id"].as_u64() {
                out.insert(id, file.clone());
            }
        }
    }
    Ok(out)
}

pub fn pack_contents(pack: &Path) -> Result<(String, Vec<String>)> {
    let (_, manifest) = manifest(pack)?;
    let mut names: Vec<String> = resolve(&manifest)?.values().filter_map(|f| f["fileName"].as_str().map(|n| format!("mods/{n}"))).collect();
    names.sort_by_key(|n| n.to_lowercase());
    Ok((manifest["name"].as_str().unwrap_or("Modpack").into(), names))
}

pub fn import_pack(pack: &Path, instance: &mut Instance, skip: &HashSet<String>, progress: &Progress) -> Result<usize> {
    let (mut zip, manifest) = manifest(pack)?;
    instance.version = manifest["minecraft"]["version"].as_str().ok_or(tr("Modpack ohne Minecraft-Version"))?.into();
    let loader = manifest["minecraft"]["modLoaders"].as_array().into_iter().flatten().find(|l| l["primary"] == true).or(manifest["minecraft"]["modLoaders"][0].as_object().map(|_| &manifest["minecraft"]["modLoaders"][0]));
    let id = loader.and_then(|l| l["id"].as_str()).unwrap_or_default();
    (instance.loader, instance.loader_version) = if let Some(v) = id.strip_prefix("fabric-") {
        (Loader::Fabric, v.into())
    } else if let Some(v) = id.strip_prefix("quilt-") {
        (Loader::Quilt, v.into())
    } else if id.starts_with("forge-") || id.starts_with("neoforge-") {
        return Err(tr("Forge- und NeoForge-Modpacks werden noch nicht unterstützt").into());
    } else {
        (Loader::Vanilla, String::new())
    };
    if instance.name.is_empty() {
        instance.name = manifest["name"].as_str().unwrap_or("Modpack").into();
    }
    let dir = instance.dir();
    progress.set("CurseForge", 0, 0);
    let resolved = resolve(&manifest)?;
    let mut files = Vec::new();
    let mut skipped = 0;
    for entry in manifest["files"].as_array().into_iter().flatten() {
        let Some(file) = entry["fileID"].as_u64().and_then(|id| resolved.get(&id)) else { continue };
        if file["fileName"].as_str().is_some_and(|n| skip.contains(&format!("mods/{n}"))) {
            continue;
        }
        match download(file, &dir.join("mods")) {
            Ok(d) => files.push(d),
            Err(_) => skipped += 1,
        }
    }
    fetch_all(tr("Modpack"), &files, progress)?;
    let overrides = format!("{}/", manifest["overrides"].as_str().unwrap_or("overrides"));
    crate::modrinth::unpack_overrides(&mut zip, &[overrides.as_str()], &dir)?;
    Ok(skipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_checks_host_and_name() {
        let ok = json!({"downloadUrl": "https://edge.forgecdn.net/files/1/2/a.jar", "fileName": "a.jar", "fileLength": 5, "hashes": [{"algo": 2, "value": "x"}, {"algo": 1, "value": "abc"}]});
        let d = download(&ok, Path::new("mods")).unwrap();
        assert_eq!(d.sha1.as_deref(), Some("abc"));
        assert!(download(&json!({"downloadUrl": "https://evil.example/a.jar", "fileName": "a.jar"}), Path::new("mods")).is_err());
        assert!(download(&json!({"downloadUrl": "https://edge.forgecdn.net/a.jar", "fileName": "../a.jar"}), Path::new("mods")).is_err());
        assert!(download(&json!({"downloadUrl": null, "fileName": "a.jar"}), Path::new("mods")).is_err());
        assert!(project_id("12x").is_err());
    }
}
