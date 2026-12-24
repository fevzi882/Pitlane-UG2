![Pitlane UG2 1.3.4](docs/pitlane.svg)

# Pitlane UG2 1.3.4 · Garage

**[Download the latest stable APK](https://github.com/fevzi882/Pitlane-UG2/releases/download/v1.3.4/Pitlane-UG2-1.3.4.apk)** · [Live demo](https://fevzi882.github.io/Pitlane-UG2/?lang=en&v=1.3.4) · [Türkçe](README.tr.md) · [Installation](RELEASE-1.3.4.md) · [Build](BUILD.md) · [Changes](CHANGELOG.md)

Edit [OpenUG2-PSP](https://github.com/jussimir-labs/OpenUG2-PSP) saves offline on Android 6 or later. Try **Demo garage** or **Demo save** before opening a real profile. The samples never write to your game.

### Garage and car selection

In **Garage**, select a car and tap **Remove car**. Check the model and slot before confirming. The last car stays in the garage. If you remove the active career car, the dialog names its replacement.

Use **Undo** or **Redo** before saving. The game file changes only when you tap **Save**.

The live demo stores sample garages in your browser. Use the APK to edit game saves.

Close PPSSPP and copy `PSP/SAVEDATA` before editing. Open **General → Add car** or **Garage → Add car**. Pick one or more models, then tap **Add**. **Fill free slots** keeps your choices. Career holds 5 cars and MYCARS holds 20. Adding a car can unlock a career slot. Review the garage before tapping **Save**.

In **Garage → Randomizer → V4**, select the cars to change and preview the result. Undo unwanted edits before saving. After saving, reopen the same folder and check **General → Revert randomized settings**. Restoring an entire backup also rolls back any progress made since that backup.

### Stage recovery

Race selections now persist for matching saves. Checkmarks show your selection and stars show wins.

If a stage looks finished but the next one stays locked after **Finish selected**, close PPSSPP and copy `PSP/SAVEDATA`. Open the same career folder and load the matching ISO or `career.n2cr` if prompted. In **General** or **Races**, note the track number and tap **Repair and save**. Start the game normally and win that race without loading a save state.

For stages 1–5, repair requires a matching local backup that confirms the edit. It backs up the current save separately and restores one race’s previous result, adjusting the race count. **Undo repair** is available until the save changes.

## First run

In **Career → General**, set the balance to $100,000, $1,000,000 or $99,999,999. Each preset replaces the current balance. You can undo the change before saving.

1. Close PPSSPP and back up `PSP/SAVEDATA`.
2. Install the APK. If Android reports a signature conflict, copy your in-app backups to a safe location before uninstalling Pitlane. Uninstalling deletes those backups.
3. Choose **Open folder → PSP/SAVEDATA/NFSU2VIEWCAREER**. Keep DATA.BIN and PARAM.SFO together.
4. Edit one field, save, then start the game normally. Loading an old emulator state can overwrite your changes.

### Select individual races or whole stages

1. Open **Races** and load the matching PSP ISO or `career.n2cr`.
2. Expand **Stages** or **Hidden races**. Tap the arrow beside a stage to see its races, or check the stage to select them all in that section.
3. Check one or more races across stages. Collapsing a stage keeps its selections. The two sections have separate checkboxes.
4. Check the count on **Finish selected**, then tap it. This affects only the current section. Use **Undo** if needed, then tap **Save**.

A compatible ISO supplies track names. With only `career.n2cr`, use the race type and track number.

## Inside 1.3.4

| Area | What to try |
| --- | --- |
| Garage | Add missing cars in MYCARS. Edit supported career slots separately. Choose named parts offline or load a matching ISO for exact entries. Asterisks indicate estimates. |
| Career | Change cash and reputation. Load matching event data to select stages and hidden races. |
| Appearance | Choose colors, turn on Liquid Glass and drag between tabs. Android 13+ can refract the app background with GPU support. Lite mode keeps the lighter effect. |
| Language | Search 249 choices by name or code. Some screens still use English. |
| Recovery | Undo and redo during a session. Restore the last matching backup from File. |

[Download the interactive web demo](docs/preview.html?raw=true) and open it locally. It uses sample data and simulates the controls. Native refraction runs in the APK.

[Previous version](https://github.com/fevzi882/Pitlane-UG2/releases/tag/v1.3.3) · [Notices](NOTICE.md) · [Report an issue](https://github.com/fevzi882/Pitlane-UG2/issues/new)

