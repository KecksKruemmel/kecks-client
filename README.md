<p align="center">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/brand/banner-still.webp">
  <img src="docs/brand/banner.webp" width="100%" alt="Kecks Client">
</picture>
</p>

<p align="center">
  <a href="https://github.com/KecksKruemmel/kecks-client/releases/latest"><img src="https://img.shields.io/github/v/release/KecksKruemmel/kecks-client?label=Version&style=flat-square&labelColor=0c0b10&logoColor=white&color=f59a10" alt="Version"></a>
  <a href="https://github.com/KecksKruemmel/kecks-client/releases"><img src="https://img.shields.io/github/downloads/KecksKruemmel/kecks-client/total?label=Downloads&style=flat-square&labelColor=0c0b10&logoColor=white&color=f59a10" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-f59a10?style=flat-square&labelColor=0c0b10&logoColor=white" alt="Windows 10 und 11">
  <img src="https://img.shields.io/badge/Minecraft-1.21.11%20%7C%2026.1-f59a10?style=flat-square&labelColor=0c0b10&logoColor=white" alt="Minecraft 1.21.11 und 26.1">
  <a href="LICENSE"><img src="https://img.shields.io/badge/Lizenz-MIT-f59a10?style=flat-square&labelColor=0c0b10&logoColor=white" alt="MIT"></a>
</p>

<p align="center">
  <a href="https://github.com/KecksKruemmel/kecks-client/releases/latest/download/KecksClient-Setup.exe"><img src="docs/brand/dl_gold.webp" height="46" alt="Kecks Client herunterladen"></a>
  <a href="https://discord.gg/bPB3p9ranD"><img src="docs/brand/discord.webp" height="46" alt="Discord"></a>
</p>

<p align="center">
  Minecraft-Launcher für Windows, geschrieben in Rust.<br>
  Startet sofort und bringt einen eigenen Mod mit 84 Modulen für PvP, HUD und Leistung mit.<br>
  <sub><b>Deutsch</b> | <a href="README.en.md">English</a></sub>
</p>

<br>

* Der Launcher öffnet in unter einer Sekunde. Java, Fabric und der Kecks-Mod richten sich von selbst ein.
* Für PvP gibt es Ziel-HUD, Kill-Effekte, Krit-Anzeige, eigenes Fadenkreuz und mehr. Das ist alles selbst geschrieben. Das Menü gibt es auf Deutsch, Englisch, Französisch, Spanisch, Polnisch und Türkisch.
* Der Quellcode ist offen und es werden keine Nutzungsdaten gesendet. Dein Microsoft-Token bleibt verschlüsselt auf deinem PC.

## Im Spiel

Im Spiel öffnet **Rechts-Shift** das Menü. Jedes Modul lässt sich einzeln an- und abschalten und direkt daneben einstellen. Die Suche oben im Menü findet Module in allen Bereichen, beim Fadenkreuz siehst du eine Vorschau.

<p align="center">
  <img src="docs/ingame-pvp.jpg" alt="PvP mit Ziel-HUD" width="49%">
  <img src="docs/ingame-kill.jpg" alt="Kill-Effekt" width="49%">
</p>

| Bereich | Module |
| --- | --- |
| **PvP** | Fadenkreuz, Ziel-Umriss, Ziel-HUD, Kills und Serie, Schadenszahlen, Kill-Effekte, Krit-Anzeige, Treffer-Sound, Treffer-Partikel, Combo, Reichweite, Totem-Zähler, Ping als Zahl, Item-Ansicht, Schlag-Animation, Leben-Warnung, Rüstungs-Warnung, Auto-GG, Klare Sicht, Scoreboard, Hitboxen |
| **HUD** | FPS, CPS, Koordinaten, Richtung, Tasten, Rüstung, Ping, Uhrzeit, Tempo, Server, Spieltag, Biom, Effekte, Abklingzeiten, Vorräte, Bogen-Spannung, Nächster Gegner, Sättigung, Haltbarkeit, Reittier, Sprint-Status, Arbeitsspeicher, Sitzungszeit, Lebenspunkte, Item-Zähler, Lichtlevel, Inventar |
| **Optik** | Time Changer, Wetter-Changer, Fullbright, Zoom, Kein Schadenswackeln, Kleines Feuer, Keine Vignette, Kein Kürbisblick, Klares Unterwasser, Fester Blickwinkel, Eigener Nametag, Block-Umriss, Item-Physik, Kosmetik |
| **Leistung** | Weniger Partikel, Entity-Sichtweite, Kisten-Sichtweite, Keine Wolken, Keine Schatten, Keine Abbau-Partikel, Hintergrund-FPS, Menü-FPS |
| **Spiel** | Auto-Sprint, Schleichen umschalten, Essens-Info, Todespunkt, Freelook, Chat-Uhrzeit, Keine Hinweisfenster, Haltbarkeit im Tooltip, Chunk-Grenzen, Nick-Versteck, Discord-Status |

Die HUD-Anzeigen schiebst du im HUD-Editor frei herum. Form, Farbe, Rand und Abstand der Boxen sind einstellbar. Texturen suchst und installierst du direkt im Spiel.

Deine Einstellungen speicherst du als Profil und teilst sie als kurzen Code, den ein Freund im Menü einfügt. Dazu gibt es Capes, Flügel und Emotes (Winken, Tanzen, Jubeln), nur lokal bei dir. Der Mod läuft auf Minecraft 1.21.11 und 26.1.

<p align="center">
  <img src="docs/ingame-pvp-menue.jpg" alt="PvP-Menü" width="49%">
  <img src="docs/ingame-texturen.jpg" alt="Texturen im Spiel" width="49%">
</p>

## Der Launcher

- Sechs Sprachen: Deutsch, Englisch, Französisch, Spanisch, Polnisch und Türkisch, auch im Installer
- Instanzen mit Vanilla, Fabric oder Quilt ab Minecraft 1.8
- Mods, Shader, Resourcepacks und Modpacks von Modrinth und CurseForge (eigener API-Schlüssel nötig, bleibt verschlüsselt auf deinem PC), mit Kategorien und Abhängigkeiten
- Bei Modpacks wählst du vorher aus, welche Dateien mitkommen
- Hinweis bei Mod-Updates, ein Klick aktualisiert alle
- Dein Skin in 3D, mit Animationen zum Auswählen
- Welten sichern, Screenshots ansehen, Server mit einem Klick beitreten
- Konsole mit farbigen Fehlern und Anzeige, wie schnell das Spiel bereit war
- Sechs Farbschemata, eigene Akzentfarbe, Größe von 90 bis 125 %

<p align="center">
  <img src="docs/launcher.png" alt="Startseite" width="49%">
  <img src="docs/skin.png" alt="Skin in 3D" width="49%">
</p>
<p align="center">
  <img src="docs/discover.png" alt="Entdecken" width="49%">
  <img src="docs/mod-einstellungen.png" alt="Mod-Einstellungen" width="49%">
</p>
<p align="center">
  <img src="docs/farbschemata.png" alt="Farbschemata" width="98%">
</p>

## Installieren

1. [`KecksClient-Setup.exe`](https://github.com/KecksKruemmel/kecks-client/releases/latest/download/KecksClient-Setup.exe) herunterladen und starten
2. Auf Installieren klicken, Adminrechte braucht es nicht
3. Mit Microsoft anmelden, Instanz wählen, Spielen

Wer nichts installieren will, nimmt die portable `KecksClient.exe` aus dem [Release](https://github.com/KecksKruemmel/kecks-client/releases/latest). Deine Instanzen und Welten liegen in `%APPDATA%\KecksClient` und bleiben bei Updates erhalten. Deinstallieren geht über die Windows-Einstellungen unter Apps.

Windows SmartScreen kann beim ersten Start warnen, weil die Datei nicht signiert ist. Dann auf „Weitere Informationen“ und „Trotzdem ausführen“ klicken. Die Prüfsummen stehen in `SHA256SUMS` im Release.

<details>
<summary><b>Selbst bauen</b></summary>

<br>

Rust mit der MSVC-Toolchain:

```
cargo build --release -p kecks-client
cargo build --release -p kecks-client-setup
```

Der Mod liegt in `mod/` und braucht JDK 25 für Gradle:

```
cd mod
gradlew build
copy build\libs\kecksclient-4.0.0.jar ..\assets\kecksclient.jar
gradlew -Pmc=26.1.2 clean build
copy build\libs\kecksclient-4.0.0.jar ..\assets\kecksclient-26.1.jar
```

</details>

## Lizenz

MIT. Die Schrift „Kecks Pixel“ steht unter der SIL Open Font License.
Kein offizielles Minecraft-Produkt und nicht mit Mojang oder Microsoft verbunden.

<p align="center"><sub>by Kecks_Krümmel</sub></p>
