**English** | [Français](README.fr.md)

# TotemCounter for Horizon

A port of [uku's TotemCounter](https://github.com/uku3lig/totemcounter) to **Horizon**, as a
client-side WebAssembly mod. It shows how many totems each player has popped, appended to their
nametag, and how many totems you are carrying under the crosshair.

Pop counting is client-side, as in the original: the mod listens for the totem sound each popping
player plays, so it works on any server, modded or not, with nothing installed server-side. The
counters are kept per world and cleared when a player dies or a round-end line appears in chat.

This is an independent port, not the original mod. The original is a Fabric mod for Minecraft Java;
this package is a `.hmod` for Horizon's mod loader.

## Credits

- Original mod: **TotemCounter** by **uku** ([uku3lig](https://github.com/uku3lig)) —
  <https://github.com/uku3lig/totemcounter>, MIT licensed.
- Horizon port: **Xileon-exe**, MIT licensed.

The original's MIT licence and notice are kept in [`LICENSE`](LICENSE) and
[`NOTICE.md`](NOTICE.md), and ship inside the `.hmod`. Thanks to uku for the mod and for the
source this port is built from.

## Installation

Published version: **1.1.3** (1.1.4 adds the languages and is not released yet). Install it from the launcher's **Mods** page, or by hand:

1. Download [`totem_counter.hmod`](https://github.com/Xileon-exe/TotemCounter_horizon/releases/download/v1.1.3/totem_counter.hmod)
   from the [v1.1.3 release](https://github.com/Xileon-exe/TotemCounter_horizon/releases/tag/v1.1.3).
2. Put it into Horizon's mods folder. On Windows that is `%APPDATA%\horizon\horizon-mods\`.
3. Start Horizon and enable **TotemCounter** in **Options → Mods**.
4. Join a world or a server. Nothing needs to be installed on the server.

The mod is client-side only (`side = "client"`). Its settings appear on its page in
**Options → Mods**.

### Test build: explained labels

`dist/TotemCounter-1.1.3-labels.hmod` is a local test package, not a release. It is the same mod
(same id, same version, same wasm) with the short explanation written into every setting's label,
for screens that draw tooltips only for sliders. The normal package is
`dist/TotemCounter-1.1.3.hmod`.

Both files share the mod id `totemcounter`, so install only one of them:

1. Quit Horizon.
2. In `%APPDATA%\horizon\horizon-mods\`, remove the TotemCounter `.hmod` that is there.
3. Put the other one in its place: `...-labels.hmod` to test the long labels,
   `...-1.1.3.hmod` to return to the normal one.
4. Start the game. The settings keep their values: same mod id and keys.

The variant is built with `python3 tools/build_labels_variant.py` (profile `labels`). The script
stages `variants/labels/lang/` and the manifest marker `label_profile = "explained"`, builds, then
restores the normal files byte for byte; the normal package is never rebuilt. The hover tooltips
stay registered in both packages.

## Settings

| Setting | Default | What it does |
| --- | --- | --- |
| `display_enabled` | on | Draw the totem icon and count under the crosshair. |
| `x`, `y` | `-1`, `-1` | Position of the counter; `-1` on either axis means automatic (centred above the hotbar). |
| `use_default_totem` | off | Kept as it was. Both values draw the game's own `minecraft:totem_of_undying` icon: the package carries no totem picture since 1.1.3. |
| `display_colors` | on | Colour the count with the totem and pop colour ladders. |
| `outline_thickness` | `1` | Width in GUI pixels of the black outline around the digits, `0`–`3`. Port-only: it replaces the shadow the original got from the game's text renderer. |
| `colored_xp_bar` | off | Draw the experience bar as a flat bar tinted with the count's colour. |
| `always_show_bar` | off | Keep the coloured bar visible above ten totems. |
| `show_pop_counter` | off | Show your own pop count under the crosshair instead of the totems you carry. |
| `counter_enabled` | on | Append the pop count to each player's nametag. |
| `separator` | on | Put a grey `\| ` between the name and the count. |
| `counter_colors` | on | Colour the appended count. |

Hover a setting in **Options → Mods** for a short explanation of what it changes and where to
see it in game.

Commands: `/resetcounter` clears every count, `/resetcounter <player>` clears one, `/showpops`
lists the counts and `/showpops <player>` shows one player's count. Player arguments are profile
names, not selectors. **F10** resets the counter, as in the original.

## What Horizon cannot do

These are the points where the port differs from the original because the platform has no
counterpart. The full behaviour-by-behaviour ledger is in [`PARITY.md`](PARITY.md).

| Original feature | Status here | Why |
| --- | --- | --- |
| Counter inside the player list (`showInTab`) | **Not available**; the setting was removed in 1.1.0 | No API changes the name the tab overlay draws: the client's tab list is read-only, the name-format hook is server-side (and would not see this client's counts), and the `tab_list` HUD layer exposes no row geometry to draw over. |
| Counter on nametags drawn as text displays | **Blocked** | The client can neither read nor change a text display's render state or text; a server that renders nametags as text displays therefore shows no counter. |
| Reset toast | **Approximated** | No API creates a toast, so the reset confirmation is a chat line. |
| `/resetcounter <player>` and `/showpops <player>` | **Approximated** | Client commands resolve no selectors, so the argument is a profile name with no tab completion. |
| Counters cleared on death | **Approximated** | A client is not sent other players' health; the port uses the local player's health and the `death.*` chat lines. |
| Pop attribution | **Approximated** | Horizon has no client entity-event hook, so a pop is attributed by the totem sound to the nearest player within three blocks. Two players popping in the same spot in one tick can swap. |
| Coloured experience bar | **Approximated** | The tint covers the vanilla bar instead of replacing its background blit, and the level number is redrawn over it. |
| ukulib's two-tab config screen and position picker | **Out of scope** | Java-only screen APIs; Horizon draws the settings on the mod's page and `x`/`y` are range settings. |

## Development

CI runs the locale parity check and `rustfmt --check` on every push and pull request. The
Horizon SDK is not installed on the runner, so `cargo horizon-mod check` and the unit tests are
not part of CI; run them locally before a release:

```sh
cargo test --lib
cargo horizon-mod check
```

The tests need the API crates the SDK installs under the gitignored `.horizon/`, which is why a
bare GitHub runner cannot run them. `cargo test --lib` covers the host-free rules in
`src/logic.rs`: counting, display and reset decisions.

## Changelog

### 1.1.4

- The mod now speaks all 17 languages Horizon ships: `en_us`, `en_gb`, `en_ud`, `de_de`, `es_es`,
  `es_mx`, `es_ar`, `fr_fr`, `it_it`, `ja_jp`, `ko_kr`, `pt_br`, `ru_ru`, `tr_tr`, `uk_ua`, `zh_cn`
  and `zh_tw`. Each file carries the same 38 keys, tooltip keys included; `en_ud` is the upside-down
  English the game uses. Nothing else changed.
- Not released yet: this build is being checked in game first.

### 1.1.3

- Rebuilt for Horizon Nightly 2026-12-06, SDK `11cd443`.
- The two pictures copied from Minecraft are out of the package. The totem is the game's own
  `minecraft:totem_of_undying` icon and the coloured bar is the game's own
  `hud/experience_bar_progress` sprite, both drawn from your copy of the game. The settings and
  the behaviour are otherwise the same.

Older versions are on the [releases page](https://github.com/Xileon-exe/TotemCounter_horizon/releases).

## Licence

MIT. See [`LICENSE`](LICENSE) for the original copyright notice and the port's, and
[`NOTICE.md`](NOTICE.md) for the attribution.
