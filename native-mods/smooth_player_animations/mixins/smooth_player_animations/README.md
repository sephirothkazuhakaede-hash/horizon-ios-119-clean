# Smooth Player Animations (Horizon PE native mod)

Third-person player animation after the Fabric mod Smooth Player Animations by HuaXiaoSheng, written
anew for Horizon's own model code. Used with the original author's permission (as stated by this
edition's maintainer; keep that on record). Clips: the keyframes of the original mod, embedded in
`clips.rs` (generated); 38 of its clips are by Kevin Merrill, MIT (`LICENSE-Clips`).

What it does: a player's standing, walking, running, walking backwards, the skid after a sprint,
jumping and falling are authored clips that fade into each other (6 ticks, ease in-out sine), with
the original's state thresholds and 3-tick debounce, and a body lean when turning. Page: on/off,
strength (how far the clips take over: 50 / 80 / 100%), body lean.

It leaves to the game: sneaking, swimming, elytra, sleeping, riding, emotes, arms with a job (a
swing, a shield, a bow), and every mob that is not a player or mannequin.

How: `[[injection]] setup` runs at the return of `horizon_client_lib::mobs::anim::setup`, when the
game's own pose of the model is done, and adjusts the `Poses` (`engine.rs::apply`). State is kept per
mob id and stepped once per game tick from the age, so repeated draws in a frame are identical.

## Not built or run
Written against the source of this repository (`mobs/anim.rs`, `mobs.rs`) and the manifests of
`lively_hands`; not compiled. First build, then look at these in order:
1. `ROT_SIGN` / `POS_SIGN` (top of `engine.rs`): if limbs swing mirrored or the body bobs the wrong
   way, flip the sign of an axis. Clip positions were checked: negative y is up (y down model space).
2. Clip rotations are taken as absolute from rest (limbs/body) or added to the look (head).
3. Easing: a key's `easeInSine` is applied to the segment that starts at it (assumed).
4. Arms: "busy" is guessed from the game's own arm rotation (y or z turned) and `State::swing`.

To add to a build: put this folder in `native-mods/`, list `smooth_player_animations` in
`native-mods/prebuilt.txt` (HNMod catalog channel) or `built-in.txt` (every build), add a row to
`native-mods/README.md`, and run `tools/ios_native_mods.py` as for the other folders.
