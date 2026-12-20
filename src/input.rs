use macroquad::prelude::{is_key_pressed, KeyCode};

use haunted_house::game_state::PlayerCommand;

pub fn poll_player_command() -> Option<PlayerCommand> {
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        return Some(PlayerCommand::AdvanceOrConfirm);
    }
    if is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Tab) {
        return Some(PlayerCommand::SkipCutscene);
    }
    None
}

pub fn is_quit_requested() -> bool {
    is_key_pressed(KeyCode::Escape)
}
