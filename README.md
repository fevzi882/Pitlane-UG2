![Pitlane UG2 — Android save editor](docs/Pitlane-UG2.png)

# Pitlane UG2

**An offline Android save editor for [OpenUG2-PSP](https://github.com/jussimir-labs/OpenUG2-PSP).** Edit a career, recover selected race results or try the built-in sample before opening your own files.

[Download v1.0](https://github.com/fevzi882/Pitlane-UG2/releases/download/v1.0/Pitlane-UG2-1.0.apk) · [Türkçe](README.tr.md) · [Build](BUILD.md) · [Release notes](CHANGELOG.md)

<p align="center">
<img src="docs/home.png" width="31%" alt="Home with folder and file shortcuts">
<img src="docs/races.png" width="31%" alt="Race selection in the sample career">
<img src="docs/theme.png" width="31%" alt="Appearance settings">
</p>

## First run

1. Install the signed APK on Android 6.0 or later. Try **Sample career** to explore without writing to disk.
2. Close PPSSPP completely and make a separate copy of your save folder.
3. Open the matching folder under `PSP/SAVEDATA`. For encrypted saves, keep `DATA.BIN` and `PARAM.SFO` together.
4. Change a value, check the changes under **File**, then save. Load the career normally in the game. Loading an old emulator state can overwrite your changes.

## What you can edit

| Area | Controls |
| --- | --- |
| Career | Money, reputation, race count and results. Additional fields depend on the save layout. |
| World Map | Select one or more stages or hidden races. Load a matching OpenUG2 PSP ISO or `career.n2cr` to identify events. The ISO is read-only. |
| Recovery | Undo and redo in the current session. Restore selected results from the last matching backup or clear wins when no backup exists. |
| Garage and profile | Supported My Cars records, compatible garage slots and the driver name. |
| PPSSPP | Optional game-specific graphics profile for NFSU20001, CPU clock set to Auto, and compatible video options. |
| Appearance | Six palettes, independent background and accent colors, and 249 language entries. Some controls fall back to English. |

## Compatibility and privacy

The editor supports plain saves and compatible PPSSPP Mode 1 pairs. It checks the save structure and checksum before writing. Version 17 and later use a limited compatibility mode. Changing results there leaves the active stage, DVD and hidden discovery flags untouched. Unknown layouts may open read-only or fail validation.

Each save replaces the previous local backup. Uninstalling the app clears app-private backups. Keep an independent copy. Diagnostics are exported manually as TXT, JSON or CSV. Review files before sharing them. The app requests no internet permission.

The optional 120 Hz source patch needs a matching source revision and a rebuild. Applying a graphics profile does not unlock 120 FPS. No game files, emulator or ISO are included.

## Project

[Source and tests](BUILD.md) · [Third-party notices](NOTICE.md)

Independent community utility. No affiliation with EA, the OpenUG2 team or the PPSSPP project.
