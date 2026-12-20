pub const WINDOW_TITLE: &str = "Haunted House";
pub const VIEWPORT_WIDTH: f32 = 1280.0;
pub const VIEWPORT_HEIGHT: f32 = 720.0;
pub const FIXED_TIMESTEP_SECONDS: f32 = 1.0 / 60.0;
pub const ENTRY_PROMPT_TEXT: &str = "Press Enter to enter the house";
pub const SKIP_HINT_TEXT: &str = "Enter/Space: Next   |   S/Tab: Skip   |   Esc: Quit";
pub const MODERATE_RAIN_INTENSITY: f32 = 0.55;
pub const HEAVY_RAIN_INTENSITY: f32 = 1.0;
pub const SCREEN_DARKEN_SPEED_PER_SECOND: f32 = 0.8;

pub const NARRATOR_LINES: [&str; 6] = [
    "Jungu was on the way back from work to his house, he had to walk back to his house.",
    "That's when the rain started pouring down.",
    "\"He had forgotten his umbrella\"",
    "He looked around saw a house nearby which was in the middle of a deserted area. Jungu ran there to the house to take shelter from the rain.",
    "Then the rain became more heavy and he was being almost drenched, jungu knocks on the door and shouts : \"Is someone there.......... ?\", no replies.",
    "Jungu tries to open the door and he realises the door was not locked.",
];

pub const NARRATOR_LINE_DURATIONS_SECONDS: [f32; 6] = [
    5.5,
    4.0,
    3.5,
    7.0,
    7.5,
    5.5,
];
