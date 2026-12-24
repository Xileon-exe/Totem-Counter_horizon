<div align="center">

<img src="icon.png" width="96" alt="TotemCounter icon">

# TotemCounter

[![Horizon](https://img.shields.io/badge/Horizon-26.4.1-2cc4d6?style=flat-square)](https://github.com/horizon-rust/horizon)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.4.1-62b47a?style=flat-square)](https://www.minecraft.net)
[![Nightly](https://img.shields.io/badge/nightly-2026--12--23%204d72ee1-8957e5?style=flat-square)](#install)
[![Version](https://img.shields.io/badge/version-1.1.8-2cc4d6?style=flat-square)](https://github.com/Xileon-exe/Totem-Counter_horizon/releases)
[![Licence](https://img.shields.io/badge/licence-MIT%20AND%20MPL--2.0-blue?style=flat-square)](LICENSE)

**Counts the totems each player has popped on their name tag, and shows the totems you carry.**
[What it is](#what-it-is) | [What it does](#what-it-does) | [Why this port](#why-this-port) | [Install](#install) | [Settings](#settings) | [Development](#development) | [Contributors](#contributors) | [Credits](#credits) | [Licence](#licence)

</div>

## What it is

TotemCounter is a client mod for Horizon, the Minecraft: Java Edition 26.4.1 client written in Rust. It answers a PvP question the game does not: how many Totems of Undying has this player already used? It counts the pop of every player near you from the sound the game already plays, appends the count to their name tag, and draws the totems in your own inventory under the crosshair. Nothing is needed on the server.

## What it does

### On the name tags

Each player's name tag gains a pop count, for example `Alice | -3`. The count is kept per world, and cleared for a player when they die or when a round-end line appears in chat. A grey `|` separates the name from the count unless you turn the separator off, and the count is coloured by its size unless colours are off.

### Under the crosshair

The totems you carry are drawn above the hotbar, with the original's colour ladder: red at 1-2, then orange, yellow, green and light green from 9. The number can have a black outline so it stays readable over the totem's gold and green. An option shows your own pops as `-N` instead of the carried count.

### The coloured experience bar

The experience bar can be drawn as a flat bar tinted by your totem count, shown for 1 to 10 totems and, with `Always Show Colored Bar`, above 10. It is never drawn in creative or spectator mode.

### The commands and the reset key

`/resetcounter` clears every count, `/showpops` prints the counts and `/showpops <player>` prints one player's count. F10 resets the counter too, as a normal rebindable key in Options → Controls.

## Why this port

- **No server half.** The original counts from the totem sound a player plays on your client, and this port does the same: it reads the sound events the engine already delivers, so it works on any server without installing anything there. The game itself says the count is client-side; the mod's own chat notice repeats it.
- **Name tags are the engine's own.** The suffix is added where the engine builds the name tag, so it moves with the tag, follows your name-tag settings and disappears with the tag.
- **The original's numbers, kept.** The colour ladders, the 1-10 window of the tinted bar, the outline limit of 0-3 pixels and the default positions are the original's, not new ones.
- **One decision per frame, no reads in the drawing path.** The mod reads the effects, the inventory and the settings outside the draw calls, so a slow frame does not turn into a missing number.
- **17 language files.** Every setting label and tooltip reads in the player's language.
- **Tested.** 49 unit tests cover the colour ladders, the count maths, the suffix text and the layout; they need no game.

## Install

1. Download `totemcounter.hmod` from the [releases page](https://github.com/Xileon-exe/Totem-Counter_horizon/releases).
2. Put it in `%APPDATA%\horizon\horizon-mods\`.
3. Enable **TotemCounter** in **Options → Mods** if it is not already on.
4. Press **Play**.

The package is compiled against the pinned Nightly, Horizon build `4d72ee1` (Nightly 2026-12-23). A package built for another build is refused at load time: install the version that names the build you play.

## Settings

Open **Options → Mods → TotemCounter** in game. The settings screen is in the mod's own list, and the same values are in `config/totemcounter-client.toml`.

| Setting | Default | What it does |
| --- | --- | --- |
| Enabled (display) | On | Draws the totem icon and count above the hotbar. Off hides that icon and number; the name-tag counter and the coloured bar keep working. |
| X position | `-1` | Horizontal position in GUI pixels from the left edge. `-1` on X or Y puts the icon back in its default spot. |
| Y position | `-1` | Vertical position in GUI pixels from the top edge. `-1` on X or Y puts the icon back in its default spot. |
| Default Totem Icon | Off | Draws the mod's own totem picture instead of the real item icon, for resource packs that redraw the item. |
| Colors (display) | On | Colours the number and the tinted bar by the count. Off draws white. |
| Outline Thickness (px) | `1` | Black outline around the number, 0 to 3 pixels. `0` leaves it bare. |
| Colored XP Bar | Off | Draws the experience bar as a flat bar tinted by your totem count, for 1 to 10 totems. |
| Always Show Colored Bar | Off | Keeps the tinted bar visible above 10 totems. Does nothing while Colored XP Bar is off. |
| Show Own Pops | Off | Shows your own pops as `-N` instead of the totems you carry. |
| Enabled (pop counter) | On | Appends each player's pop count to their name tag. Off hides the suffix; pops are still recorded. |
| Separator | On | Puts a grey `|` between the name and the count. Off leaves just the number. |
| Colors (pop counter) | On | Colours the `-N` count by its size. Off leaves it white. |

The reset key is **F10** by default and can be changed in **Options → Controls** under the mod's own category.

## Development

```sh
cargo horizon-mod build --wasm
```

This writes `target/horizon-mod/totemcounter.hmod`. `cargo horizon-mod check` builds it for the host and for `wasm32` and reports what it uses of the API. `cargo test` runs the 49 unit tests; they need no game and no host.

The build is pinned to Horizon `4d72ee1`. To follow a newer Nightly, update the SDK pin in `Cargo.toml` (`[package.metadata.horizon]`) and the `sha512` in `horizon-mod.toml` after the rebuild, then run `cargo horizon-mod check` again.

### Project layout

```text
src/lib.rs    the hooks: name tags, the HUD layer, the commands and the settings
src/logic.rs  pure rules: colour ladders, count text, positions, the tinted bar
assets/totemcounter/lang/  settings translations (17 files)
assets/ukulib/source/      embedded ukulib source adapted in src/logic.rs (MPL-2.0)
horizon-mod.toml           mod manifest and the package pin
Cargo.toml                 Rust crate and pinned SDK build
```

## Contributors

- **[Xileon-exe](https://github.com/Xileon-exe)**: the Horizon port, its settings, its screen and its documentation.
- **[uku (uku3lig)](https://github.com/uku3lig)**: the original TotemCounter.

## Credits

- **Original mod:** TotemCounter by [uku (uku3lig)](https://github.com/uku3lig), [uku3lig/totemcounter](https://github.com/uku3lig/totemcounter), released under the **MIT License**. The port keeps the original's licence text and copyright notice, ships the original's language files, draws the totem icon and the coloured experience bar from the player's own copy of the game, and credits the original in `NOTICE.md`.
- **ukulib:** [uku3lig/ukulib](https://github.com/uku3lig/ukulib), version `2.1.0+26.2` (commit `ee09832`), released under the **Mozilla Public License 2.0**. The port adapts `Ukutils.getTextCoords` in `src/logic.rs` and embeds the upstream file at `assets/ukulib/source/`; see `NOTICE.md`.

See [`NOTICE.md`](NOTICE.md) and [`PARITY.md`](PARITY.md) for the full attribution and for the behaviour the platform cannot reproduce (the tab-list counters and text-display name tags).

## Licence

**MIT** for the port and TotemCounter; **MPL-2.0** for the ukulib `Ukutils.getTextCoords` adaptation in `src/logic.rs` and the embedded ukulib source under `assets/ukulib/source/`. Both licence texts are in [`LICENSE`](LICENSE); see [`NOTICE.md`](NOTICE.md) for the attribution.

Not affiliated with or endorsed by Mojang Studios, Microsoft, uku (uku3lig) or the Horizon team.
