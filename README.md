# SC Dock

This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space
Industries or Cloud Imperium Games.

SC Dock is a fork of Cloud Imperium Games' StarDeck v1.0.1 for the VSDinside Stream Dock N4 Pro
under VSD Craft. Its keys and touch bar show live values from Star Citizen on the same PC, and a key
press or a knob sends an action back to the game. It is free and non-commercial.

**This is a beta.** It has been tested on one N4 Pro, on one PC, with Star Citizen 5.0.0.

## Read this first

- **What it needs:** Windows 10 or later, VSD Craft 3.10 or later, a Stream Dock N4 Pro and Star
  Citizen 5.0 or later. Other Stream Dock models don't work.
- **Limits:** VSD Craft ignores a plugin's request to change scenes, so
  SC Dock changes its own pages inside one scene. The keys can't be rearranged in VSD Craft: edit
  `profiles/n4-pro.toml` and build again. A knob
  push always arrives as a short tap, so holding a knob does nothing extra. VSD Craft sends
  a tap on the touch bar as a push of the knob below it.
- **Known issues in Star Citizen 5.0.0**, seen on a Starlancer MAX. They come from the game or from
  StarDeck's own code, not from your deck:
  - The PWR light stays off even when the ship is on.
  - The weapons light stays on after you shut the ship down with the weapons on.
  - The door lock key does nothing. Use the panel on the door.
- **Data:** SC Dock connects only to the game on your PC (loopback). It sends nothing to any server.
  It sends a game action only when you press a key, or push, turn or tap a dial. Automatic page
  changes only change pictures. VSD Craft stores the settings, a typed passphrase included. The log,
  `scdock.log` in the plugin folder, never holds the passphrase and restarts with each launch.
  Uninstalling deletes the plugin folder and its log.
- **Support:** open an issue at https://github.com/teglia/sc-dock/issues. Leave out your telemetry
  passphrase and account details.
- **Privacy and security contact:** report it privately at
  https://github.com/teglia/sc-dock/security/advisories/new.
- Don't send problems with SC Dock to Cloud Imperium Games.

## Set up the game

Add these lines to `user.cfg` in the game's `LIVE` folder. Create the file if it isn't there.

```
server.game.telemetry.enabled = 1
server.game.telemetry.trigger.actions.enabled = 1
```

The second line lets key presses send actions to the game. SC Dock reads the telemetry passphrase
from your game profile by itself. Every telemetry plugin on the PC, the official StarDeck included,
uses these same settings.

## Install, update and remove

Plug in the N4 Pro and open VSD Craft once first.

1. Download the zip from https://github.com/teglia/sc-dock/releases and extract all of it.
2. Double-click `Install.cmd`. To update, do the same with the newer zip.
3. To remove SC Dock and go back to your old scene, double-click `Uninstall.cmd`.

The files are not signed, so Windows may warn you before it runs them.

From the source, build it first (see below), then in PowerShell, from this folder:

```powershell
powershell -ExecutionPolicy Bypass -File vsd\setup.ps1               # install or update
powershell -ExecutionPolicy Bypass -File vsd\setup.ps1 -ResetScene   # also put the scene back as shipped
powershell -ExecutionPolicy Bypass -File vsd\setup.ps1 -Uninstall    # remove, and go back to the old scene
```

Each way restarts VSD Craft. Your other scenes aren't changed.

## The pages

PILOT, SHIP, WEP, SELF, MINE, SALV and SCAN, with ten keys and four knobs each. The page follows what
your character is doing. The bottom right key goes to the next page. Hold it to go back to the page
for what you are doing now.

Each knob owns the touch segment above it: your ship (your pilot on SELF), navigation, mission, and
flight instruments or the game. On the ship and flight instrument knobs, a turn changes the tab and a
push changes the look. On navigation and mission, a push changes the tab, and a turn steps through
places or scrolls a long objective. Several of these change nothing you can see without the game.

| Action | What it shows or does |
|---|---|
| Trigger Action | Sends one game action, such as landing gear or lights. |
| State Toggle | Shows whether a ship system is on or off, and switches it. |
| Gauge | Shows one telemetry value as a number, bar, ring, graph or tape. |
| Annunciator | Shows one of the ship's warning lamps. |
| Boost | Shows boost output while it spools and the reserve while it runs. |
| Flight Instrument | Shows heading, speed, altitude, radar altitude, vertical speed or atmosphere. |
| Master Mode, Operator Mode, Quantum Drive | Show the ship's modes and the quantum drive, and change them. |
| Ship Status | Shows shields, hull, fuel or quantum fuel, with low and critical warnings. |
| Pilot | Shows your CrimeStat and your name. |
| Mission | Shows the tracked contract: objectives done and time left. |
| Navigation | Shows where you are, from the planet down to the place. |
| Profile Navigation | Changes pages in a SC Dock profile. |
| Game | Shows the connection and the game state, or the frame rate. |

Keys show **OFFLINE** when the game can't be reached, **STALE** when it sent nothing for 5 seconds,
and a red tint while your character is dead.

## Build and test

Needs Rust 1.95 or later, `protoc` on the `PATH`, and Visual Studio Build Tools with the "Desktop
development with C++" workload. A fresh clone has no art, so run these once:

```powershell
cargo xtask generate          # writes manifest.json, then stops on the missing art: expected
cargo xtask placeholder-art
cargo xtask brand-art
cargo xtask ann-art
cargo xtask asset-art
cargo xtask generate          # must pass now
```

```powershell
cargo xtask vsd               # the VSD Craft build, into dist\vsd
cargo xtask package           # the same code as an Elgato Stream Deck package, under this fork's name
cargo test --workspace
cargo run -p sc-streamdeck --example fake_game   # invented telemetry, to try the deck without the game
```

`fake_game` uses the game's own port, so close the game first. Any other telemetry plugin on the PC
shows its invented values too.

Two upstream tests can fail on Windows, here and in StarDeck itself:
`blood_spatter_builds_up_as_the_value_falls` (a two pixel rounding difference) and, now and then,
`a_trigger_press_before_the_game_is_up_shows_inop_and_then_its_own_face` (timing).

## What this fork changes

- **VSD Craft support:** `crates/sc-streamdeck/src/vsd.rs` translates between VSD Craft and the
  plugin and changes pages itself, `xtask/src/vsd.rs` builds the package and the scene,
  `vsd/setup.ps1` installs it, and `profiles/n4-pro.toml` holds the pages.
- **Name and ids:** SC Dock, `com.pillarpoint.scdock`.
- **Art:** every Star Citizen icon, ship maker logo, StarDeck emblem and the CIG font is gone.
  `tools/make-icons.py` draws simple icons and letter marks instead, and Orbitron stands in for the
  font. The Audimat Mono font option is gone too, because its license is not confirmed.
- **Left out:** StarDeck's own security, contributing and contributor agreement pages, which cover
  CIG's releases and not this fork.
- **Log file:** the plugin also writes `scdock.log`, because VSD Craft drops plugin log messages.
- **Tests:** snapshots and golden images updated to match, and the `fake_game` example added.

The telemetry client, the game actions and the rule that only a deliberate press sends one are
StarDeck's own, unchanged.

## License

Under the Star Citizen Developer Terms and Licence: free, non-commercial Star Citizen projects only.
Read [LICENSE](LICENSE), [NOTICE](NOTICE), [TRADEMARKS.md](TRADEMARKS.md) and
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
