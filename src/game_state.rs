use crate::config::{
    HEAVY_RAIN_INTENSITY, MODERATE_RAIN_INTENSITY, SCREEN_DARKEN_SPEED_PER_SECOND,
};
use crate::cutscene::CutsceneState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpeningPhase {
    Cutscene,
    PromptingEntry,
    EnteringHouse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerCommand {
    AdvanceOrConfirm,
    SkipCutscene,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JunguFacing {
    Front,
    Back,
}

pub struct GameState {
    opening_phase: OpeningPhase,
    cutscene: CutsceneState,
    jungu_reached_threshold: bool,
    screen_darkness: f32,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    pub fn new() -> Self {
        Self {
            opening_phase: OpeningPhase::Cutscene,
            cutscene: CutsceneState::new(),
            jungu_reached_threshold: false,
            screen_darkness: 0.0,
        }
    }

    pub fn opening_phase(&self) -> OpeningPhase {
        self.opening_phase
    }

    pub fn narrator_line_index(&self) -> usize {
        self.cutscene.narrator_line_index()
    }

    pub fn elapsed_in_line_seconds(&self) -> f32 {
        self.cutscene.elapsed_in_line_seconds()
    }

    pub fn current_subtitle(&self) -> Option<&'static str> {
        match self.opening_phase {
            OpeningPhase::Cutscene => self.cutscene.current_line_text(),
            OpeningPhase::PromptingEntry | OpeningPhase::EnteringHouse => None,
        }
    }

    pub fn jungu_reached_threshold(&self) -> bool {
        self.jungu_reached_threshold
    }

    pub fn entry_prompt_visible(&self) -> bool {
        self.opening_phase == OpeningPhase::PromptingEntry
    }

    pub fn screen_darkness(&self) -> f32 {
        self.screen_darkness
    }

    pub fn rain_intensity(&self) -> f32 {
        match self.opening_phase {
            OpeningPhase::Cutscene => match self.cutscene.narrator_line_index() {
                0 => 0.0,
                1 | 2 | 3 => MODERATE_RAIN_INTENSITY,
                _ => HEAVY_RAIN_INTENSITY,
            },
            OpeningPhase::PromptingEntry | OpeningPhase::EnteringHouse => HEAVY_RAIN_INTENSITY,
        }
    }

    pub fn jungu_facing(&self) -> JunguFacing {
        match self.opening_phase {
            OpeningPhase::Cutscene => match self.cutscene.narrator_line_index() {
                0 | 1 | 2 => JunguFacing::Front,
                _ => JunguFacing::Back,
            },
            OpeningPhase::PromptingEntry | OpeningPhase::EnteringHouse => JunguFacing::Back,
        }
    }

    pub fn jungu_approach_progress(&self) -> f32 {
        match self.opening_phase {
            OpeningPhase::Cutscene => match self.cutscene.narrator_line_index() {
                0 | 1 | 2 => 0.0,
                3 => 0.2 + 0.8 * self.cutscene.current_line_progress(),
                _ => 1.0,
            },
            OpeningPhase::PromptingEntry | OpeningPhase::EnteringHouse => 1.0,
        }
    }

    pub fn is_house_visible(&self) -> bool {
        match self.opening_phase {
            OpeningPhase::Cutscene => self.cutscene.narrator_line_index() >= 3,
            OpeningPhase::PromptingEntry | OpeningPhase::EnteringHouse => true,
        }
    }

    pub fn is_jungu_knocking(&self) -> bool {
        self.opening_phase == OpeningPhase::Cutscene && self.cutscene.narrator_line_index() == 4
    }

    pub fn update(&mut self, delta_seconds: f32) {
        if delta_seconds <= 0.0 {
            return;
        }
        match self.opening_phase {
            OpeningPhase::Cutscene => {
                self.cutscene.update(delta_seconds);
                if self.cutscene.is_completed() {
                    self.enter_prompting_entry_phase();
                }
            }
            OpeningPhase::PromptingEntry => {}
            OpeningPhase::EnteringHouse => {
                self.screen_darkness = (self.screen_darkness
                    + SCREEN_DARKEN_SPEED_PER_SECOND * delta_seconds)
                    .clamp(0.0, 1.0);
            }
        }
    }

    pub fn handle_command(&mut self, command: PlayerCommand) {
        match (self.opening_phase, command) {
            (OpeningPhase::Cutscene, PlayerCommand::AdvanceOrConfirm) => {
                self.cutscene.advance_line();
                if self.cutscene.is_completed() {
                    self.enter_prompting_entry_phase();
                }
            }
            (OpeningPhase::Cutscene, PlayerCommand::SkipCutscene) => {
                self.cutscene.skip_to_end();
                self.enter_prompting_entry_phase();
            }
            (OpeningPhase::PromptingEntry, PlayerCommand::AdvanceOrConfirm) => {
                self.opening_phase = OpeningPhase::EnteringHouse;
            }
            (OpeningPhase::PromptingEntry, PlayerCommand::SkipCutscene)
            | (OpeningPhase::EnteringHouse, _) => {}
        }
    }

    fn enter_prompting_entry_phase(&mut self) {
        self.jungu_reached_threshold = true;
        self.opening_phase = OpeningPhase::PromptingEntry;
    }
}
