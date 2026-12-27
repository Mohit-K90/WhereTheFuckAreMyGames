# WhereTheFuckAreMyGames

## FIND YOUR GOD DAMN PC GAMES.

**TAGS EVERYTHING:** DEFINITELY GAMES, AND THINGS THAT *MIGHT* BE GAMES.

**FINALLY CLEAN UP YOUR WHOLE PC.** Track down forgotten installs hogging your drives, then evict them and take your space back.

**YOU OWN YOUR PC. DON’T LET YOUR GAMES OWN YOUR DRIVES.**

> **LOOK BEFORE YOU NUKE.** This app finds games. It does **not** delete anything, and it doesn’t hunt for leftover config files. Uninstall through your launcher or Windows when you can, and back up your saves first.

## WHAT IT DOES

- Scan the whole PC, a single drive or one folder
- Two result lists: **Games** and **Might be games**
- Search results by name
- Open any result’s folder in one click
- Save the list as a CSV file
- Pixel font, CRT scanlines and chunky arcade buttons

## HOW TO HUNT

1. Run `WhereTheFuckAreMyGames.exe`. No installation is needed.
2. To limit the scan, click **Pick folder or drive**. Leave the box empty to scan the whole PC.
3. Click **START SCAN**.
4. Use **Open folder** to check a result, or **Save list** to export everything.

The app is unsigned, so Windows SmartScreen may warn you. Click **More info**, then **Run anyway**.

## WHAT IT SNIFFS OUT

| Source | Examples |
|---|---|
| Launchers and stores | Steam, Epic, GOG, Ubisoft |
| Known games | Minecraft (Java), Roblox |
| Windows records | Programs tagged as games, software from known game publishers |
| Folder names | `Games`, `XboxGames`, `GOG Games`, `Riot Games`, `EA Games`, Steam’s `common` |
| Game files | Unity, Unreal, Ren’Py, GameMaker, RPG Maker |
| Possible games | Emulators, ROM files, common game libraries such as SDL2, FMOD or XInput |

## THE FINE PRINT (NO BULLSHIT)

- No scanner can find every game. Unusual or portable games may be missed.
- Some non-games may appear, especially under **Might be games**.
- The scan goes at most 12 folders deep and skips system folders such as `Windows`.
- Browser and cloud games are not detected.

## SHIT’S BROKEN?

- **A game is missing:** scan its folder directly, then use **Save list** to see how many folders were scanned and which couldn’t be read.
- **The app doesn’t open:** look for `wtfamg_error.txt` in your `%TEMP%` folder.

## BUILD IT YOUR DAMN SELF

With Rust and the `x86_64-pc-windows-gnu` target (plus MinGW-w64) installed:

```sh
cargo build --release --target x86_64-pc-windows-gnu
```

The .exe is created in `target/x86_64-pc-windows-gnu/release/`.

## YOUR PC, YOUR BUSINESS

The app reads file names, game launcher records and the Windows registry. It has no network code. It writes the CSV when you save it, and an error file if it crashes.

## CREDITS

Font: VT323, under the SIL Open Font License.
