//! TotemCounter for Horizon: a port of uku3lig's TotemCounter 1.13.0 (MIT).
//!
//! What the original mod does, kept here number for number:
//!
//! - the totem count beside a totem icon under the crosshair (`display_enabled`, `x`, `y`,
//!   `use_default_totem`, `display_colors`), the count itself either the totems in the
//!   inventory (main slots and the off hand) or, with `show_pop_counter`, this client's pop
//!   count for that player;
//! - the experience bar drawn as a flat bar tinted with the same colour (`colored_xp_bar`,
//!   `always_show_bar`, only for 1..=10 totems unless `always_show_bar`);
//! - the per-player pop counter, incremented on each `minecraft:item.totem.use` the client
//!   hears and appended to the player's name as ` -N`, with the original's separator and
//!   colour options (`counter_enabled`, `separator`, `counter_colors`);
//! - the pop counter cleared when a player dies, and when a round-end line shows in chat, and
//!   kept per world: the original kept one map for the whole client session, so a count followed
//!   the player from one world or server to the next;
//! - `/resetcounter`, `/resetcounter <player>`, `/showpops`, `/showpops <player>`;
//! - the F10 reset key binding.
//!
//! Pop counting is client-side, as in the original: the original hooks the vanilla client's
//! handling of entity event 35 (the totem animation broadcast), Horizon's client plays
//! `minecraft:item.totem.use` at the popping player's feet for that same event, and this mod
//! attributes that sound to the nearest player entity the client's level holds (the local
//! player and every player the server sent, not only the one `host.player` resolves), by the
//! profile name `entity_name` reads from it.

mod logic;

use std::sync::{Mutex, MutexGuard, OnceLock};

use logic::{Config, LINE_HEIGHT, OUTLINE_PX_DEFAULT, OUTLINE_PX_MAX, count_color, pop_color};
use mod_api::text::{TextContent, TextStyle};
use mod_api::{
    ClientChatReceivedEvent, ClientHost, ClientTickPostEvent, Command, CommandEvent, DrawContext,
    Flow, GuiLayer, GuiLayerDrawEvent, GuiLayerPlacement, Hand, Hooks, Identifier, ItemKey,
    KeyRegistration, LivingRef, LoopContext, PlaySoundEvent, PlayerNameFormatEvent, PlayerRef,
    RegisterClientCommandsEvent, RegisterGuiLayersEvent, RegisterRuntimeSpritesEvent, Registrar,
    RegistrationContext, RuntimeSprite, SettingSpec, Text, TextureAtlas,
};

const MOD_ID: &str = "totemcounter";
/// The reset binding's id within this mod (`KeyRegistration::id`).
const KEY_RESET: &str = "reset";
const SPRITE_TOTEM: &str = "totemcounter:gui/totem";
const SPRITE_BAR: &str = "totemcounter:gui/bar";
/// The HUD layers this mod registers.
const LAYER_HUD: &str = "totemcounter:hud";
const LAYER_BAR: &str = "totemcounter:xp_bar";
/// The sound the client plays at the popping player's feet for entity event 35.
const TOTEM_SOUND: &str = "minecraft:item.totem.use";
/// The experience bar's vanilla rectangle: `[width / 2 - 91, height - 32 + 3, 182, 5]`.
const XP_BAR_W: f32 = 182.0;
const XP_BAR_H: f32 = 5.0;
/// `height - 32 + 3`: the bar's top, three rows above the `height - 32` an older layout used
/// (the original blits over the game's own bar, so it takes the game's position).
const XP_BAR_TOP: f32 = 29.0;
/// The black of every outline pass.
const OUTLINE_BLACK: u32 = 0xFF00_0000;
/// `ContextualBar.extractExperienceLevel`: the level number's fill.
const LEVEL_NUMBER: u32 = 0xFF80_FF20;

/// Vanilla's `gui/totem.png` replacement (16x16) and the white 182x5 bar, as in the jar.
const TOTEM_PNG: &[u8] = include_bytes!("../assets/totemcounter/gui/totem.png");
const BAR_PNG: &[u8] = include_bytes!("../assets/totemcounter/gui/bar.png");

/// The config as last read from the settings store, for the hooks that get no host.
static CONFIG: Mutex<Config> = Mutex::new(Config::DEFAULT);
/// `TotemCounter.pops`, one map per world: profile name -> pops counted there. The original kept
/// a single map for the whole client session, so a count stayed on the player's name from one
/// world or server to the next; here each world opens its own, and going back to a world in the
/// same session finds its counts again.
///
/// Keyed by the name the client reads from the level's player entities, not by UUID:
/// `entity_uuid` is server-only, and the player list an earlier port took the UUIDs from is the
/// tab overlay's, cut at 80 entries and empty on a server that hides it, which left whole
/// servers without a counter.
static POPS: Mutex<logic::WorldPops> = Mutex::new(logic::WorldPops::new());

/// Run `f` over the counters of the world now open.
fn pops_with<T>(f: impl FnOnce(&mut logic::WorldPops) -> T) -> T {
    let mut pops = lock(&POPS);
    f(&mut pops)
}

/// The world the client is in, as `ClientServer` names it: an integrated world's save folder
/// (the folder on disk, so renaming the world keeps its counts), a joined server's address, or
/// failing both whatever name the connection has. `None` before login, and for a memory
/// connection that names neither.
fn current_world(host: &dyn ClientHost) -> Option<String> {
    let server = host.client_session().client_server()?;
    if let Some(folder) = &server.save_folder {
        return Some(format!("save:{folder}"));
    }
    if let Some(address) = &server.address {
        return Some(format!("server:{address}"));
    }
    server.name.as_ref().map(|name| format!("world:{name}"))
}

/// Point the counters at the world now open, leaving every other world's where they are.
fn sync_world(host: &dyn ClientHost) {
    let Some(world) = current_world(host) else {
        return;
    };
    let mut pops = lock(&POPS);
    pops.set_world(world);
}
/// Futile pop sounds heard since the last tick, by position.
static PENDING: Mutex<Vec<[f64; 3]>> = Mutex::new(Vec::new());
/// `TotemCounter.TOTEM`: the item icon drawn when `use_default_totem` is off.
static TOTEM_ITEM: OnceLock<ItemKey> = OnceLock::new();

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn config() -> Config {
    *lock(&CONFIG)
}

fn style_of(argb: u32) -> TextStyle {
    let mut style = TextStyle::default();
    style.color = Some(format!("#{:06X}", argb & 0x00FF_FFFF));
    style
}

fn styled(text: Text, argb: u32) -> Text {
    text.with_style(style_of(argb))
}

const GRAY: u32 = 0xFFAA_AAAA;
const YELLOW: u32 = 0xFFFF_FF55;
const GREEN: u32 = 0xFF55_FF55;
const AQUA: u32 = 0xFF55_FFFF;
const DARK_AQUA: u32 = 0xFF00_AAAA;

/// `TotemCounter.PREFIX`: "Totem" yellow bold, "Counter" green bold, " » " gray bold.
fn prefix() -> Text {
    Text::literal("Totem")
        .with_style(bold_style_of(YELLOW))
        .append(Text::literal("Counter").with_style(bold_style_of(GREEN)))
        .append(Text::literal(" » ").with_style(bold_style_of(GRAY)))
}

fn bold_style_of(argb: u32) -> TextStyle {
    let mut style = style_of(argb);
    style.bold = Some(true);
    style
}

/// `TotemCounter.HEADER`: " ====== TotemCounter ====== ", gray, the words bold.
fn header() -> Text {
    Text::literal(" ====== ")
        .with_style(style_of(GRAY))
        .append(Text::literal("Totem").with_style(bold_style_of(YELLOW)))
        .append(Text::literal("Counter").with_style(bold_style_of(GREEN)))
        .append(Text::literal(" ====== ").with_style(style_of(GRAY)))
}

// ---------------------------------------------------------------------------------------------
// Pop counter state.
// ---------------------------------------------------------------------------------------------

fn pops_get(name: &str) -> i32 {
    pops_with(|pops| pops.get(name))
}

/// The count recorded for `name` in the world now open; a server that changes the case of the
/// name it sends still matches the entity's own spelling.
fn pops_has(name: &str) -> Option<i32> {
    pops_with(|pops| pops.has(name))
}

/// `pops.compute(uuid, (_, i) -> i == null ? 1 : i + 1)`.
fn pops_bump(name: &str) {
    pops_with(|pops| pops.bump(name));
}

/// `pops.remove(uuid)`: whether a count was there to remove.
fn pops_remove(name: &str) -> bool {
    pops_with(|pops| pops.remove(name))
}

/// `TotemCounter.pops.clear()` for the world now open, as a round's end does.
fn pops_clear() {
    pops_with(|pops| pops.clear());
}

fn pops_snapshot() -> Vec<(String, i32)> {
    pops_with(|pops| pops.snapshot())
}

/// The names currently counted in the open world.
fn pops_names() -> Vec<String> {
    pops_snapshot().into_iter().map(|(name, _)| name).collect()
}

/// This player's pop count, from the profile name the game formatted around: the username a
/// `player_name_format` hook is given is that name as a literal component.
fn pops_for_username(username: &Text) -> Option<i32> {
    pops_has(&plain_text(username))
}

/// The characters a component shows, its children included. A translatable component's
/// localisation needs the game's language; the hook path here always passes a player's name as
/// a literal, so only literals and their children matter.
fn plain_text(text: &Text) -> String {
    let mut out = String::new();
    append_plain(text, &mut out);
    out
}

fn append_plain(text: &Text, out: &mut String) {
    if let TextContent::Literal(words) = &text.content {
        out.push_str(words);
    }
    for child in &text.children {
        append_plain(child, out);
    }
}

// ---------------------------------------------------------------------------------------------
// Item counting, ported from `TotemCounter.isTotem` and `getCount`.
// ---------------------------------------------------------------------------------------------

/// `getCount`: the pop count when `show_pop_counter`, else every totem in the main inventory
/// plus the off hand (`Inventory.getNonEquipmentItems()` and `SLOT_OFFHAND`).
fn count_totems(host: &dyn ClientHost, player: PlayerRef, cfg: &Config) -> i32 {
    logic::count_for_display(
        cfg.show_pop_counter,
        || {
            let mut total = 0;
            if let Some(inventory) = player.inventory(host) {
                for stack in &inventory {
                    total += logic::totem_units(stack.item().id(host), stack.count() as i32);
                }
            }
            if let Some(stack) = LivingRef::new(player.entity()).hand_item(host, Hand::Off) {
                total += logic::totem_units(stack.item().id(host), stack.count() as i32);
            }
            total
        },
        || {
            // The entity's name is the profile name on a client; `player_name` is the same
            // string from the host's own player record, so the HUD keeps its count if one read
            // misses.
            let name = player.entity().name(host).or_else(|| player.name(host));
            name.map_or(0, |name| pops_get(&name))
        },
    )
}

// ---------------------------------------------------------------------------------------------
// HUD drawing.
// ---------------------------------------------------------------------------------------------

/// A line of text with a black outline, filled flat (no shadow) on top.
///
/// The counter's digits are centred on the 16x16 totem icon, as `Ukutils.getTextCoords` places
/// them, and the icon is the vanilla totem texture: gold wings, a green gem, a bright rim. A
/// flat digit in the totem ladder's own colours (red, orange, yellow, dark green, light green)
/// then lands on texels of the same family and reads as part of the picture, worst of all the
/// green `9+` on the gem and the yellow `5-6` on the gold. The original only survives this
/// because 1.13.0's `graphics.text` also drew a shadow, which outlines the digits in black-ish
/// grey; with the shadow dropped (it put a copy one pixel down and right, which made the number
/// look off its icon) the digits lost their only separation from the texture. An explicit
/// outline keeps the flat fill and gives the separation back without moving the number.
///
/// `thickness` is how many pixels wide the ring is, and every offset within that distance is
/// filled, so a wider ring stays solid instead of becoming a hollow square. GUI text has no
/// outline option of its own — `GuiDraw::Text` carries only `shadow`, and the `outline` parameter
/// of the drawing API is the world's 3D text (a sign's, a text display's) — so a ring is these
/// passes or nothing.
///
/// `corners` adds the diagonals, and only the counter's digits ask for them. Without them the
/// diagonal corners of every glyph edge stay open, and at those corners the icon shows through
/// between the digit and its outline: on the gem that is a bright green texel, on the wings a
/// gold one, so a light green or yellow count kept a dotted halo of the very colour it was meant
/// to be separated from.
///
/// The level number does not ask for them: the game itself rings it with the four edges, and
/// this mod only redraws it over its own tint, so a wider ring there would draw the number
/// bolder than the layer below drew it.
fn draw_outlined_text(
    draw: &mut dyn DrawContext,
    text: &str,
    at: [f32; 2],
    argb: u32,
    corners: bool,
    thickness: i32,
) {
    for dy in -thickness..=thickness {
        for dx in -thickness..=thickness {
            if dx == 0 && dy == 0 {
                continue;
            }
            if !corners && dx != 0 && dy != 0 {
                continue;
            }
            let offset = [at[0] + dx as f32, at[1] + dy as f32];
            draw.text(text, offset, OUTLINE_BLACK, false);
        }
    }
    draw.text(text, at, argb, false);
}

/// `TotemCounter.renderTotemCounter`.
fn draw_totem_counter(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let cfg = config();
    if !cfg.display_enabled {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    // `Hud.extractPlayerHealth`, where the original draws, is not asked in creative or
    // spectator: vanilla hides the health rows there, and the counter goes with them.
    if player.is_creative(host) == Some(true) || player.is_spectator(host) == Some(true) {
        return;
    }

    let count = count_totems(host, player, &cfg);
    if count == 0 {
        return;
    }

    let text = logic::hud_text(cfg.show_pop_counter, count);

    let [gui_w, gui_h] = draw.size();
    let (gui_w, gui_h) = (gui_w as i32, gui_h as i32);

    let (mut x, mut y) = (cfg.x, cfg.y);
    if x == -1 || y == -1 {
        x = gui_w / 2 - 8;
        y = gui_h - 38 - LINE_HEIGHT;
        let levels = player.experience(host).map_or(0, |xp| xp.level);
        if levels > 0 {
            y -= 6;
        }
    }

    if cfg.use_default_totem {
        draw.sprite(
            SPRITE_TOTEM,
            [0.0, 0.0, 16.0, 16.0],
            [x as f32, y as f32, 16.0, 16.0],
            None,
        );
    } else if let Some(item) = TOTEM_ITEM.get() {
        draw.item(*item, [x as f32, y as f32], 16.0);
    }

    let text_width = draw.text_width(&text);
    let (tx, ty) = logic::text_coords(text_width as i32, gui_w, x, y);
    // No shadow, as `renderTotemCounter` draws it, but an outline: the digits sit on the icon's
    // own gold and green, and a flat digit of the same family disappears into it (see
    // `draw_outlined_text`).
    draw_outlined_text(
        draw,
        &text,
        [tx as f32, ty as f32],
        count_color(&cfg, count),
        true,
        cfg.outline_thickness,
    );
}

/// `MixinExperienceBarRenderer.shouldRenderBar`: the white bar tinted with the totem colour
/// across the experience bar's rectangle, for `colored_xp_bar` and 1..=10 totems unless
/// `always_show_bar`.
fn draw_colored_bar(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let cfg = config();
    let Some(player) = host.local_player() else {
        return;
    };
    // No experience bar in creative or spectator, so nothing to tint there.
    if player.is_creative(host) == Some(true) || player.is_spectator(host) == Some(true) {
        return;
    }
    let count = count_totems(host, player, &cfg);
    let should_render = logic::should_render_bar(&cfg, count);
    if !should_render {
        return;
    }

    // The original replaced the experience bar's own blits, so it only ever changed the bar
    // the contextual layer was already showing. A mount's jump bar takes that place, so leave
    // the layer alone while riding instead of painting a totem bar over the jump bar. The
    // locator bar shares the layer too, but this SDK build exposes no waypoint read to tell it
    // apart; a server that tracks waypoints for this client and has `colored_xp_bar` on would
    // get the tinted bar over it.
    if player.entity().vehicle(host).is_some() {
        return;
    }

    let [gui_w, gui_h] = draw.size();
    let x = gui_w / 2.0 - XP_BAR_W / 2.0;
    let y = gui_h - XP_BAR_TOP;
    draw.sprite(
        SPRITE_BAR,
        [0.0, 0.0, XP_BAR_W, XP_BAR_H],
        [x, y, XP_BAR_W, XP_BAR_H],
        Some(count_color(&cfg, count)),
    );
    // The level number belongs to the layer below this one, and its lowest three rows land on
    // the bar: draw it again over the tint, as the game draws it over its own bar.
    let level = player.experience(host).map_or(0, |xp| xp.level);
    draw_level_number(draw, gui_w, gui_h, level, cfg.outline_thickness);
}

/// `ContextualBar.extractExperienceLevel`: the level centred over the bar, ringed in black with
/// the four edge neighbours and filled with the game's green, as `hud_layout::experience_colored`
/// draws it in the layer below — integer centring included, so the number this redraw puts over
/// the tint is in the same place, with the same ring, as the one the game drew there.
fn draw_level_number(
    draw: &mut dyn DrawContext,
    gui_w: f32,
    gui_h: f32,
    level: i32,
    thickness: i32,
) {
    if level <= 0 {
        return;
    }
    let text = level.to_string();
    let x = ((gui_w as i32 - draw.text_width(&text) as i32) / 2) as f32;
    let y = (gui_h as i32 - 24 - LINE_HEIGHT - 2) as f32;
    draw_outlined_text(draw, &text, [x, y], LEVEL_NUMBER, false, thickness);
}

// ---------------------------------------------------------------------------------------------
// Chat feedback (the original's toasts and command feedback).
// ---------------------------------------------------------------------------------------------

fn feedback(host: &mut dyn ClientHost, line: Text) {
    let _ = host.chat_line(line);
}

/// `TotemCounter.resetPopCounter`, without the toast: no toast is creatable from a mod here.
fn reset_all(host: &mut dyn ClientHost) {
    pops_clear();
    feedback(
        host,
        prefix().append(styled(
            Text::translate("totemcounter.reset.success", Vec::new()),
            AQUA,
        )),
    );
}

fn reset_player(host: &mut dyn ClientHost, name: &str) {
    if !pops_remove(name) {
        feedback(
            host,
            prefix().append(Text::translate(
                "totemcounter.show.player.noPops",
                vec![styled(Text::literal(name), DARK_AQUA)],
            )),
        );
        return;
    }
    feedback(
        host,
        prefix().append(styled(
            Text::translate(
                "totemcounter.reset.player",
                vec![styled(Text::literal(name), AQUA)],
            ),
            AQUA,
        )),
    );
}

/// `showPopsCommand`: the header, then one line per player with a pop count.
fn show_pops(host: &mut dyn ClientHost) {
    let pops = pops_snapshot();
    if pops.is_empty() {
        feedback(
            host,
            prefix().append(Text::translate("totemcounter.show.noPops", Vec::new())),
        );
        return;
    }

    feedback(host, header());
    for (name, count) in pops {
        let line = styled(Text::literal(name), DARK_AQUA)
            .append(Text::literal(": ").with_style(style_of(GRAY)))
            .append(styled(Text::literal(format!("-{count}")), pop_color(count)));
        feedback(host, line);
    }
}

/// A death line clears the dying player's count.
///
/// Vanilla builds every death line as a translatable component whose first argument is the
/// player who died (`death.attack.player`, `death.fell.accident.generic`, …), whatever the
/// language: the key is read here, never the sentence. The original instead asked the player
/// entity whether it was alive; another player's health is server-side only, so for them the
/// line the server already broadcasts is the signal, and `reset_local_if_dead` covers the local
/// player without it.
///
/// The first argument is resolved both ways before giving up: as the client renders it, and as
/// its plain literals. A team's prefix or suffix rides in that argument on some servers, so the
/// rendered characters can be `[RED] Alice` where the counters hold `Alice`; `pops_name_within`
/// accepts a counted name inside them as a whole word. If neither form names a counter, the first
/// counted name in the whole rendered line is taken instead: vanilla puts the victim before the
/// killer, so that is still the player who died, and the killer keeps their count. A server that
/// hides death lines keeps that player's count until a reset.
fn reset_on_death(host: &dyn ClientHost, message: &Text) {
    let Some(line) = death_line(message) else {
        return;
    };
    let TextContent::Translatable { arguments, .. } = &line.content else {
        return;
    };
    if let Some(victim) = arguments.first() {
        let rendered = host.text_string(victim).ok();
        let literal = plain_text(victim);
        if let Some(name) = logic::death_victim_target(rendered.as_deref(), &literal, &pops_names())
        {
            pops_remove(&name);
            return;
        }
    }
    let rendered = host.text_string(line).unwrap_or_default();
    if let Some(name) = logic::first_in(&rendered, &pops_names()) {
        pops_remove(&name);
    }
}

/// The `death.*` translatable node of a chat line, its children included: a server's decoration
/// or the chat type can wrap the line, so the death component is not always the root.
fn death_line(text: &Text) -> Option<&Text> {
    if matches!(&text.content, TextContent::Translatable { key, .. } if key.starts_with("death.")) {
        return Some(text);
    }
    text.children.iter().find_map(death_line)
}

/// Clear the local player's count while they are dead.
///
/// A client is told its own health — the hearts it draws — and nothing about the other players',
/// so the player in place is read every tick: their health reaches zero on death and comes back
/// above zero on the respawn. This is what makes the reset visible without depending on the
/// death line at all, which is also the count the HUD shows.
fn reset_local_if_dead(host: &dyn ClientHost) {
    let Some(player) = host.local_player() else {
        return;
    };
    if !logic::is_dead(LivingRef::new(player.entity()).health(host)) {
        return;
    }
    if let Some(name) = player.entity().name(host).or_else(|| player.name(host)) {
        pops_remove(&name);
    }
}

fn show_player_pops(host: &mut dyn ClientHost, name: &str) {
    let count = pops_get(name);
    let player_name = styled(Text::literal(name), DARK_AQUA);

    let body = if count == 0 {
        Text::translate("totemcounter.show.player.noPops", vec![player_name])
    } else {
        let pop_text = styled(Text::literal(count.to_string()), pop_color(count));
        Text::translate("totemcounter.show.player", vec![player_name, pop_text])
    };
    feedback(host, prefix().append(body));
}

// ---------------------------------------------------------------------------------------------
// Settings and the player list.
// ---------------------------------------------------------------------------------------------

fn read_config(host: &dyn ClientHost) -> Config {
    logic::read_config_from(|key| host.setting_bool(key), |key| host.setting_f64(key))
}

fn refresh_config(host: &dyn ClientHost) {
    let fresh = read_config(host);
    if fresh != config() {
        *lock(&CONFIG) = fresh;
    }
}

/// Attribute each heard totem pop to the player standing at its position, by name.
///
/// The popping player is found through the level's entities, not through
/// `host.player(uuid)`: on a client of a remote server that lookup has no branch for the
/// server's entity map (`player_lookup` covers the local player, a LAN world's guests and
/// the single-player host), so it answers `None` for every other player. The level's
/// `entities_in`, by contrast, is the client's own tracked entities, which includes every
/// player the server sent, and `entity_name` gives a player's profile name on a client.
///
/// The counter is keyed by that name rather than by UUID: `entity_uuid` is server-only, and
/// the tab list is no stand-in (`client_tab_list` is the overlay's list, cut at 80 entries,
/// and empty on a server that hides it), so reading either would leave those servers with no
/// counter at all.
fn resolve_pops(host: &mut dyn ClientHost) {
    let pending: Vec<[f64; 3]> = {
        let mut queue = lock(&PENDING);
        if queue.is_empty() {
            return;
        }
        std::mem::take(&mut *queue)
    };

    let Some(local) = host.local_player() else {
        return;
    };
    let Some(level) = local.entity().level(host) else {
        return;
    };

    for position in pending {
        // The sound starts at the popping player's feet, and `entity_position` is the feet
        // too; 3 blocks leave room for the client's position lagging the server's by a tick
        // or two while sprinting or flying.
        const REACH: f64 = 3.0;
        let min = [
            position[0] - REACH,
            position[1] - REACH,
            position[2] - REACH,
        ];
        let max = [
            position[0] + REACH,
            position[1] + REACH,
            position[2] + REACH,
        ];
        let Some(entities) = level.entities_in(host, min, max) else {
            continue;
        };

        let mut candidates = Vec::new();
        for entity in entities {
            let Some(feet) = entity.position(host) else {
                continue;
            };
            let distance = logic::distance_sq(feet, position);
            if distance > REACH * REACH {
                continue;
            }
            // A named mob answers `entity_name` too: only a player's pop counts.
            let player = entity
                .kind(host)
                .is_some_and(|kind| kind.id(host) == "minecraft:player");
            let name = if player { entity.name(host) } else { None };
            candidates.push((distance, player, name));
        }
        if let Some(name) = logic::closest_player(&candidates, REACH) {
            pops_bump(&name);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The mod.
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
        let _ = TOTEM_ITEM.set(registrar.item_key("minecraft:totem_of_undying"));

        let settings = [
            SettingSpec::toggle(
                "display_enabled",
                "totemcounter.config.display.enabled",
                true,
            )
            .tooltip("totemcounter.config.display.enabled.tooltip"),
            SettingSpec::range(
                "x",
                "totemcounter.config.display.x",
                -1.0,
                4096.0,
                1.0,
                -1.0,
            )
            .tooltip("totemcounter.config.display.x.tooltip"),
            SettingSpec::range(
                "y",
                "totemcounter.config.display.y",
                -1.0,
                2160.0,
                1.0,
                -1.0,
            )
            .tooltip("totemcounter.config.display.y.tooltip"),
            SettingSpec::toggle(
                "use_default_totem",
                "totemcounter.config.display.defaultTotem",
                false,
            )
            .tooltip("totemcounter.config.display.defaultTotem.tooltip"),
            SettingSpec::toggle("display_colors", "totemcounter.config.colors", true)
                .tooltip("totemcounter.config.display.colors.tooltip"),
            SettingSpec::range(
                "outline_thickness",
                "totemcounter.config.display.outlineThickness",
                0.0,
                OUTLINE_PX_MAX as f64,
                1.0,
                OUTLINE_PX_DEFAULT as f64,
            )
            .tooltip("totemcounter.config.display.outlineThickness.tooltip"),
            SettingSpec::toggle(
                "colored_xp_bar",
                "totemcounter.config.display.coloredXpBar",
                false,
            )
            .tooltip("totemcounter.config.display.coloredXpBar.tooltip"),
            SettingSpec::toggle(
                "always_show_bar",
                "totemcounter.config.display.alwaysShowBar",
                false,
            )
            .tooltip("totemcounter.config.display.alwaysShowBar.tooltip"),
            SettingSpec::toggle(
                "show_pop_counter",
                "totemcounter.config.display.showPopCounter",
                false,
            )
            .tooltip("totemcounter.config.display.showPopCounter.tooltip"),
            SettingSpec::toggle("counter_enabled", "totemcounter.config.pop.enabled", true)
                .tooltip("totemcounter.config.pop.enabled.tooltip"),
            SettingSpec::toggle("separator", "totemcounter.config.pop.separator", true)
                .tooltip("totemcounter.config.pop.separator.tooltip"),
            SettingSpec::toggle("counter_colors", "totemcounter.config.pop.colors", true)
                .tooltip("totemcounter.config.pop.colors.tooltip"),
        ];
        for setting in settings {
            let _ = registrar.register_setting(setting);
        }

        registrar.register_key_mapping(
            KeyRegistration::new(KEY_RESET, "key.keyboard.f10").label("totemcounter.reset"),
        );
    }

    fn register_gui_layers(
        &self,
        _cx: &RegistrationContext,
        event: &mut RegisterGuiLayersEvent<'_>,
    ) {
        // The original draws after `Hud.extractPlayerHealth` and replaces the experience bar's
        // blit inside `ExperienceBar.extractBackground`.
        event.layers.push(GuiLayer {
            id: LAYER_HUD.to_owned(),
            placement: GuiLayerPlacement::Above("minecraft:player_health".to_owned()),
        });
        event.layers.push(GuiLayer {
            id: LAYER_BAR.to_owned(),
            placement: GuiLayerPlacement::Above("minecraft:contextual_info_bar".to_owned()),
        });
    }

    fn register_runtime_sprites(
        &self,
        _cx: &RegistrationContext,
        event: &mut RegisterRuntimeSpritesEvent<'_>,
    ) {
        for (id, png) in [(SPRITE_TOTEM, TOTEM_PNG), (SPRITE_BAR, BAR_PNG)] {
            if let Some(id) = Identifier::parse_namespaced(id) {
                event.sprites.push(RuntimeSprite {
                    atlas: TextureAtlas::Gui,
                    id,
                    png: png.to_vec(),
                });
            }
        }
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer == LAYER_HUD {
            refresh_config(host);
            draw_totem_counter(host, event.draw);
        } else if event.layer == LAYER_BAR {
            refresh_config(host);
            draw_colored_bar(host, event.draw);
        }
    }

    fn play_sound(&self, _cx: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        if !event.starting || event.original.identifier != TOTEM_SOUND {
            return;
        }
        lock(&PENDING).push(event.original.position);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        refresh_config(host);
        sync_world(host);
        resolve_pops(host);
        reset_local_if_dead(host);

        // `Ukutils.registerKeybinding(resetCounter, _ -> resetPopCounter())`.
        let mut presses = 0;
        while host.consume_click(MOD_ID, KEY_RESET) {
            presses += 1;
            if presses > 8 {
                break;
            }
        }
        for _ in 0..presses {
            reset_all(host);
        }
    }

    fn player_name_format(&self, _cx: &dyn LoopContext, event: &mut PlayerNameFormatEvent<'_>) {
        let cfg = config();
        if !cfg.counter_enabled {
            return;
        }
        let Some(count) = pops_for_username(event.username) else {
            return;
        };

        let Some(suffix) = logic::name_suffix(&cfg, count) else {
            return;
        };

        // `text.copy().append(" ")`, the gray "| " when `separator`, then the coloured "-N",
        // pushed as the display name's children: the game's component stays as it built it.
        event.displayname.children.push(Text::literal(suffix.space));
        if let Some(separator) = suffix.separator {
            event
                .displayname
                .children
                .push(styled(Text::literal(separator), GRAY));
        }
        let mut counter = Text::literal(suffix.counter);
        if let Some(color) = suffix.color {
            counter = styled(counter, color);
        }
        event.displayname.children.push(counter);
    }

    fn client_chat_received(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientChatReceivedEvent<'_>,
    ) -> Flow {
        sync_world(host);
        reset_on_death(host, &event.message);
        let Ok(line) = host.text_string(&event.message) else {
            return Flow::Continue;
        };
        if logic::is_round_end(&line) {
            pops_clear();
        }
        Flow::Continue
    }

    fn register_client_commands(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        for usage in [
            "resetcounter",
            "resetcounter <player:word>",
            "showpops",
            "showpops <player:word>",
        ] {
            event.commands.push(Command::new(usage));
        }
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let mut parts = event.command.split_whitespace();
        let Some(name) = parts.next() else {
            return Flow::Continue;
        };
        let argument = parts.next();

        match (name, argument) {
            ("resetcounter", None) => reset_all(host),
            ("resetcounter", Some(player)) => reset_player(host, player),
            ("showpops", None) => show_pops(host),
            ("showpops", Some(player)) => show_player_pops(host, player),
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }
}
