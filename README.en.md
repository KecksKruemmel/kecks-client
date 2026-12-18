<p align="center">
  <img src="docs/banner.jpg" alt="Kecks Client" width="900">
</p>

<p align="center">
  <a href="https://github.com/KecksKruemmel/kecks-client/releases/latest"><img src="https://img.shields.io/github/v/release/KecksKruemmel/kecks-client?style=flat-square&color=e8a95b&labelColor=17110d&label=Version" alt="Version"></a>
  <a href="https://github.com/KecksKruemmel/kecks-client/releases"><img src="https://img.shields.io/github/downloads/KecksKruemmel/kecks-client/total?style=flat-square&color=e8a95b&labelColor=17110d&label=Downloads" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-e8a95b?style=flat-square&labelColor=17110d" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Minecraft-1.21.11-e8a95b?style=flat-square&labelColor=17110d" alt="Minecraft 1.21.11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-e8a95b?style=flat-square&labelColor=17110d" alt="MIT"></a>
  <a href="https://discord.gg/bPB3p9ranD"><img src="https://img.shields.io/badge/Discord-Support-e8a95b?style=flat-square&labelColor=17110d&logo=discord&logoColor=f5eadb" alt="Discord"></a>
</p>

<p align="center">
  <a href="https://github.com/KecksKruemmel/kecks-client/releases/latest/download/KecksClient-Setup.exe"><img src="https://img.shields.io/badge/Download-KecksClient--Setup.exe-e8a95b?style=for-the-badge&labelColor=17110d" alt="Download"></a>
</p>

<p align="center">
  Minecraft launcher for Windows, written in Rust.<br>
  Opens instantly and comes with its own mod: 76 modules for PvP, HUD and performance.<br>
  <sub><a href="README.md">Deutsch</a> | <b>English</b></sub>
</p>

<br>

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>Instant</h3>
      The launcher opens in under a second. Java, Fabric and the Kecks mod set themselves up.
    </td>
    <td width="33%" valign="top">
      <h3>Made for PvP</h3>
      Target HUD, kill effects, crit indicator, custom crosshair and more. All written from scratch, no third party mods.
    </td>
    <td width="33%" valign="top">
      <h3>Open and clean</h3>
      Open source, no telemetry, no account with us. Your Microsoft token stays encrypted on your PC.
    </td>
  </tr>
</table>

The launcher is in German for now. The in-game menu comes in German, English, French, Spanish, Polish and Turkish.

## In game

**Right Shift** opens the menu. Every module can be toggled on its own and configured right next to it. The search box at the top finds modules across all areas, and the crosshair has a live preview.

<p align="center">
  <img src="docs/ingame-pvp.jpg" alt="PvP with target HUD" width="49%">
  <img src="docs/ingame-kill.jpg" alt="Kill effect" width="49%">
</p>

| Area | Modules |
| --- | --- |
| **PvP** | Crosshair, target outline, target HUD, kills and streak, kill effects, crit indicator, hit sound, hit particles, combo, reach, totem pops, ping as a number, item view, swing speed, low health warning, armor warning, auto GG, clear view, scoreboard, hitboxes |
| **HUD** | FPS, CPS, coordinates, direction, keystrokes, armor, ping, clock, speed, server, day, biome, effects, cooldowns, supplies, bow charge, nearest player, saturation, durability, mount, sprint status, memory, session time, health, item counter, light level |
| **Visuals** | Time changer, weather changer, fullbright, zoom, no hurt cam, low fire, no vignette, no pumpkin overlay, clear underwater, fixed FOV, own name tag |
| **Performance** | Fewer particles, entity render distance, block entity render distance, no clouds, no shadows, no break particles, background FPS, menu FPS |
| **Game** | Auto sprint, toggle sneak, food info, death point, freelook, chat timestamps, no toasts, durability tooltip |

Move the HUD around in the HUD editor. Box shape, color, border and padding are adjustable. Resource packs can be searched and installed without leaving the game.

<p align="center">
  <img src="docs/ingame-pvp-menue.jpg" alt="PvP menu" width="49%">
  <img src="docs/ingame-texturen.jpg" alt="Resource packs in game" width="49%">
</p>

## The launcher

- Instances with Vanilla, Fabric or Quilt from Minecraft 1.8 on
- Mods, shaders, resource packs and modpacks from Modrinth, with categories and dependencies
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
copy build\libs\kecksclient-1.0.0.jar ..\assets\kecksclient.jar
```

</details>

## License

MIT. The "Kecks Pixel" font is under the SIL Open Font License.
Not an official Minecraft product and not affiliated with Mojang or Microsoft.

<p align="center"><sub>by Kecks_Krümmel</sub></p>
