// anim::setup RETURN (pinned): the game's own pose of a model is done; a player's body gets the
// authored clips laid over it.
fn smooth_player_animations_setup(
    m: &crate::mobs::Mob,
    s: &crate::mobs::anim::State,
    p: &mut crate::mobs::anim::Poses,
) {
    crate::mobs::anim::smooth_player_animations::apply(m, s, p);
}
