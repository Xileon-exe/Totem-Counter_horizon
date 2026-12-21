# NOTICE

This Horizon mod is a port of **TotemCounter** by uku (uku3lig).

- Original: <https://github.com/uku3lig/totemcounter>, version `1.13.0+mc26.2` (Fabric, NeoForge).
- Licence: MIT. `LICENSE` starts with the original's MIT text, with the port's copyright line
  added.
- Port: <https://github.com/Xileon-exe/TotemCounter_horizon>, by Xileon-exe, for the Horizon
  launcher.

Reused from the original, under the MIT licence:

- `assets/totemcounter/lang/*.json` — the original's translations, with the colour codes (`§b`)
  replaced by styles applied in code (Horizon's components carry colour as a field).
- `icon.png` — the mod's icon, at the package root.
- The behaviour itself: `TotemCounter.java`, `TotemCounterConfig.java`, the mixins and
  `TotemCounterFabric.java` — constants, colour tables, thresholds, layout maths and message
  strings are ported line for line.

## ukulib — MPL-2.0

The totem count's text placement is adapted from ukulib, by uku (uku3lig):

- Project: <https://github.com/uku3lig/ukulib>.
- Version: `2.1.0+26.2`, tag `2.1.0+26.2`, commit
  `ee09832be3e666c708ba263c1e8053488e3d0f1f`.
- Licence: **Mozilla Public License 2.0** (MPL-2.0), copyright (c) 2023 uku. The licence text is
  in `LICENSE` after the MIT text, and in the package at `assets/ukulib/source/license.txt`.
- Reused: `Ukutils.getTextCoords`, from
  `common/src/main/java/net/uku3lig/ukulib/utils/Ukutils.java` at that commit.
- Rust adaptation: `text_coords` in `src/logic.rs`, marked in the file as adapted from ukulib.
  That function is under MPL-2.0; the rest of the port stays under MIT.
- Embedded source: the upstream `Ukutils.java` is copied verbatim at commit `ee09832` to
  `assets/ukulib/source/common/src/main/java/net/uku3lig/ukulib/utils/ukutils.java` (lower-case
  file name: Horizon content paths accept only `[a-z0-9_.-]`), so the package ships the source
  it was adapted from.

The two pictures the original shipped for Minecraft's totem and experience bar (`gui/totem.png`,
`gui/bar.png`) were copies of Mojang's textures. Since 1.1.3 the package carries neither: the
totem is the game's own `minecraft:totem_of_undying` item icon and the bar is the game's own
`hud/experience_bar_progress` sprite, both read from the player's copy of the game when the HUD
is drawn.

What is not reusable from the Java mod is the mechanism: there is no JVM, no Mixin and no Fabric
on Horizon, so every behaviour is re-implemented on Horizon's hooks. `PARITY.md` says which
behaviours were reproduced exactly, which were approximated and why, and which are blocked by the
platform.
