//! Host-free decisions from the mod's hooks.
//!
//! Nothing here touches `mod_api` or a host: the hooks gather the values and call these
//! functions, which keeps the counting, display and reset rules testable with `cargo test`.

pub const LINE_HEIGHT: i32 = 9;
pub const OUTLINE_PX_MAX: i32 = 3;
pub const OUTLINE_PX_DEFAULT: i32 = 1;

const CUSTOM_TOTEMS: [&str; 1] = ["voidtotem:totem_of_void_undying"];
const ROUND_END_MESSAGES: [&str; 5] = [
    "Winners:",
    "has won the round.",
    "has won the game!",
    "Winner: NONE!",
    "Match Complete",
];

/// `TotemCounterConfig`'s fields and defaults, in the original's order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    pub display_enabled: bool,
    pub x: i32,
    pub y: i32,
    pub use_default_totem: bool,
    pub display_colors: bool,
    pub outline_thickness: i32,
    pub colored_xp_bar: bool,
    pub always_show_bar: bool,
    pub show_pop_counter: bool,
    pub counter_enabled: bool,
    pub separator: bool,
    pub counter_colors: bool,
}

impl Config {
    pub const DEFAULT: Self = Self {
        display_enabled: true,
        x: -1,
        y: -1,
        use_default_totem: false,
        display_colors: true,
        outline_thickness: OUTLINE_PX_DEFAULT,
        colored_xp_bar: false,
        always_show_bar: false,
        show_pop_counter: false,
        counter_enabled: true,
        separator: true,
        counter_colors: true,
    };
}

/// Read every setting through two getters, keeping the hook's fallbacks.
pub fn read_config_from(
    mut get_bool: impl FnMut(&str) -> Option<bool>,
    mut get_f64: impl FnMut(&str) -> Option<f64>,
) -> Config {
    Config {
        display_enabled: get_bool("display_enabled").unwrap_or(true),
        x: get_f64("x").map_or(-1, |value| value.round() as i32),
        y: get_f64("y").map_or(-1, |value| value.round() as i32),
        use_default_totem: get_bool("use_default_totem").unwrap_or(false),
        display_colors: get_bool("display_colors").unwrap_or(true),
        outline_thickness: get_f64("outline_thickness").map_or(OUTLINE_PX_DEFAULT, outline_pixels),
        colored_xp_bar: get_bool("colored_xp_bar").unwrap_or(false),
        always_show_bar: get_bool("always_show_bar").unwrap_or(false),
        show_pop_counter: get_bool("show_pop_counter").unwrap_or(false),
        counter_enabled: get_bool("counter_enabled").unwrap_or(true),
        separator: get_bool("separator").unwrap_or(true),
        counter_colors: get_bool("counter_colors").unwrap_or(true),
    }
}

/// `outline_thickness` as the pixel width to draw; a stored value above its range is one the
/// previous 0.2.0 build wrote when it read the setting as a percentage of the nine-row line.
pub fn outline_pixels(value: f64) -> i32 {
    let value = value.round() as i32;
    if value > OUTLINE_PX_MAX {
        return ((value * LINE_HEIGHT + 50) / 100).clamp(0, OUTLINE_PX_MAX);
    }
    value.clamp(0, OUTLINE_PX_MAX)
}

/// `getPopColor`: light green for 1-2, dark green 3-4, yellow 5-6, gold 7-8, red otherwise.
pub fn pop_color(pops: i32) -> u32 {
    match pops {
        1 | 2 => 0xFF55_FF55,
        3 | 4 => 0xFF00_AA00,
        5 | 6 => 0xFFFF_FF55,
        7 | 8 => 0xFFFF_AA00,
        _ => 0xFFFF_5555,
    }
}

/// `getTotemColor`: the same ladder inverted, red for 1-2 and light green otherwise.
pub fn totem_color(amount: i32) -> u32 {
    match amount {
        1 | 2 => 0xFFFF_5555,
        3 | 4 => 0xFFFF_AA00,
        5 | 6 => 0xFFFF_FF55,
        7 | 8 => 0xFF00_AA00,
        _ => 0xFF55_FF55,
    }
}

/// `getColor`: white when colours are off, else the ladder of the count's mode.
pub fn count_color(cfg: &Config, count: i32) -> u32 {
    if !cfg.display_colors {
        return 0xFFFF_FFFF;
    }
    if cfg.show_pop_counter {
        pop_color(count)
    } else {
        totem_color(count)
    }
}

/// Items that count as totems beside `minecraft:totem_of_undying`.
pub fn is_totem(id: &str) -> bool {
    id == "minecraft:totem_of_undying" || CUSTOM_TOTEMS.contains(&id)
}

/// The units a stack contributes to the totem count: its size when it is a totem, else zero.
pub fn totem_units<S: AsRef<str>>(id: S, count: i32) -> i32 {
    if is_totem(id.as_ref()) { count } else { 0 }
}

/// Test helper: every totem unit in the main inventory plus the off hand.
#[cfg(test)]
pub fn total_totems<S: AsRef<str>>(main: &[(S, i32)], offhand: Option<(S, i32)>) -> i32 {
    let mut total = 0;
    for (id, count) in main {
        total += totem_units(id.as_ref(), *count);
    }
    if let Some((id, count)) = offhand {
        total += totem_units(id.as_ref(), count);
    }
    total
}

/// Pick the count the HUD shows without reading the branch it does not need.
pub fn count_for_display(
    show_pop_counter: bool,
    totems: impl FnOnce() -> i32,
    pops: impl FnOnce() -> i32,
) -> i32 {
    if show_pop_counter { pops() } else { totems() }
}

/// The exact digits the HUD draws: `-N` for pops, `N` for totems.
pub fn hud_text(show_pop_counter: bool, count: i32) -> String {
    if show_pop_counter {
        format!("-{count}")
    } else {
        count.to_string()
    }
}

/// The pieces the name-tag hook appends, kept separate for their styles.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NameSuffix {
    pub space: &'static str,
    pub separator: Option<&'static str>,
    pub counter: String,
    pub color: Option<u32>,
}

impl NameSuffix {
    #[cfg(test)]
    pub fn plain_text(&self) -> String {
        format!(
            "{}{}{}",
            self.space,
            self.separator.unwrap_or(""),
            self.counter
        )
    }
}

/// `None` when `counter_enabled` is off, so a disabled name tag reads nothing.
pub fn name_suffix(cfg: &Config, count: i32) -> Option<NameSuffix> {
    if !cfg.counter_enabled {
        return None;
    }
    Some(NameSuffix {
        space: " ",
        separator: cfg.separator.then_some("| "),
        counter: format!("-{count}"),
        color: cfg.counter_colors.then(|| pop_color(count)),
    })
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. A copy of the MPL is in `LICENSE` and
// `assets/ukulib/source/license.txt`.
/// `Ukutils.getTextCoords`: centred on the 16x16 icon, moved beside it when off-centre.
///
/// Rust adaptation of ukulib 2.1.0+26.2 (`Ukutils.java`, commit `ee09832`), under MPL-2.0.
/// The upstream source is embedded at
/// `assets/ukulib/source/common/src/main/java/net/uku3lig/ukulib/utils/ukutils.java`.
/// See `LICENSE` and `NOTICE.md`.
pub fn text_coords(text_width: i32, screen_width: i32, x: i32, y: i32) -> (i32, i32) {
    const WIDTH: i32 = 16;
    const HEIGHT: i32 = 16;
    let mut tx = x + (WIDTH / 2) - (text_width / 2);
    let mut ty = y + HEIGHT + 2 - LINE_HEIGHT;
    let rx = x - ((screen_width - WIDTH) / 2);
    if rx.abs() >= 2 {
        tx = if rx < 0 {
            x + WIDTH + 2
        } else {
            x - 2 - text_width
        };
        ty = y + (HEIGHT / 2) - (LINE_HEIGHT / 2);
    }
    (tx, ty)
}

/// `MixinExperienceBarRenderer.shouldRenderBar`'s count test.
pub fn should_render_bar(cfg: &Config, count: i32) -> bool {
    cfg.colored_xp_bar && (count <= 10 || cfg.always_show_bar) && count != 0
}

/// `MixinChatComponent.roundEndMessages`: a chat line containing one of these clears the counter.
pub fn is_round_end(line: &str) -> bool {
    ROUND_END_MESSAGES
        .iter()
        .any(|marker| line.contains(marker))
}

/// A client is told its own health; zero or below is the death signal.
pub fn is_dead(health: Option<f32>) -> bool {
    health.is_some_and(|health| health <= 0.0)
}

/// Whether `name` sits in `text` as a whole word, ignoring ASCII case.
pub fn contains_word(text: &str, name: &str) -> bool {
    word_index(text, name).is_some()
}

/// The byte offset of `name` in `text` as a whole word, ignoring ASCII case.
pub fn word_index(text: &str, name: &str) -> Option<usize> {
    if name.is_empty() {
        return None;
    }
    // Both sides are lowercased ASCII-only, so the byte offsets still line up.
    let haystack = text.to_ascii_lowercase();
    let needle = name.to_ascii_lowercase();
    for (start, _) in haystack.match_indices(needle.as_str()) {
        let end = start + needle.len();
        let before = haystack[..start].chars().next_back();
        let after = haystack[end..].chars().next();
        if before.is_none_or(|c| !is_word_char(c)) && after.is_none_or(|c| !is_word_char(c)) {
            return Some(start);
        }
    }
    None
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// A counted player named inside `text` as a whole word, longest first.
pub fn name_within(text: &str, names: &[String]) -> Option<String> {
    names
        .iter()
        .filter(|name| contains_word(text, name))
        .max_by_key(|name| name.len())
        .cloned()
}

/// The counted name whose whole-word appearance starts earliest in `text`.
pub fn first_in(text: &str, names: &[String]) -> Option<String> {
    names
        .iter()
        .filter_map(|name| word_index(text, name).map(|at| (at, name)))
        .min_by_key(|(at, _)| *at)
        .map(|(_, name)| name.clone())
}

/// The name a death line's victim argument names, before falling back to the whole line.
pub fn death_victim_target(
    rendered: Option<&str>,
    literal: &str,
    names: &[String],
) -> Option<String> {
    for candidate in [rendered, Some(literal)].into_iter().flatten() {
        if let Some(name) = names
            .iter()
            .find(|name| name.eq_ignore_ascii_case(candidate))
        {
            return Some(name.clone());
        }
        if let Some(name) = name_within(candidate, names) {
            return Some(name);
        }
    }
    None
}

/// Squared distance between two feet positions.
pub fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

/// The nearest named player within `reach`, ignoring mobs and unreachable entities.
pub fn closest_player<S: AsRef<str>>(
    candidates: &[(f64, bool, Option<S>)],
    reach: f64,
) -> Option<String> {
    let mut best: Option<(f64, &str)> = None;
    for (distance, is_player, name) in candidates {
        if !*is_player || *distance > reach * reach {
            continue;
        }
        let Some(name) = name.as_ref() else {
            continue;
        };
        if best
            .as_ref()
            .is_none_or(|(best_distance, _)| *distance < *best_distance)
        {
            best = Some((*distance, name.as_ref()));
        }
    }
    best.map(|(_, name)| name.to_owned())
}

/// Every world's counters, and which world is open. The key is the one `current_world` reads.
#[derive(Debug, Default)]
pub struct WorldPops {
    current: Option<String>,
    worlds: Vec<(String, Vec<(String, i32)>)>,
}

impl WorldPops {
    pub const fn new() -> Self {
        Self {
            current: None,
            worlds: Vec::new(),
        }
    }

    /// Point the counters at `world`, leaving every other world's where they are.
    pub fn set_world(&mut self, world: impl Into<String>) {
        let world = world.into();
        if self.current.as_deref() != Some(world.as_str()) {
            self.current = Some(world);
        }
    }

    /// The counters of the world now open, made on first use.
    fn entries(&mut self) -> &mut Vec<(String, i32)> {
        let key = self.current.clone().unwrap_or_default();
        let index = match self.worlds.iter().position(|(world, _)| *world == key) {
            Some(index) => index,
            None => {
                self.worlds.push((key, Vec::new()));
                self.worlds.len() - 1
            }
        };
        &mut self.worlds[index].1
    }

    /// The count recorded for `name`; a server's case change still matches.
    pub fn has(&mut self, name: &str) -> Option<i32> {
        let entries = self.entries();
        entries
            .iter()
            .find(|(listed, _)| listed == name)
            .or_else(|| {
                entries
                    .iter()
                    .find(|(listed, _)| listed.eq_ignore_ascii_case(name))
            })
            .map(|(_, count)| *count)
    }

    pub fn get(&mut self, name: &str) -> i32 {
        self.has(name).unwrap_or(0)
    }

    /// `pops.compute(uuid, (_, i) -> i == null ? 1 : i + 1)`.
    pub fn bump(&mut self, name: &str) {
        let entries = self.entries();
        match entries.iter_mut().find(|(listed, _)| listed == name) {
            Some((_, count)) => *count += 1,
            None => entries.push((name.to_owned(), 1)),
        }
    }

    /// `pops.remove(uuid)`: whether a count was there to remove.
    pub fn remove(&mut self, name: &str) -> bool {
        let entries = self.entries();
        let before = entries.len();
        entries.retain(|(listed, _)| listed != name && !listed.eq_ignore_ascii_case(name));
        entries.len() != before
    }

    pub fn clear(&mut self) {
        self.entries().clear();
    }

    pub fn snapshot(&mut self) -> Vec<(String, i32)> {
        self.entries().clone()
    }
}

#[cfg(test)]
mod tests;
