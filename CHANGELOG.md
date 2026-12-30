# Changelog

## 1.2.2 — rebuilt for Horizon Nightly 2026-12-30

Rebuilt for Horizon Nightly 2026-12-30 (`66610a2`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.2.1.

## 1.2.1 — rebuilt for Horizon Nightly 2026-12-28

Rebuilt for Horizon Nightly 2026-12-28 (`0ee5716`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.2.0.

## 1.2.0 — rebuilt for Horizon Nightly 2026-12-27

Rebuilt for Horizon Nightly 2026-12-27 (`32847fd`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.1.9.

## 1.1.9

- Rebuilt for Horizon Nightly 2026-12-27 (`050b304`, Minecraft 26.4.1). No behaviour, setting or text change since 1.1.8.

## 1.1.7

- Licence compliance for the ukulib code reused from `Ukutils.getTextCoords`: the MPL-2.0 text is
  now in `LICENSE` after the MIT text, `NOTICE.md` credits ukulib `2.1.0+26.2` (commit
  `ee09832be3e666c708ba263c1e8053488e3d0f1f`) and names the embedded source, and `src/logic.rs`
  marks its Rust adaptation.
- The package embeds the upstream ukulib source at
  `assets/ukulib/source/common/src/main/java/net/uku3lig/ukulib/utils/ukutils.java` (lower-case
  file name, as Horizon content paths require) and ukulib's licence at
  `assets/ukulib/source/license.txt`. `horizon-mod.toml` lists the `ukulib` namespace and the
  licence as `MIT AND MPL-2.0`.
- Rebuilt for Horizon Nightly 2026-12-20 (`c666da0`). No behaviour, setting or text change.

## 1.1.4

- All 17 languages Horizon ships are now translated: `en_us`, `en_gb`, `en_ud`, `de_de`, `es_es`,
  `es_mx`, `es_ar`, `fr_fr`, `it_it`, `ja_jp`, `ko_kr`, `pt_br`, `ru_ru`, `tr_tr`, `uk_ua`, `zh_cn`
  and `zh_tw`. Every file carries the same 38 keys as `en_us.json`, tooltip keys included, so the
  settings and the chat lines read in the player's own language. `en_ud` is the upside-down English
  the game uses, flipped from `en_us`.
- Item names follow the vocabulary of each language's Minecraft translation (`Tótem de inmortalidad`,
  `不死のトーテム`, `不死图腾`, …), so the tooltips match what the player sees in the inventory.
- No behaviour change, no setting change, same icon.

## Older versions

The changelog of the earlier versions is in [`README.md`](README.md#changelog) and on the
[releases page](https://github.com/Xileon-exe/Totem-Counter_horizon/releases).
