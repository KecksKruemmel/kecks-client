<p align="center">
  <img src="docs/launcher.png" alt="Kecks Client" width="820">
</p>

<h1 align="center">Kecks Client</h1>

<p align="center">
  Minecraft launcher for Windows with its own mod. Written in Rust, opens instantly and stays small.<br>
  <a href="../../releases/latest"><b>Download</b></a> | <a href="README.md">Deutsch</a>
</p>

---

The app is in German for now.

## Launcher

- Instances with Vanilla, Fabric or Quilt from Minecraft 1.8 on. It downloads the right Java by itself.
- Mods, shaders, resource packs and modpacks straight from Modrinth, with categories, sorting and dependencies. For modpacks you pick which files to install.
- Notice when your mods have updates, one click updates all of them.
- Your skin in 3D on the start page and the skin page, with animations to choose from.
- World backups, screenshots, server status with one click join.
- Console with colored errors and a timer that shows how fast the game was ready.
- Microsoft sign in with a code. The token is stored encrypted (Windows DPAPI) on your PC.
- Six color schemes, custom accent color, UI scale from 90 to 125 %.
- No telemetry, no account with us.

<p align="center">
  <img src="docs/farbschemata.png" alt="Color schemes" width="820">
</p>

## Kecks mod in game

Fabric 1.21.11, loaded automatically.

63 modules, all written from scratch and configurable one by one. No third party mods needed.

- Menu on **Right Shift**: toggle everything, settings right next to it.
- **PvP:** custom crosshair, target outline, target HUD with health and armor, kills and streak, kill effects (lightning, totem, fireworks), crit indicator, hit sound and particles, combo and reach, totem pop counter, ping as a number in the tab list, item view, swing speed, low health and armor warnings, auto GG, clear view in lava and water, scoreboard without red numbers.
- **HUD:** FPS, CPS, coordinates, direction, keystrokes, armor, ping, clock, speed, effects, cooldowns, supplies, bow charge, nearest player and more. Move them in the HUD editor, boxes with adjustable shape, color, border and padding.
- **Visuals:** time changer with time lapse, weather changer, fullbright, zoom (C), no hurt cam, low fire, no vignette, your own name tag in third person.
- **Performance:** fewer particles, entity and block entity render distance, no clouds, no shadows, lower FPS in the background and in menus.
- Search and install resource packs without leaving the game.

<p align="center">
  <img src="docs/ingame-pvp.jpg" alt="PvP" width="410">
  <img src="docs/ingame-kill.jpg" alt="Kill effect" width="410">
</p>

## Install

Download [`KecksClient-Setup.exe`](../../releases/latest), run it, click install. No admin rights needed. Your data lives in `%APPDATA%\KecksClient`.

## Build

```
cargo build --release -p kecks-client
cargo build --release -p kecks-client-setup
```

The mod lives in `mod/` and needs JDK 25 for Gradle.

## License

MIT. "Kecks Pixel" font under the SIL Open Font License.
Not an official Minecraft product. Not affiliated with Mojang or Microsoft.

<p align="center"><sub>by Kecks_Krümmel</sub></p>
