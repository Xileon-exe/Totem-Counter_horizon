use super::*;

fn cfg_from(bools: &[(&str, bool)], floats: &[(&str, f64)]) -> Config {
    read_config_from(
        |key| {
            bools
                .iter()
                .find(|entry| entry.0 == key)
                .map(|entry| entry.1)
        },
        |key| {
            floats
                .iter()
                .find(|entry| entry.0 == key)
                .map(|entry| entry.1)
        },
    )
}

#[test]
fn defaults_match_the_mod() {
    let cfg = cfg_from(&[], &[]);
    assert!(cfg.display_enabled);
    assert_eq!(cfg.x, -1);
    assert_eq!(cfg.y, -1);
    assert!(!cfg.use_default_totem);
    assert!(cfg.display_colors);
    assert_eq!(cfg.outline_thickness, 1);
    assert!(!cfg.colored_xp_bar);
    assert!(!cfg.always_show_bar);
    assert!(!cfg.show_pop_counter);
    assert!(cfg.counter_enabled);
    assert!(cfg.separator);
    assert!(cfg.counter_colors);
    assert_eq!(cfg, Config::DEFAULT);
}

#[test]
fn reads_every_setting() {
    let cfg = cfg_from(
        &[
            ("display_enabled", false),
            ("use_default_totem", true),
            ("display_colors", false),
            ("colored_xp_bar", true),
            ("always_show_bar", true),
            ("show_pop_counter", true),
            ("counter_enabled", false),
            ("separator", false),
            ("counter_colors", false),
        ],
        &[("x", 12.6), ("y", -7.4), ("outline_thickness", 2.4)],
    );
    assert!(!cfg.display_enabled);
    assert_eq!(cfg.x, 13);
    assert_eq!(cfg.y, -7);
    assert!(cfg.use_default_totem);
    assert!(!cfg.display_colors);
    assert_eq!(cfg.outline_thickness, 2);
    assert!(cfg.colored_xp_bar);
    assert!(cfg.always_show_bar);
    assert!(cfg.show_pop_counter);
    assert!(!cfg.counter_enabled);
    assert!(!cfg.separator);
    assert!(!cfg.counter_colors);
}

#[test]
fn missing_settings_keep_defaults() {
    let cfg = cfg_from(&[("separator", false)], &[("x", 42.0)]);
    assert!(!cfg.separator);
    assert_eq!(cfg.x, 42);
    assert_eq!(cfg.y, -1);
    assert_eq!(cfg.outline_thickness, 1);
    assert!(cfg.display_enabled);
    assert!(cfg.counter_colors);
}

#[test]
fn outline_thickness_handles_the_old_percentage() {
    assert_eq!(outline_pixels(0.0), 0);
    assert_eq!(outline_pixels(1.0), 1);
    assert_eq!(outline_pixels(2.9), 3);
    assert_eq!(outline_pixels(3.0), 3);
    assert_eq!(outline_pixels(-4.0), 0);
    assert_eq!(outline_pixels(10.0), 1);
    assert_eq!(outline_pixels(100.0), 3);
    assert_eq!(outline_pixels(f64::NAN), 0);
}

#[test]
fn non_finite_settings_do_not_panic() {
    let cfg = cfg_from(
        &[],
        &[
            ("x", f64::NAN),
            ("y", f64::NAN),
            ("outline_thickness", f64::NAN),
        ],
    );
    assert_eq!(cfg.x, 0);
    assert_eq!(cfg.y, 0);
    assert_eq!(cfg.outline_thickness, 0);
}

#[test]
fn totem_ids() {
    assert!(is_totem("minecraft:totem_of_undying"));
    assert!(is_totem("voidtotem:totem_of_void_undying"));
    assert!(!is_totem("minecraft:shield"));
    assert!(!is_totem("minecraft:totem_of_undying "));
}

#[test]
fn no_totem_counts_as_zero() {
    assert_eq!(total_totems::<&str>(&[], None), 0);
    assert_eq!(
        total_totems(&[("minecraft:shield", 64)], None),
        0,
        "a full stack of shields is not a totem"
    );
}

#[test]
fn one_totem_counts_as_one() {
    assert_eq!(total_totems(&[("minecraft:totem_of_undying", 1)], None), 1);
}

#[test]
fn stacks_and_offhand_add_up() {
    let main = [
        ("minecraft:totem_of_undying", 2),
        ("voidtotem:totem_of_void_undying", 3),
        ("minecraft:shield", 64),
    ];
    assert_eq!(total_totems(&main, None), 5);
    assert_eq!(
        total_totems(&main, Some(("minecraft:totem_of_undying", 1))),
        6
    );
}

#[test]
fn a_consumed_totem_lowers_the_count() {
    let mut pops = WorldPops::new();
    assert_eq!(total_totems(&[("minecraft:totem_of_undying", 2)], None), 2);
    pops.bump("Alice");
    assert_eq!(pops.get("Alice"), 1);
    assert_eq!(total_totems(&[("minecraft:totem_of_undying", 1)], None), 1);
}

#[test]
fn moving_a_totem_to_the_offhand_keeps_the_count() {
    let two_main_slots = total_totems(
        &[
            ("minecraft:totem_of_undying", 1),
            ("minecraft:totem_of_undying", 1),
        ],
        None,
    );
    let main_and_offhand = total_totems(
        &[("minecraft:totem_of_undying", 1)],
        Some(("minecraft:totem_of_undying", 1)),
    );
    assert_eq!(two_main_slots, 2);
    assert_eq!(main_and_offhand, two_main_slots);
}

#[test]
fn non_totems_do_not_count() {
    assert_eq!(
        total_totems(&[("minecraft:shield", 64)], Some(("minecraft:shield", 1))),
        0
    );
}

#[test]
fn a_stack_contributes_its_units_only_when_it_is_a_totem() {
    assert_eq!(totem_units("minecraft:totem_of_undying", 3), 3);
    assert_eq!(totem_units("minecraft:shield", 64), 0);
    assert_eq!(totem_units("voidtotem:totem_of_void_undying", 1), 1);
}

#[test]
fn pop_mode_reads_pops_and_totem_mode_reads_totems() {
    assert_eq!(
        count_for_display(true, || panic!("totems must not be read"), || 7),
        7
    );
    assert_eq!(
        count_for_display(false, || 4, || panic!("pops must not be read")),
        4
    );
    assert_eq!(
        count_for_display(true, || panic!("totems must not be read"), || 0),
        0,
        "a player who never popped shows a zero count"
    );
}

#[test]
fn hud_text_shows_pops_with_a_minus() {
    assert_eq!(hud_text(false, 3), "3");
    assert_eq!(hud_text(true, 3), "-3");
    assert_eq!(hud_text(true, 1), "-1");
}

fn counted(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn the_name_suffix_keeps_the_separator_and_colour() {
    let suffix = name_suffix(&Config::DEFAULT, 3).unwrap();
    assert_eq!(suffix.plain_text(), " | -3");
    assert_eq!(suffix.separator, Some("| "));
    assert_eq!(suffix.color, Some(pop_color(3)));
}

#[test]
fn the_name_suffix_can_drop_the_separator_and_colour() {
    let cfg = Config {
        separator: false,
        counter_colors: false,
        ..Config::DEFAULT
    };
    let suffix = name_suffix(&cfg, 3).unwrap();
    assert_eq!(suffix.plain_text(), " -3");
    assert_eq!(suffix.separator, None);
    assert_eq!(suffix.color, None);
}

#[test]
fn a_disabled_name_counter_adds_nothing() {
    let cfg = Config {
        counter_enabled: false,
        ..Config::DEFAULT
    };
    assert!(name_suffix(&cfg, 3).is_none());
}

#[test]
fn pop_colours_follow_the_ladder() {
    assert_eq!(pop_color(0), 0xFFFF_5555);
    assert_eq!(pop_color(1), 0xFF55_FF55);
    assert_eq!(pop_color(2), 0xFF55_FF55);
    assert_eq!(pop_color(3), 0xFF00_AA00);
    assert_eq!(pop_color(4), 0xFF00_AA00);
    assert_eq!(pop_color(5), 0xFFFF_FF55);
    assert_eq!(pop_color(6), 0xFFFF_FF55);
    assert_eq!(pop_color(7), 0xFFFF_AA00);
    assert_eq!(pop_color(8), 0xFFFF_AA00);
    assert_eq!(pop_color(9), 0xFFFF_5555);
}

#[test]
fn totem_colours_are_the_inverted_ladder() {
    assert_eq!(totem_color(0), 0xFF55_FF55);
    assert_eq!(totem_color(1), 0xFFFF_5555);
    assert_eq!(totem_color(2), 0xFFFF_5555);
    assert_eq!(totem_color(3), 0xFFFF_AA00);
    assert_eq!(totem_color(4), 0xFFFF_AA00);
    assert_eq!(totem_color(5), 0xFFFF_FF55);
    assert_eq!(totem_color(6), 0xFFFF_FF55);
    assert_eq!(totem_color(7), 0xFF00_AA00);
    assert_eq!(totem_color(8), 0xFF00_AA00);
    assert_eq!(totem_color(9), 0xFF55_FF55);
}

#[test]
fn colours_off_is_white() {
    let cfg = Config {
        display_colors: false,
        ..Config::DEFAULT
    };
    assert_eq!(count_color(&cfg, 3), 0xFFFF_FFFF);
}

#[test]
fn count_colour_uses_the_active_mode() {
    assert_eq!(count_color(&Config::DEFAULT, 3), totem_color(3));
    let pops = Config {
        show_pop_counter: true,
        ..Config::DEFAULT
    };
    assert_eq!(count_color(&pops, 3), pop_color(3));
}

#[test]
fn the_bar_needs_the_setting_and_a_count() {
    assert!(!should_render_bar(&Config::DEFAULT, 1));
    let colored = Config {
        colored_xp_bar: true,
        ..Config::DEFAULT
    };
    assert!(!should_render_bar(&colored, 0));
    assert!(should_render_bar(&colored, 1));
    assert!(should_render_bar(&colored, 10));
    assert!(!should_render_bar(&colored, 11));
}

#[test]
fn always_show_extends_the_bar_past_ten() {
    let cfg = Config {
        colored_xp_bar: true,
        always_show_bar: true,
        ..Config::DEFAULT
    };
    assert!(should_render_bar(&cfg, 11));
    assert!(should_render_bar(&cfg, 64));
    assert!(!should_render_bar(&cfg, 0));
}

#[test]
fn text_coords_centres_on_the_icon() {
    assert_eq!(text_coords(6, 320, 152, 100), (157, 109));
}

#[test]
fn text_coords_moves_right_of_an_off_centre_icon() {
    assert_eq!(text_coords(6, 320, 10, 100), (28, 104));
}

#[test]
fn text_coords_moves_left_of_an_off_centre_icon() {
    assert_eq!(text_coords(6, 320, 300, 100), (292, 104));
}

#[test]
fn round_end_markers_clear_the_counter() {
    for marker in ROUND_END_MESSAGES {
        assert!(is_round_end(&format!("prefix {marker} suffix")));
    }
    assert!(is_round_end("Alice has won the round."));
    assert!(!is_round_end("Alice has won the round"));
    assert!(!is_round_end("winners:"));
}

#[test]
fn only_zero_or_less_health_is_dead() {
    assert!(!is_dead(None));
    assert!(!is_dead(Some(0.5)));
    assert!(is_dead(Some(0.0)));
    assert!(is_dead(Some(-1.0)));
}

#[test]
fn word_matching_is_whole_and_case_insensitive() {
    assert!(contains_word("[RED] Alice", "Alice"));
    assert!(contains_word("[RED] ALICE", "alice"));
    assert!(contains_word("Alice!", "Alice"));
    assert!(!contains_word("Malice", "Alice"));
    assert!(!contains_word("Alice2", "Alice"));
    assert!(!contains_word("Alice_", "Alice"));
    assert!(!contains_word("", "Alice"));
    assert!(!contains_word("Alice", ""));
}

#[test]
fn the_longest_counted_name_wins() {
    let names = counted(&["Alice", "Alice Smith"]);
    assert_eq!(
        name_within("[RED] Alice Smith", &names),
        Some("Alice Smith".to_owned())
    );
    let only = counted(&["Alice"]);
    assert_eq!(name_within("Alice2", &only), None);
    assert_eq!(name_within("Malice", &only), None);
}

#[test]
fn the_first_counted_name_on_the_line_wins() {
    let names = counted(&["Alice", "Bob"]);
    assert_eq!(
        first_in("Alice was slain by Bob", &names),
        Some("Alice".to_owned())
    );
    assert_eq!(
        first_in("Bob was slain by Alice", &names),
        Some("Bob".to_owned())
    );
    assert_eq!(first_in("Nobody", &names), None);
}

#[test]
fn the_death_victim_is_the_argument_or_inside_it() {
    let names = counted(&["Alice", "Bob"]);
    assert_eq!(
        death_victim_target(Some("Alice"), "Alice", &names),
        Some("Alice".to_owned())
    );
    assert_eq!(
        death_victim_target(Some("[RED] Alice"), "Alice", &names),
        Some("Alice".to_owned())
    );
    assert_eq!(
        death_victim_target(Some("alice"), "Alice", &names),
        Some("Alice".to_owned())
    );
    assert_eq!(
        death_victim_target(None, "Alice", &names),
        Some("Alice".to_owned())
    );
    assert_eq!(
        death_victim_target(Some("Bob"), "Alice", &names),
        Some("Bob".to_owned())
    );
}

#[test]
fn a_name_that_only_contains_another_is_not_the_victim() {
    assert_eq!(
        death_victim_target(Some("Alice2"), "Alice2", &counted(&["Alice"])),
        None
    );
    assert_eq!(
        death_victim_target(Some("Alice2"), "Alice2", &counted(&["Alice2"])),
        Some("Alice2".to_owned())
    );
}

#[test]
fn the_nearest_player_gets_the_pop() {
    let candidates = [(1.0, true, Some("Alice")), (4.0, true, Some("Bob"))];
    assert_eq!(closest_player(&candidates, 3.0), Some("Alice".to_owned()));
}

#[test]
fn a_mob_at_the_sound_is_ignored() {
    let candidates = [(0.25, false, Some("Cow")), (1.0, true, Some("Alice"))];
    assert_eq!(closest_player(&candidates, 3.0), Some("Alice".to_owned()));
}

#[test]
fn out_of_reach_entities_do_not_pop() {
    let candidates = [(10.0, true, Some("Bob"))];
    assert_eq!(closest_player(&candidates, 3.0), None);
}

#[test]
fn a_nameless_player_does_not_pop() {
    let candidates = [(1.0, true, None::<&str>)];
    assert_eq!(closest_player(&candidates, 3.0), None);
}

#[test]
fn a_tie_keeps_the_first_player() {
    let candidates = [(1.0, true, Some("Alice")), (1.0, true, Some("Bob"))];
    assert_eq!(closest_player(&candidates, 3.0), Some("Alice".to_owned()));
}

#[test]
fn distance_sq_measures_the_reach() {
    assert_eq!(distance_sq([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]), 25.0);
}

#[test]
fn a_new_world_starts_empty() {
    let mut pops = WorldPops::new();
    assert_eq!(pops.get("Alice"), 0);
    assert_eq!(pops.has("Alice"), None);
}

#[test]
fn pops_count_from_zero_to_three() {
    let mut pops = WorldPops::new();
    pops.bump("Alice");
    assert_eq!(pops.get("Alice"), 1);
    pops.bump("Alice");
    assert_eq!(pops.get("Alice"), 2);
    pops.bump("Alice");
    assert_eq!(pops.get("Alice"), 3);
}

#[test]
fn removing_a_player_clears_the_count() {
    let mut pops = WorldPops::new();
    pops.bump("Alice");
    assert!(pops.remove("Alice"));
    assert_eq!(pops.get("Alice"), 0);
    assert_eq!(pops.has("Alice"), None);
    assert!(!pops.remove("Alice"));
}

#[test]
fn removal_ignores_the_case_of_the_name() {
    let mut pops = WorldPops::new();
    pops.bump("Alice");
    assert_eq!(pops.get("alice"), 1);
    assert!(pops.remove("ALICE"));
    assert_eq!(pops.get("Alice"), 0);
}

#[test]
fn clearing_resets_the_open_world() {
    let mut pops = WorldPops::new();
    pops.bump("Alice");
    pops.bump("Bob");
    pops.clear();
    assert_eq!(pops.get("Alice"), 0);
    assert_eq!(pops.get("Bob"), 0);
    assert!(pops.snapshot().is_empty());
}

#[test]
fn worlds_keep_their_own_counts() {
    let mut pops = WorldPops::new();
    pops.set_world("server:one");
    pops.bump("Alice");
    pops.bump("Alice");
    pops.set_world("server:two");
    pops.bump("Alice");
    assert_eq!(pops.get("Alice"), 1);
    pops.set_world("server:one");
    assert_eq!(pops.get("Alice"), 2);
}

#[test]
fn the_default_world_is_separate() {
    let mut pops = WorldPops::new();
    pops.bump("Alice");
    pops.set_world("server:one");
    assert_eq!(pops.get("Alice"), 0);
    pops.set_world("");
    assert_eq!(pops.get("Alice"), 1);
}

#[test]
fn a_departed_player_is_gone_from_the_snapshot() {
    let mut pops = WorldPops::new();
    pops.set_world("server:one");
    pops.bump("Alice");
    pops.bump("Bob");
    assert!(pops.remove("Alice"));
    assert_eq!(pops.get("Alice"), 0);
    assert_eq!(pops.snapshot(), vec![("Bob".to_owned(), 1)]);
}

#[test]
fn the_snapshot_lists_the_open_world() {
    let mut pops = WorldPops::new();
    pops.set_world("server:one");
    pops.bump("Alice");
    pops.bump("Bob");
    pops.bump("Bob");
    assert_eq!(
        pops.snapshot(),
        vec![("Alice".to_owned(), 1), ("Bob".to_owned(), 2)]
    );
}
