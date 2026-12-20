use crate::config::{NARRATOR_LINES, NARRATOR_LINE_DURATIONS_SECONDS};

pub struct CutsceneState {
    narrator_line_index: usize,
    elapsed_in_line_seconds: f32,
    completed: bool,
}

impl Default for CutsceneState {
    fn default() -> Self {
        Self::new()
    }
}

impl CutsceneState {
    pub fn new() -> Self {
        Self {
            narrator_line_index: 0,
            elapsed_in_line_seconds: 0.0,
            completed: false,
        }
    }

    pub fn narrator_line_index(&self) -> usize {
        self.narrator_line_index
    }

    pub fn elapsed_in_line_seconds(&self) -> f32 {
        self.elapsed_in_line_seconds
    }

    pub fn is_completed(&self) -> bool {
        self.completed
    }

    pub fn current_line_text(&self) -> Option<&'static str> {
        if self.completed {
            return None;
        }
        NARRATOR_LINES.get(self.narrator_line_index).copied()
    }

    pub fn current_line_duration_seconds(&self) -> f32 {
        NARRATOR_LINE_DURATIONS_SECONDS
            .get(self.narrator_line_index)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn current_line_progress(&self) -> f32 {
        let duration = self.current_line_duration_seconds();
        if duration <= 0.0 {
            return 1.0;
        }
        (self.elapsed_in_line_seconds / duration).clamp(0.0, 1.0)
    }

    pub fn update(&mut self, delta_seconds: f32) {
        if self.completed || delta_seconds <= 0.0 {
            return;
        }
        self.elapsed_in_line_seconds += delta_seconds;
        let line_duration = self.current_line_duration_seconds();
        if self.elapsed_in_line_seconds >= line_duration {
            self.advance_line();
        }
    }

    pub fn advance_line(&mut self) {
        if self.completed {
            return;
        }
        if self.narrator_line_index + 1 < NARRATOR_LINES.len() {
            self.narrator_line_index += 1;
            self.elapsed_in_line_seconds = 0.0;
        } else {
            self.skip_to_end();
        }
    }

    pub fn skip_to_end(&mut self) {
        self.narrator_line_index = NARRATOR_LINES.len().saturating_sub(1);
        self.elapsed_in_line_seconds = self.current_line_duration_seconds();
        self.completed = true;
    }
}
