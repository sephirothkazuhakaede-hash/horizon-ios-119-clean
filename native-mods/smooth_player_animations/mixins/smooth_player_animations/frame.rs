// Each frame: the switches to the pose engine.
fn smooth_player_animations_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    crate::game::smooth_player_animations_glue::frame(game, elapsed);
}
