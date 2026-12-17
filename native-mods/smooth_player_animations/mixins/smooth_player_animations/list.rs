// The mod's row in Options > Mods.
fn smooth_player_animations_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::smooth_player_animations_glue::list(mods);
}
