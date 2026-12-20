use macroquad::prelude::*;

use haunted_house::config::{ENTRY_PROMPT_TEXT, SKIP_HINT_TEXT};
use haunted_house::game_state::{GameState, JunguFacing, OpeningPhase};

const HOUSE_IMAGE_BYTES: &[u8] = include_bytes!("../assets/house/haunted-house.png");
const JUNGU_FRONT_IMAGE_BYTES: &[u8] = include_bytes!("../assets/player/jungu-front.png");
const JUNGU_BACK_IMAGE_BYTES: &[u8] = include_bytes!("../assets/player/jungu-back.png");

const MAX_RAIN_DROPS: usize = 220;

struct RainDrop {
    normalized_x: f32,
    normalized_y: f32,
    speed: f32,
    length: f32,
}

pub struct SceneRenderer {
    house_texture: Texture2D,
    jungu_front_texture: Texture2D,
    jungu_back_texture: Texture2D,
    rain_drops: Vec<RainDrop>,
}

impl SceneRenderer {
    pub fn new() -> Self {
        let house_texture =
            Texture2D::from_file_with_format(HOUSE_IMAGE_BYTES, Some(ImageFormat::Png));
        let jungu_front_texture =
            Texture2D::from_file_with_format(JUNGU_FRONT_IMAGE_BYTES, Some(ImageFormat::Png));
        let jungu_back_texture =
            Texture2D::from_file_with_format(JUNGU_BACK_IMAGE_BYTES, Some(ImageFormat::Png));

        house_texture.set_filter(FilterMode::Linear);
        jungu_front_texture.set_filter(FilterMode::Linear);
        jungu_back_texture.set_filter(FilterMode::Linear);

        let rain_drops = (0..MAX_RAIN_DROPS)
            .map(|index| {
                let seed = index as f32;
                RainDrop {
                    normalized_x: (seed * 0.618_034).fract(),
                    normalized_y: (seed * 0.381_966).fract(),
                    speed: 0.9 + (seed * 0.173).fract() * 0.7,
                    length: 14.0 + (seed * 0.291).fract() * 14.0,
                }
            })
            .collect();

        Self {
            house_texture,
            jungu_front_texture,
            jungu_back_texture,
            rain_drops,
        }
    }

    pub fn render(&self, game_state: &GameState, elapsed_total_seconds: f32) {
        let width = screen_width();
        let height = screen_height();
        let horizon_y = height * 0.68;

        self.draw_sky_and_ground(width, height, horizon_y, game_state.rain_intensity());

        if game_state.is_house_visible() {
            self.draw_house(width, horizon_y);
        }

        self.draw_jungu(game_state, width, horizon_y, elapsed_total_seconds);
        self.draw_rain(
            width,
            height,
            game_state.rain_intensity(),
            elapsed_total_seconds,
        );
        self.draw_hud(game_state, width, height);

        if game_state.screen_darkness() > 0.0 {
            draw_rectangle(
                0.0,
                0.0,
                width,
                height,
                Color::new(0.0, 0.0, 0.0, game_state.screen_darkness()),
            );
        }
    }

    fn draw_sky_and_ground(
        &self,
        width: f32,
        height: f32,
        horizon_y: f32,
        rain_intensity: f32,
    ) {
        let storm_darken = rain_intensity * 0.08;
        let sky_color = Color::new(
            0.09 - storm_darken * 0.5,
            0.12 - storm_darken * 0.5,
            0.20 - storm_darken * 0.6,
            1.0,
        );
        let lower_sky_color = Color::new(
            0.16 - storm_darken * 0.6,
            0.19 - storm_darken * 0.6,
            0.27 - storm_darken * 0.6,
            1.0,
        );
        let ground_color = Color::new(0.08, 0.09, 0.11, 1.0);
        let path_color = Color::new(0.14, 0.15, 0.17, 1.0);

        draw_rectangle(0.0, 0.0, width, horizon_y, sky_color);
        draw_rectangle(0.0, horizon_y * 0.62, width, horizon_y * 0.38, lower_sky_color);
        draw_rectangle(0.0, horizon_y, width, height - horizon_y, ground_color);
        draw_rectangle(0.0, horizon_y + 18.0, width, 44.0, path_color);
    }

    fn draw_house(&self, width: f32, horizon_y: f32) {
        let house_height = (screen_height() * 0.60).max(260.0);
        let aspect = self.house_texture.width() / self.house_texture.height().max(1.0);
        let house_width = house_height * aspect;
        let house_x = width * 0.50;
        let house_y = horizon_y - house_height + 42.0;

        draw_texture_ex(
            &self.house_texture,
            house_x,
            house_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(house_width, house_height)),
                ..Default::default()
            },
        );
    }

    fn draw_jungu(
        &self,
        game_state: &GameState,
        width: f32,
        horizon_y: f32,
        elapsed_total_seconds: f32,
    ) {
        let texture = match game_state.jungu_facing() {
            JunguFacing::Front => &self.jungu_front_texture,
            JunguFacing::Back => &self.jungu_back_texture,
        };

        let progress = game_state.jungu_approach_progress();
        let base_height = screen_height() * (0.28 - progress * 0.11);
        let aspect = texture.width() / texture.height().max(1.0);
        let jungu_width = base_height * aspect;

        let start_x = width * 0.24;
        let target_x = width * 0.635;
        let center_x = start_x + (target_x - start_x) * progress;

        let walking = game_state.opening_phase() == OpeningPhase::Cutscene
            && (game_state.narrator_line_index() == 0 || game_state.narrator_line_index() == 3);
        let walk_bob = if walking {
            (elapsed_total_seconds * 9.0).sin().abs() * 6.0
        } else {
            0.0
        };
        let knock_offset = if game_state.is_jungu_knocking() {
            (elapsed_total_seconds * 7.0).sin().max(0.0) * 5.0
        } else {
            0.0
        };

        let ground_anchor_y = horizon_y + 42.0 - progress * 24.0;
        let draw_x = center_x - jungu_width * 0.5;
        let draw_y = ground_anchor_y - base_height - walk_bob - knock_offset;

        draw_texture_ex(
            texture,
            draw_x,
            draw_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(jungu_width, base_height)),
                ..Default::default()
            },
        );
    }

    fn draw_rain(
        &self,
        width: f32,
        height: f32,
        rain_intensity: f32,
        elapsed_total_seconds: f32,
    ) {
        if rain_intensity <= 0.0 {
            return;
        }
        let active_drops = (MAX_RAIN_DROPS as f32 * rain_intensity) as usize;
        let drop_color = Color::new(0.72, 0.82, 0.96, 0.28 + rain_intensity * 0.30);
        let wind_drift = -4.0 - rain_intensity * 5.0;

        for drop in self.rain_drops.iter().take(active_drops) {
            let x = ((drop.normalized_x - elapsed_total_seconds * 0.09 * drop.speed)
                .rem_euclid(1.0))
                * width;
            let y = ((drop.normalized_y + elapsed_total_seconds * 0.85 * drop.speed)
                .rem_euclid(1.0))
                * height;
            let length = drop.length * (0.7 + rain_intensity * 0.6);

            draw_line(x, y, x + wind_drift, y + length, 1.5, drop_color);
        }
    }

    fn draw_hud(&self, game_state: &GameState, width: f32, height: f32) {
        if game_state.opening_phase() == OpeningPhase::EnteringHouse {
            return;
        }

        let box_margin_x = width * 0.08;
        let box_width = width - box_margin_x * 2.0;
        let box_height = 122.0;
        let box_y = height - box_height - 24.0;

        draw_rectangle(
            box_margin_x,
            box_y,
            box_width,
            box_height,
            Color::new(0.03, 0.04, 0.06, 0.78),
        );
        draw_rectangle_lines(
            box_margin_x,
            box_y,
            box_width,
            box_height,
            1.5,
            Color::new(0.55, 0.62, 0.72, 0.45),
        );

        if let Some(subtitle) = game_state.current_subtitle() {
            let font_size = 24.0;
            let max_text_width = box_width - 48.0;
            let wrapped_lines = wrap_text(subtitle, max_text_width, font_size);
            let line_height = 30.0;
            let total_text_height = wrapped_lines.len() as f32 * line_height;
            let start_y = box_y + (box_height - total_text_height) * 0.5 + 18.0;

            for (index, line) in wrapped_lines.iter().enumerate() {
                let text_width = measure_text(line, None, font_size as u16, 1.0).width;
                let text_x = box_margin_x + (box_width - text_width) * 0.5;
                let text_y = start_y + index as f32 * line_height;
                draw_text(line, text_x, text_y, font_size, WHITE);
            }
        } else if game_state.entry_prompt_visible() {
            let font_size = 30.0;
            let text_dimensions = measure_text(ENTRY_PROMPT_TEXT, None, font_size as u16, 1.0);
            let text_x = (width - text_dimensions.width) * 0.5;
            let text_y = box_y + box_height * 0.5 + 8.0;
            draw_text(ENTRY_PROMPT_TEXT, text_x, text_y, font_size, YELLOW);
        }

        let hint_font_size = 16.0;
        let hint_width = measure_text(SKIP_HINT_TEXT, None, hint_font_size as u16, 1.0).width;
        draw_text(
            SKIP_HINT_TEXT,
            (width - hint_width) * 0.5,
            height - 6.0,
            hint_font_size,
            Color::new(0.75, 0.78, 0.84, 0.75),
        );
    }
}

fn wrap_text(text: &str, max_width: f32, font_size: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in text.split_whitespace() {
        let candidate = if current_line.is_empty() {
            word.to_string()
        } else {
            format!("{current_line} {word}")
        };

        let candidate_width = measure_text(&candidate, None, font_size as u16, 1.0).width;
        if candidate_width > max_width && !current_line.is_empty() {
            lines.push(current_line);
            current_line = word.to_string();
        } else {
            current_line = candidate;
        }
    }

    if !current_line.is_empty() {
        lines.push(current_line);
    }

    lines
}
