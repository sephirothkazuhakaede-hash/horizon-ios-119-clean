fn smooth_player_animations_setup(
    m: &crate::mobs::Mob,
    s: &crate::mobs::anim::State,
    p: &mut crate::mobs::anim::Poses,
    value: (),
) -> () {
    crate::mobs::anim::smooth_player_animations::apply(m, s, p);
    value
}