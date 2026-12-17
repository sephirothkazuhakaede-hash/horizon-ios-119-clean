// Smooth Player Animations in the game: the page (Options > Mods) and the switches, which the
// pose engine (`horizon_client::mobs::anim::smooth_player_animations`) is given each frame.
use super::Game;
use horizon_client::mod_api::NativeMod;
use std::sync::Mutex;
use std::time::Duration;

pub(super) const ID: &str = "smooth_player_animations";
const NAME: &str = "Smooth Player Animations";
const VERSION: &str = "1.0.0";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Settings {
    pub enabled: bool,
    /// 0 subtle, 1 normal, 2 full.
    pub strength: u8,
    pub lean: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: true, strength: 2, lean: true }
    }
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

fn flag(game: &Game<'_>, key: &str, default: bool) -> bool {
    game.native_setting(ID, key).map_or(default, |v| v.trim() != "false")
}

pub(super) fn settings(game: &Game<'_>) -> Settings {
    let mut kept = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = *kept {
        return s;
    }
    let d = Settings::default();
    let s = Settings {
        enabled: flag(game, "enabled", d.enabled),
        strength: game
            .native_setting(ID, "strength")
            .and_then(|v| v.trim().parse::<u8>().ok())
            .filter(|v| *v <= 2)
            .unwrap_or(d.strength),
        lean: flag(game, "lean", d.lean),
    };
    *kept = Some(s);
    s
}

fn store(game: &Game<'_>, s: Settings) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    let b = |v: bool| if v { "true" } else { "false" };
    game.native_set_setting(ID, "enabled", b(s.enabled));
    game.native_set_setting(ID, "strength", &s.strength.to_string());
    game.native_set_setting(ID, "lean", b(s.lean));
    horizon_client::mobs::anim::smooth_player_animations::configure(s.enabled, s.strength, s.lean);
}

/// Each frame: the engine has the switches (a cheap store of three values).
pub(super) fn frame(game: &mut Game<'_>, _elapsed: Duration) {
    let s = settings(game);
    horizon_client::mobs::anim::smooth_player_animations::configure(s.enabled, s.strength, s.lean);
}

pub(super) fn list(mods: &mut Vec<NativeMod>) {
    mods.push(NativeMod {
        id: ID.into(),
        title: format!("{NAME} {VERSION}"),
        description: "Smooth third-person player animations (after the Fabric mod of the same name): \
            walking, running, walking backwards, the skid after a sprint, jumping and falling are \
            authored clips that fade into each other, with a body lean when you turn. Sneaking, \
            swimming, elytra, riding and items in use stay the game's own."
            .into(),
        keys: Vec::new(),
    });
}

pub(super) fn page(game: &Game<'_>, mod_id: &str, labels: &mut Vec<String>) {
    if mod_id != ID {
        return;
    }
    let s = settings(game);
    let (on, off) = ("ON", "OFF");
    let strengths = ["Subtle", "Normal", "Full"];
    labels.push(format!("{NAME}: {}", if s.enabled { on } else { off }));
    labels.push(format!("Strength: {}", strengths[usize::from(s.strength.min(2))]));
    labels.push(format!("Body lean: {}", if s.lean { on } else { off }));
}

pub(super) fn page_click(game: &Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ID {
        return;
    }
    let mut s = settings(game);
    match button {
        0 => s.enabled = !s.enabled,
        1 => s.strength = (s.strength + 1) % 3,
        2 => s.lean = !s.lean,
        _ => return,
    }
    store(game, s);
}
