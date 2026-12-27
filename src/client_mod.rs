use crate::content;
use crate::modrinth::{self, Kind};
use crate::net::{Ctx, Progress, Result};
use crate::store::{self, Instance, Loader};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

const JAR_1_21: &[u8] = include_bytes!("../assets/kecksclient.jar");
const JAR_26_1: &[u8] = include_bytes!("../assets/kecksclient-26.1.jar");
pub const GAME: &str = "1.21.11 / 26.1";
const FILE: &str = "kecksclient.jar";

pub struct Module {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub default: bool,
}

const fn m(id: &'static str, name: &'static str, group: &'static str, default: bool) -> Module {
    Module { id, name, group, default }
}

pub const MODULES: [Module; 84] = [
    m("fps", "FPS", "HUD", true),
    m("cps", "CPS", "HUD", false),
    m("coords", "Koordinaten", "HUD", true),
    m("direction", "Richtung", "HUD", false),
    m("keystrokes", "Tasten", "HUD", true),
    m("armor", "Rüstung", "HUD", false),
    m("ping", "Ping", "HUD", false),
    m("clock", "Uhrzeit", "HUD", false),
    m("speed", "Tempo", "HUD", false),
    m("server", "Server", "HUD", false),
    m("day", "Spieltag", "HUD", false),
    m("biome", "Biom", "HUD", false),
    m("effects", "Effekte", "HUD", false),
    m("look_info", "Blick-Info", "HUD", false),
    m("totems", "Totems", "HUD", false),
    m("combo", "Combo", "HUD", false),
    m("reach", "Reichweite", "HUD", false),
    m("saturation", "Sättigung", "HUD", false),
    m("durability", "Haltbarkeit", "HUD", false),
    m("mount", "Reittier", "HUD", true),
    m("bow_charge", "Bogen-Spannung", "HUD", false),
    m("cooldowns", "Abklingzeiten", "HUD", false),
    m("supplies", "Vorräte", "HUD", false),
    m("opponent", "Nächster Gegner", "HUD", false),
    m("target_hud", "Ziel-HUD", "HUD", false),
    m("kills", "Kills", "HUD", false),
    m("sprint_status", "Sprint-Status", "HUD", false),
    m("memory", "Arbeitsspeicher", "HUD", false),
    m("session", "Sitzungszeit", "HUD", false),
    m("health", "Lebenspunkte", "HUD", false),
    m("item_count", "Item-Zähler", "HUD", false),
    m("light", "Lichtlevel", "HUD", false),
    m("inventory_hud", "Inventar", "HUD", false),
    m("crosshair", "Fadenkreuz", "PvP", false),
    m("target_outline", "Ziel-Umriss", "PvP", false),
    m("ping_numbers", "Ping als Zahl", "PvP", true),
    m("totem_pops", "Totem-Zähler", "PvP", true),
    m("no_totem_anim", "Kein Totem-Bild", "PvP", false),
    m("hit_sound", "Treffer-Sound", "PvP", false),
    m("hit_particles", "Treffer-Partikel", "PvP", false),
    m("low_health", "Leben-Warnung", "PvP", false),
    m("armor_warning", "Rüstungs-Warnung", "PvP", true),
    m("kill_effect", "Kill-Effekt", "PvP", false),
    m("crit_indicator", "Krit-Anzeige", "PvP", false),
    m("item_view", "Item-Ansicht", "PvP", false),
    m("swing_speed", "Schlag-Animation", "PvP", false),
    m("auto_gg", "Auto-GG", "PvP", false),
    m("clear_view", "Klare Sicht", "PvP", false),
    m("scoreboard", "Scoreboard", "PvP", false),
    m("hitboxes", "Hitboxen", "PvP", false),
    m("food_info", "Essens-Info", "Spiel", true),
    m("death_point", "Todespunkt", "Spiel", true),
    m("auto_sprint", "Auto-Sprint", "Spiel", false),
    m("toggle_sneak", "Schleichen umschalten", "Spiel", false),
    m("zoom", "Zoom (Taste C)", "Spiel", true),
    m("fullbright", "Fullbright", "Optik", false),
    m("no_hurt_cam", "Kein Schadenswackeln", "Optik", false),
    m("low_fire", "Kleines Feuer", "Optik", true),
    m("no_rain", "Wetter-Changer", "Optik", false),
    m("own_nametag", "Eigener Nametag", "Optik", true),
    m("day_time", "Time Changer", "Optik", false),
    m("no_vignette", "Keine Vignette", "Optik", false),
    m("no_pumpkin", "Kein Kürbisblick", "Optik", false),
    m("no_water", "Klares Unterwasser", "Optik", false),
    m("fixed_fov", "Fester Blickwinkel", "Optik", false),
    m("cosmetics", "Kosmetik", "Optik", false),
    m("chunk_borders", "Chunk-Grenzen", "Spiel", false),
    m("nick_hider", "Nick-Versteck", "Spiel", false),
    m("block_outline", "Block-Umriss", "Optik", false),
    m("item_physics", "Item-Physik", "Optik", false),
    m("damage_numbers", "Schadenszahlen", "PvP", false),
    m("discord_presence", "Discord-Status", "Spiel", false),
    m("no_toasts", "Keine Hinweisfenster", "Spiel", false),
    m("chat_time", "Chat-Uhrzeit", "Spiel", false),
    m("freelook", "Freelook", "Spiel", false),
    m("durability_tip", "Haltbarkeit im Tooltip", "Spiel", false),
    m("particles", "Weniger Partikel", "Leistung", false),
    m("background_fps", "Hintergrund-FPS", "Leistung", true),
    m("entity_distance", "Entity-Sichtweite", "Leistung", false),
    m("menu_fps", "Menü-FPS", "Leistung", false),
    m("no_clouds", "Keine Wolken", "Leistung", false),
    m("no_shadows", "Keine Schatten", "Leistung", false),
    m("no_break_particles", "Keine Abbau-Partikel", "Leistung", false),
    m("block_entity_distance", "Kisten-Sichtweite", "Leistung", false),
];

fn jar_for(version: &str) -> Option<&'static [u8]> {
    if version == "1.21.11" {
        Some(JAR_1_21)
    } else if version == "26.1" || version.starts_with("26.1.") {
        Some(JAR_26_1)
    } else {
        None
    }
}

pub fn supported(instance: &Instance) -> bool {
    instance.loader != Loader::Vanilla && jar_for(&instance.version).is_some()
}

pub fn sync(instance: &Instance, enabled: bool, progress: &Progress) -> Result<()> {
    let mods = instance.dir().join("mods");
    let file = mods.join(FILE);
    let jar = jar_for(&instance.version).filter(|_| instance.loader != Loader::Vanilla);
    let Some(jar) = jar.filter(|_| enabled) else {
        if file.exists() {
            fs::remove_file(&file).ctx("Kecks-Mod entfernen")?;
        }
        return Ok(());
    };
    if fs::read(&file).ok().as_deref() != Some(jar) {
        store::write_atomic(&file, jar)?;
    }
    let (fitting, outdated): (Vec<_>, Vec<_>) = content::list(&mods, &[".jar"])
        .into_iter()
        .filter(|e| e.enabled && e.name.to_lowercase().starts_with("fabric-api"))
        .partition(|e| api_fits(&e.path, &instance.version));
    if fitting.is_empty() {
        progress.set("Fabric API laden", 0, 0);
        modrinth::install("fabric-api", Kind::Mod, instance, progress)?;
    }
    for old in outdated {
        store::recycle(&old.path)?;
    }
    Ok(())
}

fn api_fits(jar: &Path, game: &str) -> bool {
    let built_for = || -> Option<String> {
        let mut zip = zip::ZipArchive::new(fs::File::open(jar).ok()?).ok()?;
        let meta: Value = serde_json::from_reader(zip.by_name("fabric.mod.json").ok()?).ok()?;
        Some(meta["version"].as_str()?.split_once('+')?.1.to_string())
    };
    let line = |version: &str| jar_for(version).map(|jar| jar.as_ptr());
    built_for().is_none_or(|v| line(&v) == line(game))
}

fn config_path(instance: &Instance) -> PathBuf {
    instance.dir().join("config").join("kecksclient.json")
}

fn read(instance: &Instance) -> Result<Value> {
    let bytes = match fs::read(config_path(instance)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(json!({})),
        other => other.ctx("Kecks-Mod")?,
    };
    let config: Value = serde_json::from_slice(&bytes).ctx("Kecks-Mod")?;
    Ok(if config.is_object() { config } else { json!({}) })
}

pub fn load(instance: &Instance) -> Value {
    read(instance).unwrap_or_else(|_| json!({}))
}

pub fn enabled(config: &Value, module: &Module) -> bool {
    config["modules"][module.id]["enabled"].as_bool().unwrap_or(module.default)
}

pub fn set(instance: &Instance, config: &mut Value, id: &str, on: bool) -> Result<()> {
    *config = read(instance)?;
    if !config["modules"].is_object() {
        config["modules"] = json!({});
    }
    if !config["modules"][id].is_object() {
        config["modules"][id] = json!({});
    }
    config["modules"][id]["enabled"] = json!(on);
    store::write_atomic(&config_path(instance), &serde_json::to_vec_pretty(config).ctx("Kecks-Mod")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jars_are_fabric_mods_for_their_version() {
        for (jar, range) in [(JAR_1_21, "1.21.11"), (JAR_26_1, "26.1")] {
            let mut zip = zip::ZipArchive::new(std::io::Cursor::new(jar)).unwrap();
            let mut text = String::new();
            std::io::Read::read_to_string(&mut zip.by_name("fabric.mod.json").unwrap(), &mut text).unwrap();
            let meta: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(meta["id"], "kecksclient");
            assert!(meta["depends"]["minecraft"].as_str().unwrap().contains(range));
        }
        assert!(jar_for("26.1.2").is_some() && jar_for("1.21.11").is_some());
        assert!(jar_for("26.2").is_none() && jar_for("1.21.10").is_none());
    }

    #[test]
    fn toggles_keep_other_fields() {
        let instance = Instance { id: "kecks-mod-test".into(), ..Default::default() };
        let mut config = json!({"modules": {"fps": {"enabled": true, "x": 0.5}}});
        let changed_in_game = json!({"modules": {"fps": {"enabled": true, "x": 0.9}}});
        store::write_atomic(&config_path(&instance), changed_in_game.to_string().as_bytes()).unwrap();
        set(&instance, &mut config, "fps", false).unwrap();
        let back = load(&instance);
        assert_eq!(back, config);
        assert_eq!(back["modules"]["fps"]["x"], 0.9);
        assert!(!enabled(&back, &MODULES[0]));
        assert!(enabled(&back, &MODULES[2]));
        fs::write(config_path(&instance), b"{").unwrap();
        assert!(set(&instance, &mut config, "fps", true).is_err());
        assert_eq!(fs::read(config_path(&instance)).unwrap(), b"{");
        let _ = fs::remove_dir_all(instance.dir());
    }

    #[test]
    fn fabric_api_must_match_the_game() {
        use std::io::Write;
        let jar = std::env::temp_dir().join(format!("kecks-api-{}.jar", std::process::id()));
        let mut zip = zip::ZipWriter::new(fs::File::create(&jar).unwrap());
        zip.start_file("fabric.mod.json", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(br#"{"id": "fabric-api", "version": "0.155.5+26.1.2"}"#).unwrap();
        zip.finish().unwrap();
        assert!(api_fits(&jar, "26.1.2") && api_fits(&jar, "26.1"));
        assert!(!api_fits(&jar, "1.21.11"));
        assert!(api_fits(Path::new("fehlt.jar"), "1.21.11"));
        fs::remove_file(jar).unwrap();
    }
}
