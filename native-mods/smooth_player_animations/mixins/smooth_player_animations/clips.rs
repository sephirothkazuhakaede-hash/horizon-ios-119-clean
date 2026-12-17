// GENERATED from the Smooth Player Animations clips (author's permission; the 38 clips by Kevin Merrill are MIT, (c) 2023, see LICENSE-Clips).
// Rotations in degrees, positions in model pixels, as authored. Bones: body torso head right_arm left_arm right_leg left_leg.
pub struct Key { pub t: f32, pub v: [f32; 3], pub ease_in: bool }
pub struct Track { pub bone: u8, pub chan: u8, pub keys: &'static [Key] }
/// mode: 0 once (holds its last frame), 1 loop.
pub struct Clip { pub name: &'static str, pub length: f32, pub mode: u8, pub tracks: &'static [Track] }

pub static CLIPS: &[Clip] = &[
    Clip { name: "idle", length: 2.0f32, mode: 1, tracks: &[
        Track { bone: 0, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.2f32, 0.0f32], ease_in: true }, Key { t: 2.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: true },
        ] },
        Track { bone: 1, chan: 0, keys: &[
            Key { t: 0.0f32, v: [-0.1f32, 0.0f32, -0.8f32], ease_in: false }, Key { t: 2.0f32, v: [-0.1f32, 0.0f32, -0.8f32], ease_in: true },
        ] },
        Track { bone: 1, chan: 1, keys: &[
            Key { t: 0.0f32, v: [2.5f32, 7.5f32, 0.0f32], ease_in: false }, Key { t: 2.0f32, v: [2.5f32, 7.5f32, 0.0f32], ease_in: true },
        ] },
        Track { bone: 2, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, -0.8f32], ease_in: false }, Key { t: 2.0f32, v: [0.0f32, 0.0f32, -0.8f32], ease_in: true },
        ] },
        Track { bone: 3, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false }, Key { t: 0.28f32, v: [0.0f32, -0.2f32, -0.3f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false }, Key { t: 1.28f32, v: [0.0f32, 0.2f32, -0.3f32], ease_in: false }, Key { t: 2.0f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 1, keys: &[
            Key { t: 0.0f32, v: [2.5f32, 0.0f32, 10.0f32], ease_in: false }, Key { t: 0.28f32, v: [2.49848f32, 0.08722f32, 8.0019f32], ease_in: false }, Key { t: 1.0f32, v: [2.5f32, 0.0f32, 10.0f32], ease_in: false }, Key { t: 1.28f32, v: [2.49848f32, -0.08722f32, 11.9981f32], ease_in: false }, Key { t: 2.0f32, v: [2.5f32, 0.0f32, 10.0f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, -1.1f32], ease_in: false }, Key { t: 0.28f32, v: [0.0f32, -0.2f32, -1.1f32], ease_in: true }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, -1.1f32], ease_in: true }, Key { t: 1.28f32, v: [0.0f32, 0.2f32, -1.1f32], ease_in: true }, Key { t: 2.0f32, v: [0.0f32, 0.0f32, -1.1f32], ease_in: true },
        ] },
        Track { bone: 4, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-2.5f32, 0.0f32, -7.5f32], ease_in: false }, Key { t: 0.28f32, v: [-2.49848f32, 0.08722f32, -5.5019f32], ease_in: true }, Key { t: 1.0f32, v: [-2.5f32, 0.0f32, -7.5f32], ease_in: true }, Key { t: 1.28f32, v: [-2.49848f32, -0.08722f32, -9.4981f32], ease_in: true }, Key { t: 2.0f32, v: [-2.5f32, 0.0f32, -7.5f32], ease_in: true },
        ] },
        Track { bone: 5, chan: 0, keys: &[
            Key { t: 0.0f32, v: [-0.2f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 2.0f32, v: [-0.2f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 1, keys: &[
            Key { t: 0.0f32, v: [3.0f32, 5.0f32, 0.0f32], ease_in: false }, Key { t: 2.0f32, v: [3.0f32, 5.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, -0.9f32], ease_in: false }, Key { t: 2.0f32, v: [0.0f32, 0.0f32, -0.9f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-3.0f32, -2.5f32, 0.0f32], ease_in: false }, Key { t: 2.0f32, v: [-3.0f32, -2.5f32, 0.0f32], ease_in: false },
        ] },
    ] },
    Clip { name: "walking", length: 0.5f32, mode: 1, tracks: &[
        Track { bone: 1, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -0.2f32, 0.0f32], ease_in: false }, Key { t: 0.1154f32, v: [-0.5f32, 0.3f32, 0.0f32], ease_in: false }, Key { t: 0.2308f32, v: [0.0f32, -0.3f32, 0.0f32], ease_in: false }, Key { t: 0.3462f32, v: [0.4f32, 0.15f32, 0.0f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 1, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -5.0f32, 0.0f32], ease_in: false }, Key { t: 0.1154f32, v: [-0.08391f32, 1.92125f32, -2.50141f32], ease_in: false }, Key { t: 0.2308f32, v: [0.0f32, 10.0f32, 0.0f32], ease_in: false }, Key { t: 0.3462f32, v: [0.10912f32, 2.49762f32, 2.50238f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, -5.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -0.3f32, 0.0f32], ease_in: false }, Key { t: 0.1154f32, v: [-0.4f32, 0.2f32, 0.0f32], ease_in: false }, Key { t: 0.2308f32, v: [0.0f32, -0.3f32, 0.0f32], ease_in: false }, Key { t: 0.3462f32, v: [0.4f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, -0.3f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false }, Key { t: 0.2308f32, v: [0.0f32, 0.0f32, 0.6f32], ease_in: false }, Key { t: 0.3462f32, v: [0.4f32, 0.0f32, 0.07f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 1, keys: &[
            Key { t: 0.0f32, v: [22.48072f32, -0.95645f32, 2.30991f32], ease_in: false }, Key { t: 0.2308f32, v: [-12.45392f32, 1.08089f32, 4.88206f32], ease_in: false }, Key { t: 0.5f32, v: [22.48072f32, -0.95645f32, 2.30991f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.1154f32, v: [-0.2f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-17.43745f32, -1.50179f32, -4.76968f32], ease_in: false }, Key { t: 0.2308f32, v: [24.97911f32, 1.05627f32, -2.26603f32], ease_in: false }, Key { t: 0.5f32, v: [-17.43745f32, -1.50179f32, -4.76968f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, -0.8f32], ease_in: false }, Key { t: 0.1154f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.2308f32, v: [0.0f32, 0.0f32, 1.5f32], ease_in: false }, Key { t: 0.3462f32, v: [0.0f32, 2.0f32, -1.12f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, 0.0f32, -0.8f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-22.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.1154f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.2308f32, v: [17.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.3462f32, v: [-2.59843f32, -0.06467f32, 2.2951f32], ease_in: false }, Key { t: 0.5f32, v: [-22.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 1.6f32], ease_in: false }, Key { t: 0.1154f32, v: [0.0f32, 3.0f32, -1.4f32], ease_in: false }, Key { t: 0.2308f32, v: [0.0f32, 0.0f32, -0.8f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, 0.0f32, 1.6f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 1, keys: &[
            Key { t: 0.0f32, v: [17.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.2308f32, v: [-27.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5f32, v: [17.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
    ] },
    Clip { name: "running", length: 0.5f32, mode: 1, tracks: &[
        Track { bone: 0, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 4.0f32, 1.0f32], ease_in: false }, Key { t: 0.0417f32, v: [0.0f32, 1.5f32, 1.5f32], ease_in: false }, Key { t: 0.0833f32, v: [0.0f32, -1.0f32, 1.0f32], ease_in: false }, Key { t: 0.125f32, v: [0.0f32, 0.25f32, 1.75f32], ease_in: false }, Key { t: 0.1667f32, v: [0.0f32, 1.5f32, 2.17f32], ease_in: false }, Key { t: 0.2083f32, v: [0.0f32, 2.75f32, 2.08f32], ease_in: false }, Key { t: 0.25f32, v: [0.0f32, 4.0f32, 1.0f32], ease_in: false }, Key { t: 0.2917f32, v: [0.0f32, 2.0f32, 1.5f32], ease_in: false }, Key { t: 0.3333f32, v: [0.0f32, 0.0f32, 1.0f32], ease_in: false }, Key { t: 0.375f32, v: [0.0f32, 1.0f32, 1.75f32], ease_in: false }, Key { t: 0.4167f32, v: [0.0f32, 2.0f32, 2.17f32], ease_in: false }, Key { t: 0.4583f32, v: [0.0f32, 3.0f32, 2.09f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, 4.0f32, 1.0f32], ease_in: false },
        ] },
        Track { bone: 0, chan: 1, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.125f32, v: [10.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.25f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.375f32, v: [10.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 0, keys: &[
            Key { t: 0.0f32, v: [-1.0f32, -3.0f32, -3.0f32], ease_in: false }, Key { t: 0.0833f32, v: [0.0f32, -1.0f32, -4.0f32], ease_in: false }, Key { t: 0.25f32, v: [1.0f32, -3.0f32, -4.0f32], ease_in: false }, Key { t: 0.3333f32, v: [0.0f32, -2.0f32, -5.0f32], ease_in: false }, Key { t: 0.5f32, v: [-1.0f32, -3.0f32, -3.0f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 1, keys: &[
            Key { t: 0.0f32, v: [9.91063f32, 2.30644f32, -4.43745f32], ease_in: false }, Key { t: 0.0833f32, v: [10.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.1667f32, v: [-0.04469f32, -1.15322f32, 2.21873f32], ease_in: false }, Key { t: 0.25f32, v: [9.91063f32, -2.30644f32, 4.43745f32], ease_in: false }, Key { t: 0.3333f32, v: [7.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5f32, v: [9.91063f32, 2.30644f32, -4.43745f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 0, keys: &[
            Key { t: 0.0f32, v: [-1.0f32, -3.0f32, -3.0f32], ease_in: false }, Key { t: 0.0833f32, v: [0.0f32, -2.0f32, -4.0f32], ease_in: false }, Key { t: 0.25f32, v: [1.0f32, -3.0f32, -4.0f32], ease_in: false }, Key { t: 0.3333f32, v: [0.0f32, -2.0f32, -5.0f32], ease_in: false }, Key { t: 0.5f32, v: [-1.0f32, -3.0f32, -3.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 0, keys: &[
            Key { t: 0.0f32, v: [-1.0f32, -3.0f32, -2.0f32], ease_in: false }, Key { t: 0.25f32, v: [1.0f32, -2.0f32, -6.0f32], ease_in: false }, Key { t: 0.5f32, v: [-1.0f32, -3.0f32, -2.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 1, keys: &[
            Key { t: 0.0f32, v: [97.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.25f32, v: [-82.14048f32, -17.34551f32, -2.35666f32], ease_in: false }, Key { t: 0.5f32, v: [97.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 0, keys: &[
            Key { t: 0.0f32, v: [-1.0f32, -2.0f32, -6.0f32], ease_in: false }, Key { t: 0.25f32, v: [1.0f32, -3.0f32, -1.0f32], ease_in: false }, Key { t: 0.5f32, v: [-1.0f32, -2.0f32, -6.0f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-76.5064f32, 21.93857f32, 5.123f32], ease_in: false }, Key { t: 0.25f32, v: [102.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5f32, v: [-76.5064f32, 21.93857f32, 5.123f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, -2.0f32], ease_in: false }, Key { t: 0.0833f32, v: [0.0f32, -1.0f32, -1.67f32], ease_in: false }, Key { t: 0.1667f32, v: [0.0f32, -0.5f32, -3.83f32], ease_in: false }, Key { t: 0.25f32, v: [0.0f32, -0.5f32, -1.25f32], ease_in: false }, Key { t: 0.3333f32, v: [0.0f32, -0.14f32, -4.14f32], ease_in: false }, Key { t: 0.4167f32, v: [0.0f32, -0.07f32, -3.57f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, 0.0f32, -2.0f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-55.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.0833f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.25f32, v: [70.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.3333f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5f32, v: [-55.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.0833f32, v: [0.0f32, 0.5f32, -2.0f32], ease_in: false }, Key { t: 0.1667f32, v: [0.0f32, 0.17f32, -4.33f32], ease_in: false }, Key { t: 0.25f32, v: [0.0f32, -1.0f32, -2.0f32], ease_in: false }, Key { t: 0.3333f32, v: [0.0f32, -0.67f32, -3.33f32], ease_in: false }, Key { t: 0.5f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 1, keys: &[
            Key { t: 0.0f32, v: [70.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.0833f32, v: [-20.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.25f32, v: [-72.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.3333f32, v: [-20.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5f32, v: [70.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
    ] },
    Clip { name: "walk_back", length: 0.5644f32, mode: 1, tracks: &[
        Track { bone: 0, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.141f32, v: [0.0f32, -1.0f32, 0.0f32], ease_in: false }, Key { t: 0.2821f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.4231f32, v: [0.0f32, -1.0f32, 0.0f32], ease_in: false }, Key { t: 0.5641f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.1f32, 0.4f32, 0.9f32], ease_in: false }, Key { t: 0.141f32, v: [0.0f32, -0.2f32, 0.0f32], ease_in: false }, Key { t: 0.2821f32, v: [-0.1f32, 0.4f32, 0.9f32], ease_in: false }, Key { t: 0.4231f32, v: [0.0f32, -0.2f32, 0.0f32], ease_in: false }, Key { t: 0.5641f32, v: [0.1f32, 0.4f32, 0.9f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-3.42794f32, -6.00394f32, -0.25979f32], ease_in: false }, Key { t: 0.141f32, v: [-3.89252f32, 0.04013f32, 0.63452f32], ease_in: false }, Key { t: 0.2821f32, v: [-3.42794f32, 6.00394f32, 0.25979f32], ease_in: false }, Key { t: 0.4231f32, v: [-3.89252f32, -0.04013f32, -0.63452f32], ease_in: false }, Key { t: 0.5641f32, v: [-3.42794f32, -6.00394f32, -0.25979f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.2f32, 0.1f32, 0.3f32], ease_in: false }, Key { t: 0.141f32, v: [0.1f32, -0.3f32, -0.1f32], ease_in: false }, Key { t: 0.2821f32, v: [-0.2f32, 0.1f32, 0.3f32], ease_in: false }, Key { t: 0.4231f32, v: [-0.1f32, -0.3f32, -0.1f32], ease_in: false }, Key { t: 0.5641f32, v: [0.2f32, 0.1f32, 0.3f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.1f32, -0.2f32, 0.0f32], ease_in: false }, Key { t: 0.141f32, v: [0.0f32, -0.1f32, -0.33f32], ease_in: false }, Key { t: 0.2821f32, v: [0.0f32, 0.2f32, 1.5f32], ease_in: false }, Key { t: 0.4231f32, v: [0.0f32, -0.4f32, -0.67f32], ease_in: false }, Key { t: 0.5641f32, v: [0.1f32, -0.2f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-20.43063f32, -7.17337f32, 2.78345f32], ease_in: false }, Key { t: 0.141f32, v: [1.55f32, -2.86f32, 9.29f32], ease_in: false }, Key { t: 0.2821f32, v: [12.46286f32, 4.46504f32, 10.24803f32], ease_in: false }, Key { t: 0.4231f32, v: [0.0f32, 0.0f32, 2.5f32], ease_in: false }, Key { t: 0.5641f32, v: [-20.43063f32, -7.17337f32, 2.78345f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.2f32, 1.5f32], ease_in: false }, Key { t: 0.141f32, v: [0.0f32, -0.4f32, -0.67f32], ease_in: false }, Key { t: 0.2821f32, v: [-0.1f32, -0.2f32, 0.0f32], ease_in: false }, Key { t: 0.4231f32, v: [0.0f32, -0.1f32, -0.33f32], ease_in: false }, Key { t: 0.5641f32, v: [0.0f32, 0.2f32, 1.5f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 1, keys: &[
            Key { t: 0.0f32, v: [12.46286f32, -4.46504f32, -10.24803f32], ease_in: false }, Key { t: 0.141f32, v: [0.0f32, 0.0f32, -2.5f32], ease_in: false }, Key { t: 0.2821f32, v: [-20.43063f32, 7.17337f32, -2.78345f32], ease_in: false }, Key { t: 0.4231f32, v: [1.55f32, 2.86f32, -9.29f32], ease_in: false }, Key { t: 0.5641f32, v: [12.46286f32, -4.46504f32, -10.24803f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -1.0f32, 1.6f32], ease_in: false }, Key { t: 0.141f32, v: [-0.2f32, 0.6f32, 0.0f32], ease_in: false }, Key { t: 0.2821f32, v: [-0.3f32, 0.0f32, -0.8f32], ease_in: false }, Key { t: 0.4231f32, v: [0.0f32, 1.3f32, -2.8f32], ease_in: false }, Key { t: 0.5641f32, v: [0.0f32, -1.0f32, 1.6f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 1, keys: &[
            Key { t: 0.0f32, v: [37.47314f32, 1.60667f32, -1.91561f32], ease_in: false }, Key { t: 0.141f32, v: [2.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.2821f32, v: [-35.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.4231f32, v: [45.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5641f32, v: [37.47314f32, 1.60667f32, -1.91561f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.3f32, 0.0f32, -0.8f32], ease_in: false }, Key { t: 0.141f32, v: [0.0f32, 1.3f32, -2.8f32], ease_in: false }, Key { t: 0.2821f32, v: [0.0f32, -1.0f32, 1.6f32], ease_in: false }, Key { t: 0.4231f32, v: [0.2f32, 0.6f32, 0.0f32], ease_in: false }, Key { t: 0.5641f32, v: [0.3f32, 0.0f32, -0.8f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-35.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.141f32, v: [45.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.2821f32, v: [37.47314f32, -1.60667f32, 1.91561f32], ease_in: false }, Key { t: 0.4231f32, v: [2.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.5641f32, v: [-35.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
    ] },
    Clip { name: "sprint_stop", length: 0.16f32, mode: 0, tracks: &[
        Track { bone: 0, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -2.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -6.0f32, 8.0f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-54.24407f32, -30.24394f32, 24.4262f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.8f32, -6.0f32, 9.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 0, keys: &[
            Key { t: 0.0f32, v: [2.0f32, -4.0f32, 2.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-71.16901f32, 11.14485f32, 13.57875f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -7.0f32, 10.0f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-59.81675f32, -39.22982f32, -14.49582f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 0, keys: &[
            Key { t: 0.0f32, v: [2.0f32, -2.0f32, -2.0f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-45.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 0, keys: &[
            Key { t: 0.0f32, v: [2.0f32, -3.0f32, -1.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 1, keys: &[
            Key { t: 0.0f32, v: [65.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
    ] },
    Clip { name: "jump_first", length: 0.52f32, mode: 0, tracks: &[
        Track { bone: 0, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -8.0f32, 0.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 0, chan: 1, keys: &[
            Key { t: 0.16f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -4.0f32, -5.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -6.0f32, -5.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 1, keys: &[
            Key { t: 0.0f32, v: [22.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.16f32, v: [22.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.32f32, v: [7.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -4.0f32, -5.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -6.0f32, -5.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 0.0f32, 0.4f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 1, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -4.0f32, -4.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -6.0f32, -4.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 2.0f32, 2.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-31.74826f32, 15.94424f32, 36.80907f32], ease_in: false }, Key { t: 0.16f32, v: [-7.90484f32, 1.35981f32, 69.14204f32], ease_in: false }, Key { t: 0.32f32, v: [132.42495f32, -18.70569f32, -22.98497f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -4.0f32, -5.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -6.0f32, -5.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 2.0f32, -2.0f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 1, keys: &[
            Key { t: 0.0f32, v: [25.81849f32, 4.2361f32, -39.52832f32], ease_in: false }, Key { t: 0.16f32, v: [21.36331f32, 15.43069f32, -65.07203f32], ease_in: false }, Key { t: 0.32f32, v: [-158.4473f32, -20.43663f32, 22.15172f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 0, keys: &[
            Key { t: 0.0f32, v: [-0.1f32, -1.0f32, -2.0f32], ease_in: false }, Key { t: 0.16f32, v: [-0.1f32, -2.0f32, -4.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 0.0f32, 1.0f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 1, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 5.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, 0.0f32, 5.0f32], ease_in: false }, Key { t: 0.32f32, v: [27.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.2f32, -1.0f32, -2.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.2f32, -2.0f32, -4.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.4f32, 3.0f32, -0.2f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-0.24306f32, 0.04829f32, -3.51749f32], ease_in: false }, Key { t: 0.16f32, v: [-0.24306f32, 0.04829f32, -3.51749f32], ease_in: false }, Key { t: 0.32f32, v: [-25.24634f32, 0.02692f32, -8.51745f32], ease_in: false },
        ] },
    ] },
    Clip { name: "jump_second", length: 0.52f32, mode: 0, tracks: &[
        Track { bone: 0, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -8.0f32, 0.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 0, chan: 1, keys: &[
            Key { t: 0.16f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -4.0f32, -5.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -6.0f32, -5.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 1, keys: &[
            Key { t: 0.0f32, v: [22.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.16f32, v: [22.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.32f32, v: [7.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -4.0f32, -5.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -6.0f32, -5.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 0.0f32, 0.4f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 1, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -4.0f32, -4.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -6.0f32, -4.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 2.0f32, -2.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 1, keys: &[
            Key { t: 0.0f32, v: [46.63523f32, -35.17675f32, 19.638f32], ease_in: false }, Key { t: 0.16f32, v: [22.80763f32, -52.86145f32, 53.87321f32], ease_in: false }, Key { t: 0.32f32, v: [-153.58888f32, 11.40575f32, -22.77663f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, -4.0f32, -5.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, -6.0f32, -5.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 2.0f32, 2.0f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-36.18868f32, -34.83246f32, -20.42847f32], ease_in: false }, Key { t: 0.16f32, v: [-43.3405f32, -62.24211f32, -29.26702f32], ease_in: false }, Key { t: 0.32f32, v: [135.8401f32, 27.59411f32, -0.4524f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 0, keys: &[
            Key { t: 0.0f32, v: [-0.1f32, -1.0f32, -2.0f32], ease_in: false }, Key { t: 0.16f32, v: [-0.1f32, -2.0f32, -4.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.0f32, 3.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 1, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 5.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.0f32, 0.0f32, 5.0f32], ease_in: false }, Key { t: 0.32f32, v: [-27.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.2f32, -1.0f32, -2.0f32], ease_in: false }, Key { t: 0.16f32, v: [0.2f32, -2.0f32, -4.0f32], ease_in: false }, Key { t: 0.32f32, v: [0.4f32, 0.0f32, 1.8f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-0.24306f32, 0.04829f32, -3.51749f32], ease_in: false }, Key { t: 0.16f32, v: [-0.24306f32, 0.04829f32, -3.51749f32], ease_in: false }, Key { t: 0.32f32, v: [24.44282f32, 6.53218f32, -5.47799f32], ease_in: false },
        ] },
    ] },
    Clip { name: "fall_first", length: 1.0f32, mode: 1, tracks: &[
        Track { bone: 1, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 1, keys: &[
            Key { t: 0.0f32, v: [7.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [7.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [7.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.4f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.4f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.4f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 1, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 1, keys: &[
            Key { t: 0.0f32, v: [74.92495f32, -18.70569f32, -22.98497f32], ease_in: false }, Key { t: 0.52f32, v: [84.92495f32, -18.70569f32, -22.98497f32], ease_in: false }, Key { t: 1.0f32, v: [74.92495f32, -18.70569f32, -22.98497f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-93.4473f32, -20.43663f32, 22.15172f32], ease_in: false }, Key { t: 0.52f32, v: [-80.9473f32, -20.43663f32, 22.15172f32], ease_in: false }, Key { t: 1.0f32, v: [-93.4473f32, -20.43663f32, 22.15172f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 1.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 1.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 1.0f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 1, keys: &[
            Key { t: 0.0f32, v: [27.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [22.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [27.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.4f32, 3.0f32, -0.2f32], ease_in: false }, Key { t: 0.52f32, v: [0.4f32, 3.0f32, -0.2f32], ease_in: false }, Key { t: 1.0f32, v: [0.4f32, 3.0f32, -0.2f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-25.24634f32, 0.02692f32, -8.51745f32], ease_in: false }, Key { t: 0.52f32, v: [-20.24634f32, 0.02692f32, -8.51745f32], ease_in: false }, Key { t: 1.0f32, v: [-25.24634f32, 0.02692f32, -8.51745f32], ease_in: false },
        ] },
    ] },
    Clip { name: "fall_second", length: 1.0f32, mode: 1, tracks: &[
        Track { bone: 0, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 0, chan: 1, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, -0.3f32], ease_in: false },
        ] },
        Track { bone: 1, chan: 1, keys: &[
            Key { t: 0.0f32, v: [7.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [7.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [7.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.4f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.4f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.4f32], ease_in: false },
        ] },
        Track { bone: 2, chan: 1, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 3, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-66.61203f32, -0.76928f32, 29.30132f32], ease_in: false }, Key { t: 0.52f32, v: [-56.61203f32, -0.76928f32, 29.30132f32], ease_in: false }, Key { t: 1.0f32, v: [-66.61203f32, -0.76928f32, 29.30132f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 4, chan: 1, keys: &[
            Key { t: 0.0f32, v: [63.1614f32, 9.62121f32, -28.32444f32], ease_in: false }, Key { t: 0.52f32, v: [55.6614f32, 9.62121f32, -28.32444f32], ease_in: false }, Key { t: 1.0f32, v: [63.1614f32, 9.62121f32, -28.32444f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.0f32, 3.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [0.0f32, 3.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [0.0f32, 3.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 5, chan: 1, keys: &[
            Key { t: 0.0f32, v: [-27.5f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 0.52f32, v: [-20.0f32, 0.0f32, 0.0f32], ease_in: false }, Key { t: 1.0f32, v: [-27.5f32, 0.0f32, 0.0f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 0, keys: &[
            Key { t: 0.0f32, v: [0.4f32, 0.0f32, 1.8f32], ease_in: false }, Key { t: 0.52f32, v: [0.4f32, 0.0f32, 1.8f32], ease_in: false }, Key { t: 1.0f32, v: [0.4f32, 0.0f32, 1.8f32], ease_in: false },
        ] },
        Track { bone: 6, chan: 1, keys: &[
            Key { t: 0.0f32, v: [24.44282f32, 6.53218f32, -5.47799f32], ease_in: false }, Key { t: 0.52f32, v: [16.94282f32, 6.53218f32, -5.47799f32], ease_in: false }, Key { t: 1.0f32, v: [24.44282f32, 6.53218f32, -5.47799f32], ease_in: false },
        ] },
    ] },
];
