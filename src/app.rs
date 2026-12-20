use macroquad::prelude::{get_frame_time, next_frame};

use haunted_house::config::FIXED_TIMESTEP_SECONDS;
use haunted_house::game_state::GameState;

use crate::input::{is_quit_requested, poll_player_command};
use crate::renderer::SceneRenderer;

pub struct Application {
    game_state: GameState,
    renderer: SceneRenderer,
    accumulated_time_seconds: f32,
    elapsed_total_seconds: f32,
}

impl Application {
    pub fn new() -> Self {
        Self {
            game_state: GameState::new(),
            renderer: SceneRenderer::new(),
            accumulated_time_seconds: 0.0,
            elapsed_total_seconds: 0.0,
        }
    }

    pub async fn run(&mut self) {
        loop {
            if is_quit_requested() {
                break;
            }

            if let Some(command) = poll_player_command() {
                self.game_state.handle_command(command);
            }

            let frame_delta_seconds = get_frame_time().min(0.1);
            self.elapsed_total_seconds += frame_delta_seconds;
            self.accumulated_time_seconds += frame_delta_seconds;

            while self.accumulated_time_seconds >= FIXED_TIMESTEP_SECONDS {
                self.game_state.update(FIXED_TIMESTEP_SECONDS);
                self.accumulated_time_seconds -= FIXED_TIMESTEP_SECONDS;
            }

            self.renderer
                .render(&self.game_state, self.elapsed_total_seconds);
            next_frame().await;
        }
    }
}
