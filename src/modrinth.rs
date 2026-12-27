use crate::lang::tr;
use crate::net::{AGENT, Ctx, Download, Progress, Result, fetch_all, get_json, safe_join, sha1_hex};
use crate::store::{Instance, Loader};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const API: &str = "https://api.modrinth.com/v2";

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Mod,
    Shader,
    ResourcePack,
    Modpack,
}

impl Kind {
    pub const ALL: [(Kind, &'static str); 4] = [(Kind::Mod, "Mods"), (Kind::Shader, "Shader"), (Kind::ResourcePack, "Resourcepacks"), (Kind::Modpack, "Modpacks")];

    fn slug(self) -> &'static str {
        match self {
            Kind::Mod => "mod",
            Kind::Shader => "shader",
            Kind::ResourcePack => "resourcepack",
            Kind::Modpack => "modpack",
        }
    }

    pub fn folder(self) -> &'static str {
        match self {
            Kind::Shader => "shaderpacks",
            Kind::ResourcePack => "resourcepacks",
            _ => "mods",
        }
    }
}

#[derive(Clone, Deserialize)]
pub struct Hit {
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub downloads: u64,
    pub icon_url: Option<String>,
}

fn url(path: &str, query: &[(&str, String)]) -> String {
    let q: Vec<String> = query.iter().map(|(k, v)| format!("{k}={}", crate::net::encode(v))).collect();
    format!("{API}/{path}?{}", q.join("&"))
}

fn loaders(loader: Loader) -> Vec<&'static str> {
    match loader {
        Loader::Fabric => vec!["fabric"],
        Loader::Quilt => vec!["quilt", "fabric"],
        Loader::Vanilla => vec![],
    }
}

pub const CATEGORIES: [(&str, &str); 8] = [
    ("optimization", "Performance"),
    ("utility", "Werkzeuge"),
    ("decoration", "Deko"),
    ("adventure", "Abenteuer"),
    ("technology", "Technik"),
    ("magic", "Magie"),
    ("storage", "Lager"),
    ("worldgen", "Welt"),
];

pub const SORTS: [(&str, &str); 4] = [("relevance", "Passend"), ("downloads", "Beliebt"), ("updated", "Aktualisiert"), ("newest", "Neu")];

pub fn search(text: &str, kind: Kind, instance: Option<&Instance>, category: Option<&str>, sort: &str) -> Result<Vec<Hit>> {
    let mut facets = vec![vec![format!("project_type:{}", kind.slug())]];
    if let Some(i) = instance.filter(|_| kind != Kind::Modpack) {
        facets.push(vec![format!("versions:{}", i.version)]);
        if kind == Kind::Mod {
            facets.push(loaders(i.loader).iter().map(|l| format!("categories:{l}")).collect());
        }
    }
    if kind == Kind::Modpack {
        facets.push(vec!["categories:fabric".into(), "categories:quilt".into()]);
    }
    if let Some(c) = category.filter(|_| kind == Kind::Mod) {
        facets.push(vec![format!("categories:{c}")]);
    }
    let index = if sort == "relevance" && text.trim().is_empty() { "downloads" } else { sort };
    let res: Value = get_json(&url("search", &[("query", text.trim().into()), ("facets", json!(facets).to_string()), ("limit", "30".into()), ("index", index.into())]))?;
    serde_json::from_value(res["hits"].clone()).ctx(tr("Modrinth"))
}

fn newest(project: &str, kind: Kind, instance: Option<&Instance>) -> Result<Value> {
    let mut query = Vec::new();
    if let Some(i) = instance {
        query.push(("game_versions", json!([i.version]).to_string()));
        if kind == Kind::Mod {
            query.push(("loaders", json!(loaders(i.loader)).to_string()));
        }
    }
    let list: Vec<Value> = get_json(&url(&format!("project/{}/version", safe_id(project)?), &query))?;
    list.iter()
        .find(|v| v["version_type"] == "release")
        .or(list.first())
        .cloned()
        .ok_or_else(|| "Keine passende Datei für diese Version".into())
}

fn safe_id(id: &str) -> Result<&str> {
    if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) { Ok(id) } else { Err(tr("Ungültige Projekt-ID").into()) }
}

fn primary(version: &Value, dir: &Path) -> Result<Download> {
    let files = version["files"].as_array().ok_or(tr("Version ohne Datei"))?;
    let file = files.iter().find(|f| f["primary"] == true).or(files.first()).ok_or(tr("Version ohne Datei"))?;
    let name = file["filename"].as_str().filter(|n| !n.contains(['/', '\\'])).ok_or(tr("Ungültiger Dateiname"))?;
    Ok(Download {
        url: file["url"].as_str().ok_or(tr("Download fehlt"))?.into(),
        path: safe_join(dir, name)?,
        sha1: file["hashes"]["sha1"].as_str().map(String::from),
        size: file["size"].as_u64(),
    })
}

fn hashes(dir: &Path) -> HashMap<String, PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jar" || x == "disabled" || x == "zip"))
        .filter_map(|p| Some((sha1_hex(&fs::read(&p).ok()?), p)))
        .collect()
}

fn post(path: &str, body: Value) -> Result<Value> {
    AGENT.post(format!("{API}/{path}")).send_json(&body).ctx(tr("Modrinth"))?.body_mut().with_config().limit(32 << 20).read_json().ctx(tr("Modrinth"))
}

pub fn installed_projects(dir: &Path) -> Result<HashSet<String>> {
    let local: Vec<String> = hashes(dir).into_keys().collect();
    if local.is_empty() {
        return Ok(HashSet::new());
    }
    let found = post("version_files", json!({"hashes": local, "algorithm": "sha1"}))?;
    Ok(found.as_object().into_iter().flatten().filter_map(|(_, v)| v["project_id"].as_str().map(String::from)).collect())
}

pub fn install(project: &str, kind: Kind, instance: &Instance, progress: &Progress) -> Result<usize> {
    if kind == Kind::Mod && instance.loader == Loader::Vanilla {
        return Err(tr("Mods brauchen eine Fabric- oder Quilt-Instanz").into());
    }
    progress.set(tr("Modrinth"), 0, 0);
    let dir = instance.dir().join(kind.folder());
    let mut done = installed_projects(&dir)?;
    done.remove(project);
    let mut queue = vec![project.to_string()];
    let mut files = Vec::new();
    while let Some(id) = queue.pop() {
        if !done.insert(id.clone()) {
            continue;
        }
        let version = newest(&id, kind, Some(instance))?;
        files.push(primary(&version, &dir)?);
        for dep in version["dependencies"].as_array().into_iter().flatten() {
            if dep["dependency_type"] == "required"
                && let Some(p) = dep["project_id"].as_str()
            {
                queue.push(p.into());
            }
        }
    }
    fetch_all("Download", &files, progress)?;
    Ok(files.len())
}

pub fn count_updates(instance: &Instance) -> Result<usize> {
    Ok(pending(instance)?.len())
}

fn pending(instance: &Instance) -> Result<Vec<(PathBuf, Download)>> {
    let dir = instance.dir().join("mods");
    let local = hashes(&dir);
    if local.is_empty() || instance.loader == Loader::Vanilla {
        return Ok(Vec::new());
    }
    let latest = post(
        "version_files/update",
        json!({"hashes": local.keys().collect::<Vec<_>>(), "algorithm": "sha1", "loaders": loaders(instance.loader), "game_versions": [instance.version]}),
    )?;
    let mut updates = Vec::new();
    for (hash, version) in latest.as_object().into_iter().flatten() {
        let Some(old) = local.get(hash) else { continue };
        let mut new = primary(version, &dir)?;
        if new.sha1.as_deref() == Some(hash) {
            continue;
        }
        if old.extension().is_some_and(|x| x == "disabled") {
            let mut p = new.path.into_os_string();
            p.push(".disabled");
            new.path = p.into();
        }
        updates.push((old.clone(), new));
    }
    Ok(updates)
}

pub fn update_mods(instance: &Instance, progress: &Progress) -> Result<usize> {
    progress.set(tr("Updates suchen"), 0, 0);
    let updates = pending(instance)?;
    let stage = instance.dir().join("mod-updates");
    let downloads = staged(&updates, &stage);
    fetch_all("Updates", &downloads, progress)?;
    let mut replaced = HashSet::new();
    for (old, new) in &updates {
        if !replaced.contains(old) {
            crate::store::recycle(old)?;
        }
        if replaced.insert(&new.path) {
            crate::store::rename(&in_stage(new, &stage), &new.path).ctx(tr("Umbenennen"))?;
        }
    }
    let _ = fs::remove_dir_all(stage);
    Ok(updates.len())
}

fn in_stage(new: &Download, stage: &Path) -> PathBuf {
    stage.join(new.path.file_name().unwrap_or_default())
}

fn staged(updates: &[(PathBuf, Download)], stage: &Path) -> Vec<Download> {
    let mut seen = HashSet::new();
    updates
        .iter()
        .map(|(_, new)| Download { path: in_stage(new, stage), ..new.clone() })
        .filter(|d| seen.insert(d.path.clone()))
        .collect()
}

const PACK_HOSTS: [&str; 4] = ["https://cdn.modrinth.com/", "https://github.com/", "https://raw.githubusercontent.com/", "https://gitlab.com/"];

pub fn modpack_file(project: &str, progress: &Progress) -> Result<PathBuf> {
    progress.set(tr("Modpack laden"), 0, 0);
    let version = newest(project, Kind::Modpack, None)?;
    let download = primary(&version, &crate::store::ROOT.join("downloads"))?;
    download.fetch()?;
    Ok(download.path)
}

fn pack_index(pack: &Path) -> Result<(zip::ZipArchive<fs::File>, Value)> {
    let mut zip = zip::ZipArchive::new(fs::File::open(pack).ctx(tr("Modpack öffnen"))?).ctx(tr("Kein gültiges Modpack"))?;
    let index: Value = {
        let entry = zip.by_name("modrinth.index.json").map_err(|_| "Kein Modrinth-Modpack (.mrpack)")?;
        serde_json::from_reader(entry.take(8 << 20)).ctx(tr("Modpack-Index"))?
    };
    Ok((zip, index))
}

fn client_files(index: &Value) -> impl Iterator<Item = &Value> {
    index["files"].as_array().into_iter().flatten().filter(|f| f["env"]["client"] != "unsupported")
}

pub fn pack_contents(pack: &Path) -> Result<(String, Vec<String>)> {
    if crate::curseforge::is_pack(pack) {
        return crate::curseforge::pack_contents(pack);
    }
    let (_, index) = pack_index(pack)?;
    let mut files: Vec<String> = client_files(&index).filter_map(|f| f["path"].as_str().map(String::from)).collect();
    files.sort_by_key(|f| f.to_lowercase());
    Ok((index["name"].as_str().unwrap_or("Modpack").into(), files))
}

pub fn import_pack(pack: &Path, instance: &mut Instance, skip: &HashSet<String>, progress: &Progress) -> Result<usize> {
    if crate::curseforge::is_pack(pack) {
        return crate::curseforge::import_pack(pack, instance, skip, progress);
    }
    let (mut zip, index) = pack_index(pack)?;
    let deps = &index["dependencies"];
    instance.version = deps["minecraft"].as_str().ok_or(tr("Modpack ohne Minecraft-Version"))?.into();
    (instance.loader, instance.loader_version) = if let Some(v) = deps["fabric-loader"].as_str() {
        (Loader::Fabric, v.into())
    } else if let Some(v) = deps["quilt-loader"].as_str() {
        (Loader::Quilt, v.into())
    } else if deps["forge"].is_string() || deps["neoforge"].is_string() {
        return Err(tr("Forge- und NeoForge-Modpacks werden noch nicht unterstützt").into());
    } else {
        (Loader::Vanilla, String::new())
    };
    if instance.loader_version == "latest" {
        instance.loader_version.clear();
    }
    if instance.name.is_empty() {
        instance.name = index["name"].as_str().unwrap_or("Modpack").into();
    }

    let dir = instance.dir();
    let mut files = Vec::new();
    for f in client_files(&index) {
        if f["path"].as_str().is_some_and(|p| skip.contains(p)) {
            continue;
        }
        let link = f["downloads"][0].as_str().filter(|u| PACK_HOSTS.iter().any(|h| u.starts_with(h))).ok_or(tr("Modpack lädt von einer fremden Adresse"))?;
        files.push(Download {
            url: link.into(),
            path: safe_join(&dir, f["path"].as_str().ok_or(tr("Modpack-Datei ohne Pfad"))?)?,
            sha1: f["hashes"]["sha1"].as_str().map(String::from),
            size: f["fileSize"].as_u64(),
        });
    }
    fetch_all("Modpack", &files, progress)?;

    unpack_overrides(&mut zip, &["overrides/", "client-overrides/"], &dir)?;
    Ok(0)
}

pub fn unpack_overrides(zip: &mut zip::ZipArchive<fs::File>, prefixes: &[&str], dir: &Path) -> Result<()> {
    let mut unpacked = 0u64;
    for prefix in prefixes {
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).ctx(tr("Modpack"))?;
            let Some(rel) = entry.name().ctx(tr("Modpack"))?.strip_prefix(prefix).map(String::from) else { continue };
            if rel.is_empty() || entry.is_dir() {
                continue;
            }
            let target = safe_join(dir, &rel)?;
            unpacked += entry.size();
            if unpacked > 4 << 30 {
                return Err(tr("Modpack ist zu groß").into());
            }
            fs::create_dir_all(target.parent().ok_or(tr("Modpack"))?).ctx(tr("Modpack entpacken"))?;
            let size = entry.size();
            std::io::copy(&mut (&mut entry).take(size), &mut fs::File::create(target).ctx(tr("Modpack entpacken"))?).ctx(tr("Modpack entpacken"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_is_encoded() {
        assert_eq!(url("search", &[("query", "a&b ü".into())]), format!("{API}/search?query=a%26b%20%C3%BC"));
        assert!(safe_id("../x").is_err());
    }

    #[test]
    fn updates_download_beside_the_mods() {
        let new = Download { url: "https://cdn.modrinth.com/a.jar".into(), path: "mods/a-3.jar".into(), sha1: None, size: None };
        let updates = [(PathBuf::from("mods/a-1.jar"), new.clone()), (PathBuf::from("mods/a-2.jar"), new)];
        let downloads = staged(&updates, Path::new("mod-updates"));
        assert_eq!(downloads.len(), 1);
        assert_eq!(downloads[0].path, Path::new("mod-updates").join("a-3.jar"));
    }

    #[test]
    #[ignore = "network"]
    fn live_search_and_pack() {
        let instance = Instance { version: "1.21.11".into(), loader: Loader::Fabric, ..Default::default() };
        let hits = search("", Kind::Mod, Some(&instance), Some("optimization"), "downloads").unwrap();
        assert!(hits.iter().any(|h| h.title == "Sodium"));
        let packs = search("", Kind::Modpack, None, None, "downloads").unwrap();
        let file = modpack_file(&packs[0].project_id, &Progress::default()).unwrap();
        let (name, files) = pack_contents(&file).unwrap();
        assert!(!name.is_empty() && files.iter().any(|f| f.starts_with("mods/")), "{name} {files:?}");
    }
}
