// A click on the mod's page.
fn smooth_player_animations_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::smooth_player_animations_glue::page_click(game, mod_id, button);
}
