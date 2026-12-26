<p align="center">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/brand/banner-still.webp">
  <img src="docs/brand/banner.webp" width="100%" alt="Kecks Client">
</picture>
</p>

<p align="center">
  <a href="https://github.com/KecksKruemmel/kecks-client/releases/latest"><img src="https://img.shields.io/github/v/release/KecksKruemmel/kecks-client?label=Version&style=flat-square&labelColor=0c0b10&logoColor=white&color=f59a10" alt="Version"></a>
  <a href="https://github.com/KecksKruemmel/kecks-client/releases"><img src="https://img.shields.io/github/downloads/KecksKruemmel/kecks-client/total?label=Downloads&style=flat-square&labelColor=0c0b10&logoColor=white&color=f59a10" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-f59a10?style=flat-square&labelColor=0c0b10&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Minecraft-1.21.11%20%7C%2026.1-f59a10?style=flat-square&labelColor=0c0b10&logoColor=white" alt="Minecraft 1.21.11 and 26.1">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-f59a10?style=flat-square&labelColor=0c0b10&logoColor=white" alt="MIT"></a>
</p>

<p align="center">
  <a href="https://github.com/KecksKruemmel/kecks-client/releases/latest/download/KecksClient-Setup.exe"><img src="docs/brand/dl_gold_en.webp" height="46" alt="Download Kecks Client"></a>
  <a href="https://discord.gg/bPB3p9ranD"><img src="docs/brand/discord.webp" height="46" alt="Discord"></a>
</p>

<p align="center">
  Minecraft launcher for Windows, written in Rust.<br>
  Opens instantly and comes with its own mod: 84 modules for PvP, HUD and performance.<br>
  <sub><a href="README.md">Deutsch</a> | <b>English</b></sub>
</p>

<br>

* The launcher opens in under a second. Java, Fabric and the Kecks mod set themselves up.
* For PvP there is a target HUD, kill effects, crit indicator, custom crosshair and more. It is all written from scratch.
* The source is open and no usage data is sent. Your Microsoft token stays encrypted on your PC.

The launcher, the installer and the in-game menu come in German, English, French, Spanish, Polish and Turkish.

## In game

**Right Shift** opens the menu. Every module can be toggled on its own and configured right next to it. The search box at the top finds modules across all areas, and the crosshair has a live preview.

<p align="center">
  <img src="docs/ingame-pvp.jpg" alt="PvP with target HUD" width="49%">
  <img src="docs/ingame-kill.jpg" alt="Kill effect" width="49%">
</p>

| Area | Modules |
| --- | --- |
| **PvP** | Crosshair, target outline, target HUD, kills and streak, damage numbers, kill effects, crit indicator, hit sound, hit particles, combo, reach, totem pops, ping as a number, item view, swing speed, low health warning, armor warning, auto GG, clear view, scoreboard, hitboxes |
| **HUD** | FPS, CPS, coordinates, direction, keystrokes, armor, ping, clock, speed, server, day, biome, effects, cooldowns, supplies, bow charge, nearest player, saturation, durability, mount, sprint status, memory, session time, health, item counter, light level, inventory |
| **Visuals** | Time changer, weather changer, fullbright, zoom, no hurt cam, low fire, no vignette, no pumpkin overlay, clear underwater, fixed FOV, own name tag, block outline color, item physics, cosmetics |
| **Performance** | Fewer particles, entity render distance, block entity render distance, no clouds, no shadows, no break particles, background FPS, menu FPS |
| **Game** | Auto sprint, toggle sneak, food info, death point, freelook, chat timestamps, no toasts, durability tooltip, chunk borders, nick hider, Discord presence |

Move the HUD around in the HUD editor. Box shape, color, border and padding are adjustable. Resource packs can be searched and installed without leaving the game.

Save your settings as a profile and share them as a short code a friend pastes into the menu. There are also capes, wings and emotes (wave, dance, cheer), local to you. The mod runs on Minecraft 1.21.11 and 26.1.

<p align="center">
  <img src="docs/ingame-pvp-menue.jpg" alt="PvP menu" width="49%">
  <img src="docs/ingame-texturen.jpg" alt="Resource packs in game" width="49%">
</p>

## The launcher

- Instances with Vanilla, Fabric or Quilt from Minecraft 1.8 on
- Mods, shaders, resource packs and modpacks from Modrinth and CurseForge (you bring your own API key, stored encrypted on your PC), with categories and dependencies
- For modpacks you pick which files to install
- Notice when your mods have updates, one click updates all of them
- Your skin in 3D, with animations to choose from
- World backups, screenshots, one click server join
- Console with colored errors and a timer that shows how fast the game was ready
- Six color schemes, custom accent color, UI scale from 90 to 125 %

<p align="center">
  <img src="docs/launcher.png" alt="Start page" width="49%">
  <img src="docs/skin.png" alt="3D skin" width="49%">
</p>
<p align="center">
  <img src="docs/discover.png" alt="Discover" width="49%">
  <img src="docs/mod-einstellungen.png" alt="Mod settings" width="49%">
</p>
<p align="center">
  <img src="docs/farbschemata.png" alt="Color schemes" width="98%">
</p>

## Install

1. Download and run [`KecksClient-Setup.exe`](https://github.com/KecksKruemmel/kecks-client/releases/latest/download/KecksClient-Setup.exe)
2. Click install, no admin rights needed
3. Sign in with Microsoft, pick an instance, play

Prefer no install? Take the portable `KecksClient.exe` from the [release](https://github.com/KecksKruemmel/kecks-client/releases/latest). Your instances and worlds live in `%APPDATA%\KecksClient` and survive updates. Uninstall from Windows settings under Apps.

Windows SmartScreen may warn on first start because the file is not signed. Click "More info" and "Run anyway". Checksums are in `SHA256SUMS` in the release.

<details>
<summary><b>Build it yourself</b></summary>

<br>

Rust with the MSVC toolchain:

```
cargo build --release -p kecks-client
cargo build --release -p kecks-client-setup
```

The mod lives in `mod/` and needs JDK 25 for Gradle:

```
cd mod
gradlew build
copy build\libs\kecksclient-4.0.0.jar ..\assets\kecksclient.jar
gradlew -Pmc=26.1.2 clean build
copy build\libs\kecksclient-4.0.0.jar ..\assets\kecksclient-26.1.jar
```

</details>

## License

MIT. The "Kecks Pixel" font is under the SIL Open Font License.
Not an official Minecraft product and not affiliated with Mojang or Microsoft.

<p align="center"><sub>by Kecks_Krümmel</sub></p>
