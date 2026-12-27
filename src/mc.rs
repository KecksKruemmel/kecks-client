use crate::lang::tr;
use crate::tf;
use crate::net::{self, Ctx, Download, Progress, Result, fetch_all, get_json, safe_join};
use crate::store::{Instance, Loader, ROOT, Settings};
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const RUNTIMES: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

#[derive(Clone)]
pub struct Version {
    pub id: String,
    pub release: bool,
}

pub fn versions() -> Result<Vec<Version>> {
    let manifest: Value = get_json(MANIFEST)?;
    let mut out = Vec::new();
    for v in manifest["versions"].as_array().ok_or(tr("Versionsliste fehlt"))? {
        let (Some(id), Some(kind)) = (v["id"].as_str(), v["type"].as_str()) else { continue };
        if kind == "release" || kind == "snapshot" {
            out.push(Version { id: id.into(), release: kind == "release" });
        }
        if id == "1.8" {
            break;
        }
    }
    Ok(out)
}

pub struct Player {
    pub name: String,
    pub uuid: String,
    pub token: String,
    pub demo: bool,
}

pub struct Launch {
    pub java: PathBuf,
    pub args: Vec<String>,
    pub dir: PathBuf,
}

fn cached(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn cached_json(url: &str, path: &Path) -> Result<Value> {
    if let Some(v) = cached(path) {
        return Ok(v);
    }
    let bytes = net::get_bytes(url)?;
    let value = serde_json::from_slice(&bytes).ctx(url)?;
    crate::store::write_atomic(path, &bytes)?;
    Ok(value)
}

fn check_id(id: &str) -> Result<&str> {
    let ok = !id.starts_with('.') && id.chars().all(|c| c.is_ascii_alphanumeric() || ".-_+ ".contains(c));
    if ok && !id.is_empty() { Ok(id) } else { Err(tf!("Ungültige Version: {id}"; id = id)) }
}

fn vanilla_json(id: &str) -> Result<Value> {
    let path = ROOT.join("versions").join(check_id(id)?).join(format!("{id}.json"));
    if let Some(v) = cached(&path) {
        return Ok(v);
    }
    let manifest: Value = get_json(MANIFEST)?;
    let url = manifest["versions"]
        .as_array()
        .and_then(|list| list.iter().find(|v| v["id"] == id))
        .and_then(|v| v["url"].as_str())
        .ok_or_else(|| tf!("Minecraft {id} gibt es nicht"; id = id))?;
    cached_json(url, &path)
}

fn loader_json(instance: &mut Instance) -> Result<Value> {
    let meta = match instance.loader {
        Loader::Vanilla => return Ok(Value::Null),
        Loader::Fabric => "https://meta.fabricmc.net/v2/versions/loader",
        Loader::Quilt => "https://meta.quiltmc.org/v3/versions/loader",
    };
    let game = check_id(&instance.version)?.to_string();
    if instance.loader_version.is_empty() {
        let list: Value = get_json(&format!("{meta}/{game}"))?;
        let list = list.as_array().ok_or(tr("Loader-Liste fehlt"))?;
        let stable = |v: &&Value| v["loader"]["version"].as_str().is_some_and(|s| !s.contains("beta") && !s.contains("pre"));
        instance.loader_version = list
            .iter()
            .find(stable)
            .or(list.first())
            .and_then(|v| v["loader"]["version"].as_str())
            .ok_or_else(|| tf!("{} unterstützt {game} nicht", instance.loader.name(); game = game))?
            .into();
    }
    let loader = check_id(&instance.loader_version)?.to_string();
    let name = format!("{}-{loader}-{game}", instance.loader.name().to_lowercase());
    cached_json(&format!("{meta}/{game}/{loader}/profile/json"), &ROOT.join("versions").join(&name).join(format!("{name}.json")))
}

fn rules_allow(rules: &Value, features: &[&str]) -> bool {
    let Some(rules) = rules.as_array() else { return true };
    let mut allow = false;
    for rule in rules {
        let os = &rule["os"];
        let os_ok = os["name"].as_str().is_none_or(|n| n == "windows") && os["arch"].as_str().is_none_or(|a| a != "x86" && a != "arm64");
        let feature_ok = rule["features"]
            .as_object()
            .is_none_or(|f| f.iter().all(|(k, v)| features.contains(&k.as_str()) == v.as_bool().unwrap_or(false)));
        if os_ok && feature_ok {
            allow = rule["action"] == "allow";
        }
    }
    allow
}

fn maven_path(name: &str) -> Option<String> {
    let (name, ext) = name.split_once('@').unwrap_or((name, "jar"));
    let mut parts = name.split(':');
    let (group, artifact, version) = (parts.next()?, parts.next()?, parts.next()?);
    let classifier = parts.next().map(|c| format!("-{c}")).unwrap_or_default();
    Some(format!("{}/{artifact}/{version}/{artifact}-{version}{classifier}.{ext}", group.replace('.', "/")))
}

fn library_key(name: &str) -> String {
    let parts: Vec<&str> = name.split(':').collect();
    format!("{}:{}:{}", parts.first().unwrap_or(&""), parts.get(1).unwrap_or(&""), parts.get(3).unwrap_or(&""))
}

fn artifact(node: &Value, fallback_path: Option<String>, root: &Path) -> Result<Option<Download>> {
    let (Some(url), Some(path)) = (node["url"].as_str().filter(|u| !u.is_empty()), node["path"].as_str().map(String::from).or(fallback_path)) else {
        return Ok(None);
    };
    Ok(Some(Download { url: url.into(), path: safe_join(root, &path)?, sha1: node["sha1"].as_str().map(String::from), size: node["size"].as_u64() }))
}

#[derive(Default)]
struct Libraries {
    downloads: Vec<Download>,
    classpath: Vec<PathBuf>,
    natives: Vec<PathBuf>,
}

fn libraries(profiles: &[&Value]) -> Result<Libraries> {
    let root = ROOT.join("libraries");
    let mut out = Libraries::default();
    let mut seen = HashSet::new();
    for lib in profiles.iter().filter_map(|p| p["libraries"].as_array()).flatten() {
        if !rules_allow(&lib["rules"], &[]) {
            continue;
        }
        let name = lib["name"].as_str().ok_or(tr("Bibliothek ohne Namen"))?;
        if let Some(classifier) = lib["natives"]["windows"].as_str() {
            let node = &lib["downloads"]["classifiers"][classifier.replace("${arch}", "64")];
            if let Some(d) = artifact(node, None, &root)? {
                out.natives.push(d.path.clone());
                out.downloads.push(d);
            }
        }
        if !seen.insert(library_key(name)) {
            continue;
        }
        let download = if lib["downloads"].is_object() {
            artifact(&lib["downloads"]["artifact"], maven_path(name), &root)?
        } else {
            let path = maven_path(name).ok_or_else(|| tf!("Ungültige Bibliothek: {name}"; name = name))?;
            let base = lib["url"].as_str().unwrap_or("https://libraries.minecraft.net/");
            Some(Download { url: format!("{base}{path}"), path: safe_join(&root, &path)?, sha1: lib["sha1"].as_str().map(String::from), size: lib["size"].as_u64() })
        };
        if let Some(d) = download {
            out.classpath.push(d.path.clone());
            out.downloads.push(d);
        }
    }
    Ok(out)
}

fn assets(version: &Value, game_dir: &Path, progress: &Progress) -> Result<PathBuf> {
    let index = &version["assetIndex"];
    let id = check_id(index["id"].as_str().ok_or(tr("Asset-Index fehlt"))?)?;
    let root = ROOT.join("assets");
    let path = root.join("indexes").join(format!("{id}.json"));
    Download { url: index["url"].as_str().unwrap_or_default().into(), path: path.clone(), sha1: index["sha1"].as_str().map(String::from), size: index["size"].as_u64() }.fetch()?;
    let data: Value = serde_json::from_slice(&fs::read(&path).ctx(tr("Asset-Index"))?).ctx(tr("Asset-Index"))?;
    let objects = data["objects"].as_object().ok_or(tr("Asset-Index leer"))?;
    let mut list = Vec::new();
    let mut seen = HashSet::new();
    let mut named = Vec::new();
    for (name, object) in objects {
        let hash = object["hash"].as_str().filter(|h| h.len() == 40 && h.bytes().all(|b| b.is_ascii_hexdigit())).ok_or(tr("Ungültiges Asset"))?;
        let file = root.join("objects").join(&hash[..2]).join(hash);
        named.push((name, file.clone()));
        if seen.insert(hash) {
            list.push(Download { url: format!("https://resources.download.minecraft.net/{}/{hash}", &hash[..2]), path: file, sha1: Some(hash.into()), size: object["size"].as_u64() });
        }
    }
    fetch_all("Spieldateien", &list, progress)?;
    let legacy = if data["map_to_resources"] == true {
        Some(game_dir.join("resources"))
    } else if data["virtual"] == true {
        Some(root.join("virtual").join(id))
    } else {
        None
    };
    let Some(legacy) = legacy else { return Ok(root) };
    for (name, file) in named {
        let target = safe_join(&legacy, name)?;
        if !target.exists() {
            fs::create_dir_all(target.parent().ok_or(tr("Asset-Pfad"))?).ctx(tr("Asset-Ordner"))?;
            fs::copy(file, target).ctx(tr("Asset kopieren"))?;
        }
    }
    Ok(legacy)
}

fn java(component: &str, progress: &Progress) -> Result<PathBuf> {
    let dir = ROOT.join("runtime").join(check_id(component)?);
    let exe = dir.join("bin").join("java.exe");
    let marker = dir.join(".complete");
    if marker.exists() && exe.exists() {
        return Ok(exe);
    }
    progress.set(tr("Java suchen"), 0, 0);
    let all: Value = get_json(RUNTIMES)?;
    let url = all["windows-x64"][component][0]["manifest"]["url"].as_str().ok_or_else(|| tf!("Keine Java-Laufzeit {component}"; component = component))?;
    let manifest: Value = get_json(url)?;
    let mut list = Vec::new();
    for (name, file) in manifest["files"].as_object().ok_or(tr("Java-Manifest leer"))? {
        if file["type"] == "file" {
            let raw = &file["downloads"]["raw"];
            list.push(Download { url: raw["url"].as_str().unwrap_or_default().into(), path: safe_join(&dir, name)?, sha1: raw["sha1"].as_str().map(String::from), size: raw["size"].as_u64() });
        }
    }
    fetch_all("Java", &list, progress)?;
    fs::write(marker, b"").ctx(tr("Java"))?;
    Ok(exe)
}

fn extract_natives(jars: &[PathBuf], dir: &Path) -> Result<()> {
    fs::create_dir_all(dir).ctx(tr("Natives"))?;
    for jar in jars {
        let mut zip = zip::ZipArchive::new(fs::File::open(jar).ctx(tr("Natives"))?).ctx(tr("Natives"))?;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).ctx(tr("Natives"))?;
            let name = entry.name().ctx(tr("Natives"))?.into_owned();
            if name.ends_with(".dll") && !name.contains('/') {
                let target = safe_join(dir, &name)?;
                if !target.exists() {
                    std::io::copy(&mut entry, &mut fs::File::create(target).ctx(tr("Natives"))?).ctx(tr("Natives"))?;
                }
            }
        }
    }
    Ok(())
}

fn substitute(arg: &str, vars: &[(&str, String)]) -> String {
    vars.iter().fold(arg.to_string(), |s, (k, v)| s.replace(&format!("${{{k}}}"), v))
}

fn argument_list(profiles: &[&Value], key: &str, features: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for entry in profiles.iter().filter_map(|p| p["arguments"][key].as_array()).flatten() {
        let value = if entry.is_object() {
            if !rules_allow(&entry["rules"], features) {
                continue;
            }
            &entry["value"]
        } else {
            entry
        };
        match value {
            Value::String(s) => out.push(s.clone()),
            Value::Array(a) => out.extend(a.iter().filter_map(|v| v.as_str().map(String::from))),
            _ => {}
        }
    }
    out
}

pub fn prepare(instance: &mut Instance, settings: &Settings, player: &Player, server: Option<&str>, progress: &Progress) -> Result<Launch> {
    progress.set(tr("Version laden"), 0, 0);
    let vanilla = vanilla_json(&instance.version)?;
    let extra = loader_json(instance)?;
    let dir = instance.dir();
    fs::create_dir_all(dir.join("mods")).ctx(tr("Instanz-Ordner"))?;

    let libs = libraries(&[&extra, &vanilla])?;
    let id = instance.version.clone();
    let client = &vanilla["downloads"]["client"];
    let jar = ROOT.join("versions").join(&id).join(format!("{id}.jar"));
    let mut downloads = libs.downloads.clone();
    downloads.push(Download { url: client["url"].as_str().ok_or(tr("Client-Download fehlt"))?.into(), path: jar.clone(), sha1: client["sha1"].as_str().map(String::from), size: client["size"].as_u64() });
    fetch_all("Bibliotheken", &downloads, progress)?;
    let asset_root = assets(&vanilla, &dir, progress)?;

    let java = if settings.java_path.trim().is_empty() {
        java(vanilla["javaVersion"]["component"].as_str().unwrap_or("jre-legacy"), progress)?
    } else {
        PathBuf::from(settings.java_path.trim())
    };

    let natives = ROOT.join("versions").join(&id).join("natives");
    extract_natives(&libs.natives, &natives)?;

    let mut classpath = libs.classpath.clone();
    classpath.push(jar);
    let classpath = std::env::join_paths(&classpath).ctx(tr("Classpath"))?.to_string_lossy().into_owned();

    let path = |p: &Path| p.to_string_lossy().into_owned();
    let vars = [
        ("auth_player_name", player.name.clone()),
        ("auth_uuid", player.uuid.clone()),
        ("auth_access_token", player.token.clone()),
        ("auth_session", player.token.clone()),
        ("auth_xuid", String::new()),
        ("clientid", String::new()),
        ("user_type", "msa".into()),
        ("user_properties", "{}".into()),
        ("version_name", id.clone()),
        ("version_type", vanilla["type"].as_str().unwrap_or("release").into()),
        ("game_directory", path(&dir)),
        ("assets_root", path(&asset_root)),
        ("game_assets", path(&asset_root)),
        ("assets_index_name", vanilla["assetIndex"]["id"].as_str().unwrap_or_default().into()),
        ("natives_directory", path(&natives)),
        ("library_directory", path(&ROOT.join("libraries"))),
        ("launcher_name", "kecks-client".into()),
        ("launcher_version", env!("CARGO_PKG_VERSION").into()),
        ("classpath", classpath),
        ("classpath_separator", ";".into()),
        ("quickPlayMultiplayer", server.unwrap_or_default().into()),
        ("resolution_width", settings.width.to_string()),
        ("resolution_height", settings.height.to_string()),
    ];
    let custom_size = settings.width > 0 && settings.height > 0;

    let ram = if instance.ram_mb > 0 { instance.ram_mb } else { settings.ram_mb };
    let mut args = vec![format!("-Xmx{ram}M")];
    args.extend(settings.jvm_args.split_whitespace().map(String::from));

    let logging = &vanilla["logging"]["client"];
    if let Some(url) = logging["file"]["url"].as_str() {
        let file = safe_join(&ROOT.join("assets").join("log_configs"), logging["file"]["id"].as_str().unwrap_or("client.xml"))?;
        Download { url: url.into(), path: file.clone(), sha1: logging["file"]["sha1"].as_str().map(String::from), size: logging["file"]["size"].as_u64() }.fetch()?;
        args.push(logging["argument"].as_str().unwrap_or_default().replace("${path}", &path(&file)));
    }

    let profiles = [&vanilla, &extra];
    let mut features = Vec::new();
    if player.demo {
        features.push("is_demo_user");
    }
    let quick_play = vanilla["arguments"]["game"].to_string().contains("quickPlayMultiplayer");
    if server.is_some() && quick_play {
        features.push("is_quick_play_multiplayer");
    }
    if custom_size {
        features.push("has_custom_resolution");
    }
    let mut jvm = argument_list(&profiles, "jvm", &features);
    if vanilla["arguments"]["jvm"].is_null() {
        jvm.extend(["-Djava.library.path=${natives_directory}", "-cp", "${classpath}"].map(String::from));
    }
    args.extend(jvm.iter().map(|a| substitute(a, &vars)));
    args.push(extra["mainClass"].as_str().or(vanilla["mainClass"].as_str()).ok_or(tr("Startklasse fehlt"))?.into());

    let mut game = match vanilla["minecraftArguments"].as_str() {
        Some(old) => {
            let mut v: Vec<String> = extra["minecraftArguments"].as_str().unwrap_or(old).split_whitespace().map(String::from).collect();
            v.extend(argument_list(&[&extra], "game", &features));
            if custom_size {
                v.extend(["--width".into(), settings.width.to_string(), "--height".into(), settings.height.to_string()]);
            }
            v
        }
        None => argument_list(&profiles, "game", &features),
    };
    if let Some(server) = server
        && !quick_play
    {
        let (host, port) = server.split_once(':').unwrap_or((server, "25565"));
        game.extend(["--server", host, "--port", port].map(String::from));
    }
    if settings.fullscreen {
        game.push("--fullscreen".into());
    }
    args.extend(game.iter().map(|a| substitute(a, &vars)));
    Ok(Launch { java, args, dir })
}

pub fn log_line(line: &str) -> Option<String> {
    let t = line.trim();
    if t.starts_with("<log4j:Event") || t.starts_with("</log4j:") || t.is_empty() {
        return None;
    }
    let cdata = |s: &str| s.replace("<![CDATA[", "").replace("]]>", "");
    if let Some(rest) = t.strip_prefix("<log4j:Message>") {
        return Some(cdata(rest.trim_end_matches("</log4j:Message>")));
    }
    if let Some(rest) = t.strip_prefix("<log4j:Throwable>") {
        return Some(cdata(rest));
    }
    Some(cdata(line.trim_end_matches("</log4j:Message>").trim_end_matches("</log4j:Throwable>")))
}

#[cfg(test)]
pub fn offline_demo_player() -> Player {
    Player { name: "Demo".into(), uuid: "0".repeat(32), token: "0".into(), demo: true }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maven() {
        assert_eq!(maven_path("net.fabricmc:fabric-loader:0.16.0").unwrap(), "net/fabricmc/fabric-loader/0.16.0/fabric-loader-0.16.0.jar");
        assert_eq!(maven_path("a.b:c:1:natives-windows@zip").unwrap(), "a/b/c/1/c-1-natives-windows.zip");
        assert_ne!(library_key("a:b:1"), library_key("a:b:1:natives-windows"));
        assert_eq!(library_key("a:b:1"), library_key("a:b:2"));
    }

    #[test]
    fn rules() {
        let mac = json!([{"action": "allow", "os": {"name": "osx"}}]);
        let not_mac = json!([{"action": "allow"}, {"action": "disallow", "os": {"name": "osx"}}]);
        let demo = json!([{"action": "allow", "features": {"is_demo_user": true}}]);
        assert!(!rules_allow(&mac, &[]));
        assert!(rules_allow(&not_mac, &[]));
        assert!(!rules_allow(&demo, &[]));
        assert!(rules_allow(&demo, &["is_demo_user"]));
    }

    #[test]
    fn log_xml() {
        assert_eq!(log_line("  <log4j:Message><![CDATA[Setting user: A]]></log4j:Message>").unwrap(), "Setting user: A");
        assert_eq!(log_line("<log4j:Event logger=\"x\">"), None);
        assert_eq!(log_line("plain text").unwrap(), "plain text");
    }

    #[test]
    #[ignore = "downloads Minecraft and opens a game window"]
    fn starts_fabric_demo() {
        use std::io::BufRead;
        let version = std::env::var("KECKS_MC").unwrap_or_else(|_| "1.21.11".into());
        let mut instance = Instance { id: "smoke".into(), name: "smoke".into(), version, loader: Loader::Fabric, ..Default::default() };
        if std::env::var_os("KECKS_VANILLA").is_some() {
            instance.loader = Loader::Vanilla;
            instance.id = "smoke-vanilla".into();
        } else {
            crate::modrinth::install("sodium", crate::modrinth::Kind::Mod, &instance, &Progress::default()).unwrap();
            crate::modrinth::install("modmenu", crate::modrinth::Kind::Mod, &instance, &Progress::default()).unwrap();
            crate::modrinth::update_mods(&instance, &Progress::default()).unwrap();
        }
        let progress = Progress::default();
        crate::client_mod::sync(&instance, true, &progress).unwrap();
        let launch = prepare(&mut instance, &Settings::default(), &offline_demo_player(), None, &progress).unwrap();
        if std::env::var_os("KECKS_PREPARE_ONLY").is_some() {
            let out = std::process::Command::new(&launch.java).arg("-version").output().unwrap();
            assert!(out.status.success());
            let dump = serde_json::json!([launch.java, launch.args, launch.dir]);
            std::fs::write(ROOT.join("launch.json"), dump.to_string()).unwrap();
            return;
        }
        let mut child = std::process::Command::new(&launch.java).args(&launch.args).current_dir(&launch.dir).stdout(std::process::Stdio::piped()).spawn().unwrap();
        let out = child.stdout.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(out).lines().map_while(std::result::Result::ok) {
                println!("{line}");
                if line.contains("Sound engine started") {
                    let _ = tx.send(());
                }
            }
        });
        let started = rx.recv_timeout(std::time::Duration::from_secs(90)).is_ok();
        let _ = child.kill();
        assert!(started, "Minecraft did not reach the menu");
    }
}
