# NOTICE

This Horizon mod is a port of **TotemCounter** by uku (uku3lig).

- Original: <https://github.com/uku3lig/totemcounter>, version `1.13.0+mc26.2` (Fabric, NeoForge).
- Licence: MIT. `LICENSE` here is the original's, with the port's copyright line added.
- Port: <https://github.com/Xileon-exe/TotemCounter_horizon>, by Xileon-exe, for the Horizon
  launcher.

Reused from the original, under the MIT licence:

- `assets/totemcounter/gui/totem.png`, `assets/totemcounter/gui/bar.png`,
  `assets/totemcounter/icon.png` — the original's textures.
- `assets/totemcounter/lang/*.json` — the original's translations, with the colour codes (`§b`)
  replaced by styles applied in code (Horizon's components carry colour as a field).
- The behaviour itself: `TotemCounter.java`, `TotemCounterConfig.java`, the mixins,
  `TotemCounterFabric.java`, and ukulib's `Ukutils.getTextCoords` — constants, colour tables,
  thresholds, layout maths and message strings are ported line for line.

What is not reusable from the Java mod is the mechanism: there is no JVM, no Mixin and no
Fabric on Horizon, so every behaviour is re-implemented on Horizon's hooks. `PARITY.md` says
which behaviours were reproduced exactly, which were approximated and why, and which are
blocked by the platform.
