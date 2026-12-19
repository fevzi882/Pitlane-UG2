![Pitlane UG2 — Android save editor](docs/Pitlane-UG2.png)

# Pitlane UG2

[Download Android APK · v1.1](downloads/Pitlane-UG2-1.1.apk?raw=true) · [Türkçe](README.tr.md) · [Installation](RELEASE-1.1.md) · [Build](BUILD.md) · [Changelog](CHANGELOG.md)

Edit [OpenUG2-PSP](https://github.com/jussimir-labs/OpenUG2-PSP) saves offline on Android. Explore 31 cars in **Demo garage** without writing to your save.

**v1.1 installs separately.** Keep v1.0 or Developer installed to retain access to their private backups.

<p align="center">
<img src="docs/home.png" width="24%" alt="Home">
<img src="docs/garage.png" width="24%" alt="Garage">
<img src="docs/races.png" width="24%" alt="Races">
<img src="docs/theme.png" width="24%" alt="Theme">
</p>

## MYCARS and career garages

Close PPSSPP and back up your save. Choose **Find garage → PSP/SAVEDATA**, then MYCARS or CAREER. Add one car or all missing cars to MYCARS. The career garage is saved separately.

Select your car and choose **Load parts from ISO**. Your matching ISO is read-only. Open **Body** for kits, hoods and bumpers or **Wheels** for rims. You can also edit paint, vinyl, decals, carbon, audio, lighting and gauges.

## First run

1. Install the signed APK on Android 6.0 or later. Try **Sample save** to explore without writing to disk.
2. Close PPSSPP completely and make a separate copy of your save folder.
3. Open the matching folder under `PSP/SAVEDATA`. For encrypted saves, keep `DATA.BIN` and `PARAM.SFO` together.
4. Change a value, check the changes under **File**, then save. Load the career normally in the game. Loading an old emulator state can overwrite your changes.

## What you can edit

| Area | Controls |
| --- | --- |
| Career | Money, reputation, race count and results. Additional fields depend on the save layout. |
| [World Map](https://github.com/jussimir-labs/OpenUG2-PSP) | Select one or more stages or hidden races. Load a matching OpenUG2 PSP ISO or `career.n2cr` to identify events. The ISO is read-only. |
| Recovery | Undo and redo in the current session. Restore selected results from the last matching backup or clear wins when no backup exists. |
| Garage and profile | Supported My Cars records, compatible garage slots and the driver name. |
| PPSSPP | Optional game-specific graphics profile for NFSU20001, CPU clock set to Auto, and compatible video options. |
| Appearance | Six palettes, independent background and accent colors, and 249 language entries. Some controls fall back to English. |

## Backups and privacy

The editor supports plain saves and compatible PPSSPP Mode 1 pairs. It checks the save structure and checksum before writing. Unknown layouts may open read-only or fail validation.

Each save replaces the previous local backup. Uninstalling the app clears app-private backups. Keep an independent copy. Diagnostics are exported manually as TXT, JSON or CSV. Review files before sharing them. The app requests no internet permission.

The optional 120 Hz source patch needs a matching source revision and a rebuild. Applying a graphics profile does not unlock 120 FPS. No game files, emulator or ISO are included.

## Project

[Source and tests](BUILD.md) · [Third-party notices](NOTICE.md)

Independent community utility. No affiliation with EA, the OpenUG2 team or the PPSSPP project.
