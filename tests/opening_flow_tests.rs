use haunted_house::config::NARRATOR_LINES;
use haunted_house::cutscene::CutsceneState;
use haunted_house::game_state::{
    GameState, JunguFacing, OpeningPhase, PlayerCommand,
};

#[test]
fn initial_phase_is_cutscene_with_first_narrator_line() {
    let game_state = GameState::new();

    assert_eq!(game_state.opening_phase(), OpeningPhase::Cutscene);
    assert_eq!(game_state.narrator_line_index(), 0);
    assert_eq!(
        game_state.current_subtitle(),
        Some("Jungu was on the way back from work to his house, he had to walk back to his house.")
    );
    assert!(!game_state.entry_prompt_visible());
    assert!(!game_state.jungu_reached_threshold());
    assert_eq!(game_state.rain_intensity(), 0.0);
    assert_eq!(game_state.jungu_facing(), JunguFacing::Front);
}

#[test]
fn narrator_lines_match_story_document_in_exact_order() {
    let expected_lines = [
        "Jungu was on the way back from work to his house, he had to walk back to his house.",
        "That's when the rain started pouring down.",
        "\"He had forgotten his umbrella\"",
        "He looked around saw a house nearby which was in the middle of a deserted area. Jungu ran there to the house to take shelter from the rain.",
        "Then the rain became more heavy and he was being almost drenched, jungu knocks on the door and shouts : \"Is someone there.......... ?\", no replies.",
        "Jungu tries to open the door and he realises the door was not locked.",
    ];

    assert_eq!(NARRATOR_LINES, expected_lines);
}

#[test]
fn cutscene_advances_automatically_when_line_duration_elapses() {
    let mut cutscene = CutsceneState::new();
    let first_line_duration = cutscene.current_line_duration_seconds();

    cutscene.update(first_line_duration * 0.5);
    assert_eq!(cutscene.narrator_line_index(), 0);
    assert!(cutscene.elapsed_in_line_seconds() > 0.0);

    cutscene.update(first_line_duration * 0.5 + 0.01);
    assert_eq!(cutscene.narrator_line_index(), 1);
    assert_eq!(cutscene.elapsed_in_line_seconds(), 0.0);
}

#[test]
fn manual_advance_steps_through_all_lines_and_transitions_to_prompting_entry() {
    let mut game_state = GameState::new();

    for expected_index in 0..NARRATOR_LINES.len() {
        assert_eq!(game_state.opening_phase(), OpeningPhase::Cutscene);
        assert_eq!(game_state.narrator_line_index(), expected_index);
        assert_eq!(
            game_state.current_subtitle(),
            Some(NARRATOR_LINES[expected_index])
        );
        game_state.handle_command(PlayerCommand::AdvanceOrConfirm);
    }

    assert_eq!(game_state.opening_phase(), OpeningPhase::PromptingEntry);
    assert!(game_state.jungu_reached_threshold());
    assert!(game_state.entry_prompt_visible());
    assert_eq!(game_state.jungu_facing(), JunguFacing::Back);
    assert_eq!(game_state.rain_intensity(), 1.0);
    assert_eq!(game_state.current_subtitle(), None);
}

#[test]
fn skip_cutscene_jumps_directly_to_prompting_entry() {
    let mut game_state = GameState::new();

    game_state.handle_command(PlayerCommand::SkipCutscene);

    assert_eq!(game_state.opening_phase(), OpeningPhase::PromptingEntry);
    assert!(game_state.jungu_reached_threshold());
    assert!(game_state.entry_prompt_visible());
    assert_eq!(game_state.jungu_facing(), JunguFacing::Back);
    assert_eq!(game_state.rain_intensity(), 1.0);
}

#[test]
fn confirming_in_prompting_entry_transitions_to_entering_house_and_darkens_screen() {
    let mut game_state = GameState::new();
    game_state.handle_command(PlayerCommand::SkipCutscene);

    assert_eq!(game_state.screen_darkness(), 0.0);

    game_state.handle_command(PlayerCommand::AdvanceOrConfirm);

    assert_eq!(game_state.opening_phase(), OpeningPhase::EnteringHouse);
    assert!(!game_state.entry_prompt_visible());

    game_state.update(0.5);
    assert!(game_state.screen_darkness() > 0.0);
    assert!(game_state.screen_darkness() < 1.0);

    game_state.update(5.0);
    assert_eq!(game_state.screen_darkness(), 1.0);
}

#[test]
fn skip_command_is_ignored_after_cutscene_ends() {
    let mut game_state = GameState::new();
    game_state.handle_command(PlayerCommand::SkipCutscene);
    game_state.handle_command(PlayerCommand::SkipCutscene);

    assert_eq!(game_state.opening_phase(), OpeningPhase::PromptingEntry);

    game_state.handle_command(PlayerCommand::AdvanceOrConfirm);
    game_state.handle_command(PlayerCommand::SkipCutscene);

    assert_eq!(game_state.opening_phase(), OpeningPhase::EnteringHouse);
}

#[test]
fn jungu_facing_and_rain_intensity_follow_opening_beats() {
    let mut game_state = GameState::new();

    assert_eq!(game_state.jungu_facing(), JunguFacing::Front);
    assert_eq!(game_state.rain_intensity(), 0.0);

    game_state.handle_command(PlayerCommand::AdvanceOrConfirm);
    assert_eq!(game_state.jungu_facing(), JunguFacing::Front);
    assert!(game_state.rain_intensity() > 0.0);
    assert!(game_state.rain_intensity() < 1.0);

    game_state.handle_command(PlayerCommand::AdvanceOrConfirm);
    assert_eq!(game_state.jungu_facing(), JunguFacing::Front);

    game_state.handle_command(PlayerCommand::AdvanceOrConfirm);
    assert_eq!(game_state.jungu_facing(), JunguFacing::Back);
    assert!(game_state.jungu_approach_progress() > 0.0);

    game_state.handle_command(PlayerCommand::AdvanceOrConfirm);
    assert_eq!(game_state.jungu_facing(), JunguFacing::Back);
    assert_eq!(game_state.rain_intensity(), 1.0);

    game_state.handle_command(PlayerCommand::AdvanceOrConfirm);
    assert_eq!(game_state.jungu_facing(), JunguFacing::Back);
    assert_eq!(game_state.rain_intensity(), 1.0);
}
