<p align="center">
  <img src="docs/launcher.png" alt="Kecks Client" width="820">
</p>

<h1 align="center">Kecks Client</h1>

<p align="center">
  Minecraft-Launcher für Windows mit eigenem Mod. Geschrieben in Rust, startet sofort und bleibt klein.<br>
  <a href="../../releases/latest"><b>Download</b></a> | <a href="README.en.md">English</a>
</p>

---

## Was er kann

**Launcher**

- Instanzen mit Vanilla, Fabric oder Quilt, ab Minecraft 1.8. Die passende Java-Version lädt er selbst.
- Mods, Shader, Resourcepacks und Modpacks direkt von Modrinth, mit Kategorien, Sortierung und Abhängigkeiten. Bei Modpacks wählst du vorher aus, welche Dateien mitkommen.
- Hinweis, wenn es Updates für deine Mods gibt. Ein Klick aktualisiert alle.
- Dein Skin in 3D, auf der Startseite und auf der Skin-Seite, mit Animationen zum Auswählen.
- Welten sichern und wiederherstellen, Screenshots ansehen, Serverstatus mit direktem Beitreten.
- Konsole mit Fehlern in Farbe und eine Anzeige, wie schnell das Spiel bereit war.
- Anmeldung mit Microsoft per Code. Das Token liegt verschlüsselt (Windows DPAPI) auf deinem PC.
- Sechs Farbschemata, eigene Akzentfarbe, Größe von 90 bis 125 %.
- Keine Telemetrie, kein Konto bei uns.

<p align="center">
  <img src="docs/farbschemata.png" alt="Farbschemata" width="820">
</p>

**Kecks-Mod im Spiel** (Fabric 1.21.11, wird automatisch mitgeladen)

63 eigene Module, alle selbst geschrieben und einzeln einstellbar. Keine fremden Mods nötig.

- Menü mit **Rechts-Shift**: alles an- und abschalten, Einstellungen direkt daneben.
- **PvP:** eigenes Fadenkreuz, Ziel-Umriss, Ziel-HUD mit Leben und Rüstung, Kills und Serie, Kill-Effekte (Blitz, Totem, Feuerwerk), Krit-Anzeige, Treffer-Sound und Partikel, Combo und Reichweite, Totem-Zähler, Ping als Zahl in der Tabliste, Item-Ansicht, Schlag-Animation, Leben- und Rüstungs-Warnung, Auto-GG, klare Sicht in Lava und Wasser, Scoreboard ohne rote Zahlen.
- **HUD:** FPS, CPS, Koordinaten, Richtung, Tasten, Rüstung, Ping, Uhrzeit, Tempo, Effekte, Abklingzeiten, Vorräte, Bogen-Spannung, nächster Gegner und mehr. Frei verschiebbar im HUD-Editor, Boxen in Form, Farbe, Rand und Abstand einstellbar.
- **Optik:** Time Changer mit Zeitraffer, Wetter-Changer, Fullbright, Zoom (Taste C), kein Schadenswackeln, kleines Feuer, keine Vignette, eigener Nametag in F5.
- **Leistung:** weniger Partikel, Entity- und Kisten-Sichtweite, keine Wolken, keine Schatten, weniger FPS im Hintergrund und in Menüs.
- Texturen direkt im Spiel suchen und installieren, ohne das Spiel zu verlassen.

<p align="center">
  <img src="docs/ingame-pvp.jpg" alt="PvP im Spiel" width="410">
  <img src="docs/ingame-kill.jpg" alt="Kill-Effekt" width="410">
</p>
<p align="center">
  <img src="docs/ingame-pvp-menue.jpg" alt="PvP-Menü" width="410">
  <img src="docs/ingame-texturen.jpg" alt="Texturen im Spiel" width="410">
</p>
<p align="center">
  <img src="docs/ingame-hud.jpg" alt="HUD" width="410">
  <img src="docs/ingame-nametag.jpg" alt="Eigener Nametag" width="410">
</p>

## Installieren

1. [`KecksClient-Setup.exe`](../../releases/latest) herunterladen und starten.
2. Installieren klicken. Adminrechte braucht es nicht.
3. Mit Microsoft anmelden, Instanz wählen, Spielen.

Deine Instanzen und Welten liegen in `%APPDATA%\KecksClient` und bleiben bei Updates erhalten. Entfernen geht über die Windows-Einstellungen unter Apps.

<p align="center">
  <img src="docs/setup.png" alt="Setup" width="360">
</p>

## Mehr Bilder

<p align="center">
  <img src="docs/discover.png" alt="Entdecken" width="410">
  <img src="docs/skin.png" alt="Skin in 3D" width="410">
</p>
<p align="center">
  <img src="docs/aussehen.png" alt="Aussehen" width="410">
  <img src="docs/ingame-menue.jpg" alt="Menü im Spiel" width="410">
</p>
<p align="center">
  <img src="docs/instances.png" alt="Instanzen" width="410">
  <img src="docs/mod-einstellungen.png" alt="Mod-Einstellungen" width="410">
</p>

## Selbst bauen

Rust mit der MSVC-Toolchain:

```
cargo build --release -p kecks-client
cargo build --release -p kecks-client-setup
```

Der Mod liegt in `mod/` und braucht JDK 25 für Gradle:

```
cd mod
gradlew build
copy build\libs\kecksclient-1.0.0.jar ..\assets\kecksclient.jar
```

## Lizenz

MIT. Schrift „Kecks Pixel“ unter der SIL Open Font License.
Kein offizielles Minecraft-Produkt und nicht mit Mojang oder Microsoft verbunden.

<p align="center"><sub>by Kecks_Krümmel</sub></p>
