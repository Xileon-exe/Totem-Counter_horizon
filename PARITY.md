# Parity ledger — TotemCounter 1.13.0+mc26.2 → Horizon

One row per behaviour of the original. `ported` = same behaviour and numbers on a hook that
means the same thing; `approximated` = same intent, stated error; `blocked` = the platform
cannot give it; `out of scope` = a Java-only integration.

Source read: the original's repository at `1.13.0+mc26.2` (`common/…/TotemCounter.java`,
`config/TotemCounterConfig.java`, `mixin/*.java`, `fabric/*`), and ukulib's
`Ukutils.getTextCoords`. SDK: `f1bb66f`, the Nightly of 2026-11-22 (see *Build* below).

## Display

| # | Behaviour | Status | Notes |
|---|---|---|---|
| 1 | `renderTotemCounter`: 16x16 icon then the count, drawn after the player-health rows | ported | `register_gui_layers` → layer `totemcounter:hud` `Above("minecraft:player_health")`, drawn in `gui_layer_draw`. The original injects at the return of `Hud.extractPlayerHealth`, the same place, and that is never asked in creative or spectator: the layer is an independent one here, so `draw_totem_counter` returns early on `player_is_creative` or `player_is_spectator`. The count is drawn without a shadow (see #11). |
| 2 | Nothing drawn when the count is 0, or `displayEnabled` off, or no player | ported | Same order of checks. |
| 3 | `getCount`: totems in `getNonEquipmentItems()` + off hand | ported | `player.inventory` (main slots) + `LivingRef::hand_item(Hand::Off)`; `minecraft:totem_of_undying` counted per stack count. |
| 4 | `CUSTOM_TOTEMS`: `voidtotem:totem_of_void_undying` counts as a totem | ported | The id list is kept; with no such mod installed it never matches, as in the original. |
| 5 | `showPopCounter`: the count is the player's pop count, prefixed `-` | ported | The local player's name comes from `entity_name` on their entity, falling back to `player_name` so a missed read does not blank the HUD. |
| 6 | Auto position: `x = width/2 - 8`, `y = height - 38 - lineHeight`, `-6` more when `experienceLevel > 0` | ported | `player_experience().level`; `lineHeight` = 9. |
| 7 | `x`/`y` from the config, `-1` = auto | ported | Two range settings with default `-1`, `step 1`; `-1` means auto exactly as the original. |
| 8 | `useDefaultTotem`: `gui/totem.png` instead of the item icon | approximated | The jar's PNG was a copy of `item/totem_of_undying.png`, a Mojang texture the registry's mod policy forbids shipping. Since 1.1.3 both values draw `draw.item(minecraft:totem_of_undying)`, the game's own icon; the setting keeps its name and default. |
| 9 | `Ukutils.getTextCoords`: text centred on the icon, right/left when the icon is off-centre | ported | Ported including the integer division and the `|rx| >= 2` test. |
| 10 | `getColor`/`getPopColor`/`getTotemColor`: white when colours are off, else the two ladders | ported | Exact ARGB values, `0xFFFFFFFF` when `displayColors` is off. |
| 11 | Count drawn without a shadow, in one colour, with a black outline so it reads over the icon | approximated | The fill is flat and unshadowed — `draw.text(..., false)` — exactly as the original calls `graphics.text(font, text, x, y, colour)`, but `draw_outlined_text` first draws it in `0xFF000000` at every offset within the ring. Reason: `Ukutils.getTextCoords` centres the digits on the 16x16 icon, and that icon is the vanilla totem texture (gold wings, green gem, bright rim), so a flat digit in the ladder's own colours lands on texels of the same family — the light green `9+` on the gem, the yellow `5-6` on the gold — and the count read as part of the picture rather than as a number. The original survives this only because 1.13.0's `graphics.text` also drew a shadow, which gave the digits a dark edge; dropping it (it put a copy one pixel down and right, which read as the number being off its icon) removed that edge. The outline is the smallest change that keeps the digits flat, as the banner shows them, and still separates them from the texture; a dark plate behind the count was rejected because it would cover the icon. The counter's ring fills the diagonals as well as the four edges: an edge-only outline leaves the diagonal corners of each glyph edge open, and the icon's own texels show through there (a bright green one on the gem, a gold one on the wings), so a light green or yellow count kept a dotted halo of the colour it was meant to be separated from. Checked on the mod's own `totem.png` with the digits at `getTextCoords`' offsets: the edge-only ring left 7 digit pixels with an unoutlined diagonal, the full ring leaves 0. The ring's width is `outline_thickness`, in whole GUI pixels: 0 (none) to 3, default 1, the one-pixel ring 0.2.0 shipped. GUI text sits on a whole-pixel grid and `GuiDraw::Text` has no outline of its own, so a width in pixels is the only unit that maps to what is drawn; every offset within the width is filled, so a wider ring stays solid, at `(2n+1)²−1` extra text passes per number (8 at 1 px, 48 at 3 px). |

## Experience bar

| # | Behaviour | Status | Notes |
|---|---|---|---|
| 12 | `shouldRenderBar`: `coloredXpBar && (count <= 10 \|\| alwaysShowBar) && count != 0` | ported | Same expression and the same `getColor(count)`, and nothing in creative or spectator (no experience bar there). The layer is skipped while riding a vehicle, because the contextual bar then shows the mount's jump bar, which the original never touched (it only replaced `ExperienceBar`'s own blits). |
| 13 | The bar replaced by the white 182x5 texture tinted with the count's colour, at `[w/2-91, h-32+3, 182, 5]` | approximated | Drawn in a layer `Above("minecraft:contextual_info_bar")` at the game's own bar rectangle (`h - 32 + 3`, as `hud_layout::experience` places it; an earlier build used `h - 32` and left three rows of the vanilla bar uncovered under the tint). The tinted bar covers the vanilla bar instead of replacing its background blit, so the vanilla progress fill is not composited on top; the original forced `experienceProgress` to 1, which nothing here can write. The level number belongs to the layer below, and its lowest three rows fall on the bar, so `draw_level_number` draws it again over the tint with the game's own layout — integer `(w - width) / 2` centring and `h - 24 - 9 - 2` — its four-edge outline only (`0xFF000000`, no diagonals, so the redraw is not bolder than what the layer below drew; the same `outline_thickness` width as the counter) and fill (`0xFF80FF20`). Off by default, as in the original. |

## Pop counting

| # | Behaviour | Status | Notes |
|---|---|---|---|
| 14 | A pop increments the popping player's count, per UUID | approximated | The original hooked `ClientPacketListener.handleEntityEvent` at entity event 35 for the exact entity. Horizon exposes no client entity-event hook and `client_packet` hides decoded fields, so the port uses the sound that same event makes: `play_sound` sees `minecraft:item.totem.use` at the popping player's feet, queued, then `client_tick_post` attributes it to the nearest player entity within 3 blocks. The players are found through the client level's own entities — `LevelRef::entities_in` around the sound, `EntityRef::kind` (only `minecraft:player` counts, so a named mob is not mistaken for the popper), `EntityRef::position` and `EntityRef::name` (a player's profile name on a client) — **not** through `host.player(uuid)`: the client host's `player_lookup` has branches only for the local player, a LAN world's guests and the single-player host, so it answers `None` for every other player on a remote server (that was the bug that made the counter work for oneself and for nobody else). The count is keyed by that profile name, not by UUID: `entity_uuid` is server-only, and the tab list is no stand-in (it is the tab overlay's own list, cut at 80 entries, and empty on a server that hides it), so reading either left whole servers with no counter — the reason the suffix appeared on some servers and not on others. Exact in practice (players do not overlap); two players popping inside the same 3 blocks in one tick can swap. The 3 blocks cover the client's interpolated position lagging the server's while sprinting or flying. Still limited by the client hearing the sound at all: a pop the server does not send a sound for (beyond its volume range) is not counted. |
| 15 | Counting works on any server, mod-free server included | ported | The signal is the client's own sound, as the original's was the client's own packet handling. |
| 16 | `MixinClientPacketListener` counts every pop, not only the local player's | approximated | Same as #14: every player entity the level holds is a candidate, named by `entity_name`, so a player missing from the tab list (hidden, or past its 80 entries) still counts. |
| 17 | Round-end chat lines clear the counter (`Winners:`, `has won the round.`, `has won the game!`, `Winner: NONE!`, `Match Complete`) | ported | `client_chat_received` on the message's plain text, `contains`, same five markers in the same order. |
| 18 | Dead players' counts are dropped (`MixinPlayerTabOverlay`, `MixinTextDisplayRenderer`: `!player.isAlive()`) | approximated | Two signals, neither `living_alive` (server-side) and neither reading another player's health (a client is sent none). The local player: `reset_local_if_dead` reads their own health every tick — a client is told the hearts it draws — and clears their count once it reaches zero, so their own reset works even when the death line is lost. Every player: `reset_on_death` reads a `death.*` line's translation key (vanilla puts the victim first in every death line, whatever the language). Its first argument is matched as the client renders it and as its plain literals, accepting a counted name inside a team-decorated form (`[RED] Alice`) as a whole word; if neither names a counter, the first counted name in the rendered line is used, which is the victim in vanilla's wording, so the killer keeps their count. A server that hides death lines keeps an absent player's count until a reset. |

## Names

| # | Behaviour | Status | Notes |
|---|---|---|---|
| 19 | `showPopsInText`: append `" "`, then gray `"| "` when `separator`, then `-N` coloured when `counterColors` | ported | Built as children of a copy of the display name, so the name's style is inherited exactly as `text.copy().append(...)` does. |
| 20 | `MixinPlayer#getDisplayName`: the counter on a player's display name (name tag, chat, death message, advancement) | ported | `player_name_format`. It is asked without a host, so the port reads the plain characters of `event.username` (the profile name the game formatted) and looks that name up in its own counters: neither the tab list nor a custom or team-decorated tab display name can keep the suffix off. A server whose nametags are not vanilla name tags is #22. In the original the append is unconditional. The suffix is pushed onto the component the game hands over, as its own children, so the name itself is never rebuilt: `text.copy().append(...)` keeps everything else intact, and so does this. |
| 21 | `showInTab`: the counter in the tab list (`MixinPlayerTabOverlay#getNameForDisplay`) | not reproduced | The setting was removed in 1.1.0: no Horizon API changes the name the tab overlay draws. `client_tab_list` exposes the entries read-only, `player_tab_list_name_format` is a server hook (it never sees this client's counts and never runs on a remote server), and `gui_layer_post` on `minecraft:tab_list` exposes no row geometry, so drawing the suffix over the list would be a guess at vanilla's layout. |
| 22 | `MixinTextDisplayRenderer`: the counter appended to a text display entity riding a player | blocked | No client hook can change a text display's render state or text: every `displays` read and write is server-side, and `register_entity_renderers` says displays are not among the families drawn through registered renderers yet (the SDK's note: "Boats, displays and the other projectiles come in follow-ups of #860"). On a server whose nametags are text displays riding the players, the counter therefore shows on no player's name there. |

## Commands and keys

| # | Behaviour | Status | Notes |
|---|---|---|---|
| 23 | `/resetcounter` — clear all, feedback line | ported | `register_client_commands` + `command`; `resetcounter` usage. |
| 24 | `/resetcounter <player>` — clear one, feedback line | approximated | The original takes a player argument (selectors, tab completion). Client commands resolve no selectors here, so the port takes a `<player:word>` profile name and matches it against the tab list. |
| 25 | `/showpops` — header, then `name: -N` per player with a count | ported | Same header components, dark aqua name, gray `": "`, pop-coloured `-N`; the UUID is printed when no listed name matches, as the original falls back to `uuid.toString()`. |
| 26 | `/showpops <player>` — `%s popped %s totem(s)!`, or the "never popped" line for 0 | approximated | Same `<player:word>` limitation as #24. |
| 27 | F10 resets the counter | ported | `KeyRegistration::new("reset", "key.keyboard.f10")`, label `totemcounter.reset`, read with `consume_click`. |
| 28 | The reset toast ("Successfully reset pop counter" / "You can now start counting again!") | approximated | No host method creates a toast (`toast_add` only intercepts one), so the reset shows a chat line instead. |

## Config surface

| # | Behaviour | Status | Notes |
|---|---|---|---|
| 29 | The 12 `TotemCounterConfig` fields with their defaults in the original's order | ported, 11 of 12 | The eleven that have a meaning here are registered in `Hooks::register`, defaults identical (`display_enabled` true, `x`/`y` -1, `use_default_totem` false, `display_colors` true, `colored_xp_bar` false, `always_show_bar` false, `show_pop_counter` false, `counter_enabled` true, `separator` true, `counter_colors` true); `show_in_tab` is #21 and was removed rather than left as a setting with no effect. A port-only `outline_thickness` (whole pixels, 0–3, default 1) is the digit outline of #11. |
| 30 | The ukulib config screen (two tabs: Pop Counter, Totem Display) with a position-select screen | out of scope | Horizon draws settings on the mod's page in Options > Mods; the two tabs and the drag-a-position screen have no counterpart. `x`/`y` are ranges. |
| 31 | `MixinGameRenderer` | out of scope | Not in the 1.13.0 source tree (the jar lists it; the class is empty of behaviour carried over). |

## Assets, lang, metadata

| # | Behaviour | Status | Notes |
|---|---|---|---|
| 32 | `gui/totem.png` (16x16), `gui/bar.png` (182x5) | not shipped | Both were copies of Mojang's textures (the totem identical to `item/totem_of_undying.png`, the bar a desaturated `gui/sprites/hud/experience_bar_progress.png`). Removed in 1.1.3: the totem is `draw.item(minecraft:totem_of_undying)`, the bar `draw.sprite("gui/sprites/hud/experience_bar_progress", …, tint)`, both read from the player's copy of the game when the HUD is drawn. |
| 33 | `icon.png` | ported | Shipped at the package root. |
| 34 | `en_us`, `fr_fr`, `de_de` | ported | All original keys kept except `totemcounter.config.tab` (#21, removed with its setting); the `§b` colour codes are applied as styles instead, and the port's own setting labels (the eleven, plus `outlineThickness`) were added to the three files. Every setting also carries a tooltip key (`<label>.tooltip`, with `display.colors` and `pop.colors` for the two settings that share the `Colors` label), in all three files. `totemcounter.experimental` is now in all three rather than `de_de` alone, so the locales hold the same key set. `tools/check_locales.py` fails when a locale is missing a key, has an extra one, leaves a value empty, or when `src/lib.rs` uses a `totemcounter.*` key that `en_us.json` does not define. |
| 35 | `fabric.mod.json` entrypoints, `totemcounter*.mixins.json` | out of scope | Loader metadata; `horizon-mod.toml` is the only manifest here. |
| 36 | ukulib (`UkulibHook`), ModMenu / Cloth Config integrations | out of scope | Java-only library and screen APIs. |
| 37 | `totemcounter.experimental` (the mcpvp.club note) | ported | Kept in all three locale files; Horizon has no update/warning screen to show it on. |
| 38 | `fabric.mod.json` authors | approximated | `horizon-mod.toml` names `Xileon-exe`, as asked. The original author's credit and the MIT notice stay in `NOTICE.md`, which ships in the `.hmod`. |

| 39 | Counters belong to the world they were counted in | port-only | The original kept one `pops` map for the whole client session, so a count followed the player from a server to a single-player world. `POPS` is now one map per world, keyed by `ClientServer`: an integrated world's `save_folder` (the folder on disk, so renaming keeps its counts), a joined server's `address`, else its `name`. `sync_world` runs each tick and on each chat line and switches the map, so a world's counts are its own and are found again when the player returns to it in the same session. Not saved across a game restart, as in the original. A memory connection that names neither folder, address nor name (a splitscreen guest on a LAN world) has no identity to switch on and keeps the previous world's map. |

## Source layout

`port-work/jar/` — the unpacked original `.jar` (1.13.0), read-only reference for mixins, assets and config.
`port-work/src-repo/` — the original source repository, read-only: `common/TotemCounter.java`, `config/TotemCounterConfig.java`, the mixins, the fabric tree, and ukulib's `Ukutils.getTextCoords`.
`port-work/totemcounter/` — the Horizon port (this mod): Rust source in `src/`, manifest `horizon-mod.toml`, shipped assets in `assets/`, the locale check in `tools/`, the built `mod.wasm`, and the package `TotemCounter-1.1.2.hmod` copied to the workspace root.
`port-work/symbol-tables/*.rs` — generated SDK `host_import!` tables for the builds this package is proved against.
`port-work/*.py` — import extraction and set-vs-set comparison for the proof above.

## Build

Pinned to `f1bb66f` (Nightly 2026-11-22), the newest build with a signed mod SDK. Build
`11cd443` (2026-12-06) has no `sdk-11cd443…` release on `horizon-rust/horizon`, so
`cargo horizon-mod` answers `has no signed SDK` for it; the pin stays on `f1bb66f` until that
release exists.

Package versions: `0.1.0` was the first build; `0.2.0` added the digit outline of #11 with its
`outline_thickness` setting (whole pixels, 0–3, default 1, a stored percentage converted), the death
reset of #18, and the per-world counters of #39; `1.0.0` is the first release, adding the manifest's
`license = "MIT"`, `license_url`, `credits` (the original's author and the port), `homepage` and
`issues` links. No behaviour changed since `0.2.0`, and nothing in the host surface changed since
`0.1.0`, so the import proof below covers all three. `1.1.0` removes the dead `show_in_tab`
setting (#21): no API could implement it, so the option is gone rather than left without effect;
nothing else changed. `1.1.1` gives each of the 12 settings the tooltip key of #34 (Horizon's
`SettingSpec::tooltip`, shown on the setting's row in Options > Mods) and completes the three
locales; no behaviour changed. `1.1.2` moves the host-free decisions into `src/logic.rs` and adds
49 unit tests; no setting, text or hook signature changed. `1.1.3` rebuilds for `f1bb66f` and
removes the two pictures copied from Minecraft (#8, #32); the settings and the behaviour are
otherwise unchanged.

The port's hooks and host calls live in `src/lib.rs`; the host-free counting, display and reset
decisions live in `src/logic.rs`, with their tests in `src/logic/tests.rs`.

The wasm boundary imports a whole host area once a mod reaches it through `Host`, not only the
methods the mod calls, so one method a newer build added to an area makes the package
unloadable on an older game. Measured surface, per build, of the package built here: 1450
imported host symbols, all present in every build from 2026-11-20 on.

| build | exports | missing from package |
| --- | --- | --- |
| `0a875da` (2026-11-20, made for) | 1450 | 0 |
| `2b77287` (2026-11-22) | 1480 | 0 |
| `f1bb66f` (latest nightly) | 1490 | 0 |

The tables are strictly nested (`1450 ⊂ 1480 ⊂ 1490`) with no entry removed or re-hashed
between 2026-11-20 and the latest nightly, so the package loads on any of them.

How this is checked: `cargo horizon-mod fits` only proves the `uses.json` items (244 entries,
same hash), not the import table, so the imports are read out of the built `mod.wasm` import
section (`../wasm_imports.py` → `Owner::name#hash` strings) and diffed set against set with
the SDK's generated `host_import!` table for each build
(`.horizon/sdk/api/crates/horizon-mod-api/generated/wire_guest_generated.rs`, one row per host
call the game exposes) — `/port-work/compare_symbols.py`.

`cargo horizon-mod fits target/horizon-mod/totemcounter.hmod --build 2b77287 --build f1bb66f`
reports `fits` for both.

Earlier packages were built at `f037744` (2026-11-21) and the game refused them with `Not
loaded: calls \`Host::entity_is_valid\`, which this game no longer has`. That build's surface
carries `EntitiesHost::entity_is_valid` (added for 2026-11-22); against the 2026-11-20 game that
pin left 16 imports unsatisfied (also `ClientHost::replay_open`, `Profiles::resolve_id`,
`BackendMut::entity_visible_to`). The current pin leaves none: `grep -c entity_is_valid
mod.wasm` → 0.

Excluded: `dd67b76` (2026-11-18). It is a different ABI — 192 imports, a single generic
`host`/`host_reply` pair instead of one import per host symbol — so a package cannot cover it
and the 2026-11-20+ builds at once.

Proof range: the game builds of 2026-11-20 through the latest nightly (`f1bb66f`). Older builds
are not covered.
