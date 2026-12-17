// The mod's page (Options > Mods > Smooth Player Animations).
fn smooth_player_animations_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::smooth_player_animations_glue::page(game, mod_id, buttons);
}
