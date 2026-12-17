// Smooth Player Animations for Horizon PE: the pose of a player's body, worked out where the game
// poses every model (`anim::setup`, at its return). The game's own animation is done by then, so
// this lays authored clips over it: crossfaded between states, with a body lean when turning.
//
// What it drives: standing, walking, running, walking backwards, the skid after a sprint, jumping
// and falling. What it leaves to the game: sneaking, swimming, elytra, sleeping, riding, an
// emote, anything with a special arm pose (bows, shields, a swing), and every other mob.
//
// Clips: `super::smooth_player_animations_clips` (rotations in degrees, positions in pixels).
// Part order of a pose: x, y, z, x/y/z rotation (radians), x/y/z scale (as `Poses::get`).
use super::smooth_player_animations_clips::{CLIPS, Clip};
use super::{Poses, State};
use crate::mobs::Mob;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(true);
/// 0 subtle, 1 normal, 2 full: how far the clips take over from the game's own animation.
static STRENGTH: AtomicU8 = AtomicU8::new(2);
static LEAN: AtomicBool = AtomicBool::new(true);

/// Called each frame by the mod's page (settings).
pub fn configure(enabled: bool, strength: u8, lean: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
    STRENGTH.store(strength.min(2), Ordering::Relaxed);
    LEAN.store(lean, Ordering::Relaxed);
}

// ---- tuning: the constants of the original mod -------------------------------------------------

/// Ticks a state change takes to fade in (the mod's "smoothness").
const FADE_TICKS: f32 = 6.0;
const WALK_THRESHOLD: f32 = 0.018;
const RUN_SPEED: f32 = 0.24;
const SPEED_WINDOW: usize = 8;
const DEBOUNCE_TICKS: u32 = 3;
const YAW_TO_LEAN: f32 = 0.5;
const LEAN_SMOOTH: f32 = 0.25;
const MAX_LEAN_DEG: f32 = 12.0;
/// If a clip looks mirrored (arms and legs swinging the wrong way) flip these.
const ROT_SIGN: [f32; 3] = [1.0, 1.0, 1.0];
const POS_SIGN: [f32; 3] = [1.0, 1.0, 1.0];

// Bones in `clips.rs`.
const BODY: usize = 0;
const TORSO: usize = 1;
const HEAD: usize = 2;
const R_ARM: usize = 3;
const L_ARM: usize = 4;
const R_LEG: usize = 5;
const L_LEG: usize = 6;
const PARTS: [&str; 7] = ["body", "body", "head", "right_arm", "left_arm", "right_leg", "left_leg"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Loco {
    Idle,
    Walk,
    Run,
    Back,
    SprintStop,
    Jump,
    Fall,
}
impl Loco {
    fn ground(self) -> bool {
        matches!(self, Loco::Idle | Loco::Walk | Loco::Run | Loco::Back)
    }
    fn rank(self) -> u8 {
        match self {
            Loco::Walk | Loco::Back => 1,
            Loco::Run => 2,
            _ => 0,
        }
    }
}

/// What a clip says for each bone: 3 position + 3 rotation values, and whether each is driven.
#[derive(Clone, Copy, Default)]
struct Layer {
    val: [[f32; 6]; 7],
    w: [[f32; 2]; 7],
}

fn clip(name: &str) -> Option<&'static Clip> {
    CLIPS.iter().find(|c| c.name == name)
}

fn ease_in_sine(t: f32) -> f32 {
    1.0 - (t * std::f32::consts::FRAC_PI_2).cos()
}
fn ease_in_out_sine(t: f32) -> f32 {
    -((std::f32::consts::PI * t).cos() - 1.0) / 2.0
}

fn sample(c: &Clip, ticks: f32) -> Layer {
    let mut t = ticks / 20.0;
    t = if c.length > 0.0 {
        if c.mode == 1 { t.rem_euclid(c.length) } else { t.min(c.length) }
    } else {
        0.0
    };
    let mut out = Layer::default();
    for tr in c.tracks {
        let keys = tr.keys;
        let v = if keys.len() == 1 || t <= keys[0].t {
            keys[0].v
        } else if t >= keys[keys.len() - 1].t {
            keys[keys.len() - 1].v
        } else {
            let i = keys.partition_point(|k| k.t <= t) - 1;
            let (a, b) = (&keys[i], &keys[i + 1]);
            let mut f = (t - a.t) / (b.t - a.t);
            // ASSUMPTION: a key's easing shapes the segment that starts at it.
            if a.ease_in {
                f = ease_in_sine(f);
            }
            [a.v[0] + (b.v[0] - a.v[0]) * f, a.v[1] + (b.v[1] - a.v[1]) * f, a.v[2] + (b.v[2] - a.v[2]) * f]
        };
        let (b, chan) = (usize::from(tr.bone), usize::from(tr.chan));
        for k in 0..3 {
            out.val[b][chan * 3 + k] = if chan == 1 { v[k].to_radians() * ROT_SIGN[k] } else { v[k] * POS_SIGN[k] };
        }
        out.w[b][chan] = 1.0;
    }
    out
}

/// `from` to `to` at `t`: a channel neither drives stays undriven; one that only one drives
/// fades in or out.
fn mix(from: &Layer, to: &Layer, t: f32) -> Layer {
    let mut out = Layer::default();
    for b in 0..7 {
        for chan in 0..2 {
            let (wa, wb) = (from.w[b][chan] * (1.0 - t), to.w[b][chan] * t);
            let w = wa + wb;
            out.w[b][chan] = from.w[b][chan] * (1.0 - t) + to.w[b][chan] * t;
            if w > 1e-6 {
                for k in 0..3 {
                    let i = chan * 3 + k;
                    out.val[b][i] = (from.val[b][i] * wa + to.val[b][i] * wb) / w;
                }
            }
        }
    }
    out
}

struct Track {
    seen: u64,
    start_tick: f32,
    last_tick: i64,
    last_pos: Option<[f32; 2]>,
    speeds: [f32; SPEED_WINDOW],
    speed_i: usize,
    recent_max: f32,
    sprint_buf: i32,
    recently_running: i32,
    skid: i32,
    last_ground: bool,
    state: Option<Loco>,
    pending: Option<Loco>,
    pending_ticks: u32,
    from: Layer,
    cur: Option<&'static Clip>,
    clip_start: f32,
    fade_start: f32,
    /// What was put on the model last (the source of the next crossfade).
    shown: Layer,
    prev_yaw: f32,
    has_yaw: bool,
    lean_now: f32,
    lean_prev: f32,
    lean_curr: f32,
    foot: bool,
}

impl Track {
    fn new() -> Self {
        Track {
            seen: 0,
            start_tick: 0.0,
            last_tick: i64::MIN,
            last_pos: None,
            speeds: [0.0; SPEED_WINDOW],
            speed_i: 0,
            recent_max: 0.0,
            sprint_buf: 0,
            recently_running: 0,
            skid: 0,
            last_ground: true,
            state: None,
            pending: None,
            pending_ticks: 0,
            from: Layer::default(),
            cur: None,
            clip_start: 0.0,
            fade_start: 0.0,
            shown: Layer::default(),
            prev_yaw: 0.0,
            has_yaw: false,
            lean_now: 0.0,
            lean_prev: 0.0,
            lean_curr: 0.0,
            foot: false,
        }
    }

    /// One game tick of the state machine and the lean.
    fn tick(&mut self, m: &Mob, age: f32) {
        let pos = [m.position.x as f32, m.position.z as f32];
        let (dx, dz) = match self.last_pos {
            Some(l) => (pos[0] - l[0], pos[1] - l[1]),
            None => (0.0, 0.0),
        };
        self.last_pos = Some(pos);
        let speed = (dx * dx + dz * dz).sqrt();
        self.speeds[self.speed_i] = speed;
        self.speed_i = (self.speed_i + 1) % SPEED_WINDOW;
        self.recent_max = self.speeds.iter().cloned().fold(0.0, f32::max);

        let moving = speed > WALK_THRESHOLD;
        let yaw = m.body_yaw.to_radians();
        let dot = dx * -yaw.sin() + dz * yaw.cos();
        let backward = moving && dot < -0.3 * speed;

        let sprinting = m.extra.sprinting;
        self.sprint_buf = if sprinting && moving { (self.sprint_buf + 1).min(8) } else { (self.sprint_buf - 1).max(0) };
        let running = self.recent_max >= RUN_SPEED && self.sprint_buf > 2;

        // the skid: it was running, now it stands
        if running {
            self.recently_running = 6;
        } else if self.recently_running > 0 {
            self.recently_running -= 1;
        }
        let skid_len = clip("sprint_stop").map_or(16, |c| (c.length * 20.0).ceil() as i32);
        if self.recently_running > 0 && !moving && m.on_ground {
            self.skid = (skid_len - 4).max(1);
            self.recently_running = 0;
        } else if moving || !m.on_ground {
            self.skid = 0;
        } else if self.skid > 0 {
            self.skid -= 1;
        }

        let vy = (m.position.y - m.previous.y) as f32;
        let just_jumped = !m.on_ground && self.last_ground && vy > 0.0;
        if just_jumped {
            self.foot = !self.foot;
        }
        self.last_ground = m.on_ground;

        let raw = if !m.on_ground {
            if vy > 0.0 { Loco::Jump } else { Loco::Fall }
        } else if self.skid > 0 {
            Loco::SprintStop
        } else if !moving {
            Loco::Idle
        } else if backward {
            Loco::Back
        } else if running {
            Loco::Run
        } else {
            Loco::Walk
        };
        let next = self.debounce(raw);
        if Some(next) != self.state {
            self.play(next, age);
        }

        // lean: roll with the turn, eased a quarter of the way each tick
        let yaw_deg = m.body_yaw;
        if !self.has_yaw {
            self.prev_yaw = yaw_deg;
            self.has_yaw = true;
        }
        let mut d = yaw_deg - self.prev_yaw;
        while d > 180.0 {
            d -= 360.0;
        }
        while d < -180.0 {
            d += 360.0;
        }
        self.prev_yaw = yaw_deg;
        let target = if moving && m.on_ground { (-d * YAW_TO_LEAN).clamp(-MAX_LEAN_DEG, MAX_LEAN_DEG) } else { 0.0 };
        self.lean_now += (target - self.lean_now) * LEAN_SMOOTH;
        self.lean_prev = self.lean_curr;
        self.lean_curr = self.lean_now;
    }

    /// Idle, walk and run change only after 3 ticks (speeding up is at once).
    fn debounce(&mut self, raw: Loco) -> Loco {
        let Some(cur) = self.state else { return raw };
        if raw == cur || !(raw.ground() && cur.ground()) || raw.rank() > cur.rank() {
            self.pending = None;
            self.pending_ticks = 0;
            return raw;
        }
        if self.pending == Some(raw) {
            self.pending_ticks += 1;
        } else {
            self.pending = Some(raw);
            self.pending_ticks = 1;
        }
        if self.pending_ticks < DEBOUNCE_TICKS { cur } else { raw }
    }

    fn play(&mut self, next: Loco, age: f32) {
        let name = match next {
            Loco::Idle => "idle",
            Loco::Walk => "walking",
            Loco::Run => "running",
            Loco::Back => "walk_back",
            Loco::SprintStop => "sprint_stop",
            Loco::Jump => if self.foot { "jump_second" } else { "jump_first" },
            Loco::Fall => if self.foot { "fall_second" } else { "fall_first" },
        };
        self.from = self.shown;
        self.cur = clip(name);
        self.clip_start = age;
        self.fade_start = age;
        self.state = Some(next);
    }
}

struct World {
    tracks: HashMap<u32, Track>,
    calls: u64,
}
static WORLD: Mutex<Option<World>> = Mutex::new(None);

fn is_player(m: &Mob) -> bool {
    matches!(&*m.kind.id, "minecraft:player")
}

/// Lays the clips over `p`, which holds the game's own pose for this frame.
pub fn apply(m: &Mob, s: &State, p: &mut Poses) {
    if !ENABLED.load(Ordering::Relaxed) || !is_player(m) || m.emote.is_some() {
        return;
    }
    // Poses the clips do not own.
    let pose_free = matches!(m.extra.avatar_pose, crate::pose::Pose::Standing);
    if !pose_free || m.extra.crouching || m.extra.passenger || !m.alive() {
        return;
    }
    let strength = [0.5_f32, 0.8, 1.0][usize::from(STRENGTH.load(Ordering::Relaxed).min(2))];

    let mut guard = WORLD.lock().unwrap_or_else(|e| e.into_inner());
    let world = guard.get_or_insert_with(|| World { tracks: HashMap::new(), calls: 0 });
    world.calls += 1;
    let calls = world.calls;
    if calls % 8192 == 0 {
        world.tracks.retain(|_, t| calls - t.seen < 40_000);
    }
    let t = world.tracks.entry(m.id).or_insert_with(Track::new);
    t.seen = calls;

    // One step per game tick, whatever the frame rate; a model whose age went back is a new one.
    let tick = s.age.floor() as i64;
    if t.last_tick != i64::MIN && (tick < t.last_tick - 2 || tick > t.last_tick + 40) {
        *t = Track::new();
        t.seen = calls;
    }
    if tick != t.last_tick {
        t.last_tick = tick;
        t.tick(m, s.age);
    }
    let Some(cur) = t.cur else { return };

    // The layer for this frame: the clip, faded in from what was shown before it.
    let target = sample(cur, s.age - t.clip_start);
    let f = ((s.age - t.fade_start) / FADE_TICKS).clamp(0.0, 1.0);
    let layer = if f < 1.0 { mix(&t.from, &target, ease_in_out_sine(f)) } else { target };
    t.shown = layer;

    // Arms stay the game's where it gives them a job (a swing, a block, a bow): they turn in
    // directions walking never does. Read without `get`, which marks the poses changed.
    let turned = |p: &Poses, name: &str| {
        p.map.get(&super::key(name)).is_some_and(|r| r[4].abs() > 0.15 || r[5].abs() > 0.2)
    };
    let arms_free = s.swing <= 0.0 && !turned(&*p, "right_arm") && !turned(&*p, "left_arm");

    // The body's root offset moves every part; the torso's own offset only the body.
    let root = [layer.val[BODY][0], layer.val[BODY][1], layer.val[BODY][2]];
    for (i, part) in PARTS.iter().enumerate() {
        if i == TORSO || !p.has(part) {
            continue;
        }
        if (i == R_ARM || i == L_ARM) && !arms_free {
            continue;
        }
        let pose = p.get(part);
        let wr = if i == BODY { layer.w[BODY][1].max(layer.w[TORSO][1]) } else { layer.w[i][1] } * strength;
        for k in 0..3 {
            pose[k] += (layer.val[i][k] + if i == BODY { 0.0 } else { root[k] }) * strength;
        }
        for k in 0..3 {
            let clip_rot = layer.val[i][3 + k] + if i == BODY { layer.val[TORSO][3 + k] } else { 0.0 };
            if i == HEAD {
                // the head keeps looking where the player looks
                pose[3 + k] += clip_rot * wr;
            } else {
                pose[3 + k] += (clip_rot - pose[3 + k]) * wr;
            }
        }
        if i == BODY {
            for k in 0..3 {
                pose[k] += layer.val[TORSO][k] * strength;
            }
        }
    }

    // Roll with a turn (upper body).
    if LEAN.load(Ordering::Relaxed) && t.cur.is_some() {
        let lean = (t.lean_prev + (t.lean_curr - t.lean_prev) * s.partial).to_radians() * strength;
        for part in ["body", "head", "right_arm", "left_arm"] {
            if p.has(part) {
                p.get(part)[5] += lean;
            }
        }
    }
}
