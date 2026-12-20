### Game Definition (Vertical Slice)

* **Title:** Haunted House
* **Genre:** 2D Narrative Horror
* **Point of View (POV):** 2D side-view / third-person perspective watching Jungu walk through the rain, spot the house in the deserted area, and run up to the front threshold.
* **Tech Stack:** Pure Rust (no code comments, strict TDD, YAGNI).
* **Current Goal:** Build only the **opening slice**—from game launch, through the narrated cutscene, up to the moment the player is prompted to enter the house and confirms entry.

---

### Player Experience & State Flow

1. **Opening Cutscene (`Cutscene`)**
* Jungu walks home from work in a deserted area.
* Rain begins pouring down; the narrator delivers the exact lines in order:
1. *"Jungu was on the way back from work to his house, he had to walk back to his house."*
2. *"That's when the rain started pouring down."*
3. *"He had forgotten his umbrella"*
4. *"He looked around saw a house nearby which was in the middle of a deserted area. Jungu ran there to the house to take shelter from the rain."*


* Player can either let the lines play out on timers, advance line-by-line, or skip to the end of the cutscene.


2. **Threshold Prompt (`PromptingEntry`)**
* Jungu is standing outside the deserted house in the rain.
* An on-screen prompt asks the player to enter the house.
* Nothing inside the house is loaded or built yet—this is just the interactive gate.


3. **Transition (`EnteringHouse`)**
* Player confirms the prompt to enter.
* This marks the **end boundary** of the current milestone and the clean handoff point for the future interior gameplay.



---

### Scope Boundaries (YAGNI)

* **In Scope:** Opening cutscene narration, rain atmosphere state, phase transitions (`Cutscene` → `PromptingEntry` → `EnteringHouse`), input mapping for advance/skip/enter, and TDD coverage of the full flow.
* **Out of Scope (for now):** Interior rooms, player movement after entering, monsters/AI, inventory, health/sanity, audio engine, menus, and save systems.

---

### Architecture & File Structure

```text
haunted_house/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── config.rs
│   ├── game_state.rs
│   ├── cutscene.rs
│   ├── input.rs
│   └── renderer.rs
└── tests/
    └── opening_flow_tests.rs

```

| Module | Role | Responsibility |
| --- | --- | --- |
| `src/main.rs` | Entry Point | Boots the application and starts the main loop. |
| `src/app.rs` | Orchestrator | Runs fixed-timestep updates, routes player commands into state, and sends read-only state to the renderer. |
| `src/config.rs` | Configuration | Holds constants for narrator line durations, rain intensity, viewport dimensions, and prompt text. |
| `src/game_state.rs` | Domain State | Owns the current `OpeningPhase`, whether Jungu has reached the threshold, and transition rules. |
| `src/cutscene.rs` | Narration Engine | Holds the ordered narrator lines, elapsed line time, advancement, skip logic, and completion flag. |
| `src/input.rs` | Input Adapter | Translates raw key presses into domain commands (`AdvanceOrConfirm`, `SkipCutscene`). |
| `src/renderer.rs` | View | Reads immutable state to display the 2D side-view scene, rain, Jungu, narrator subtitles, and entry prompt. |
| `tests/opening_flow_tests.rs` | TDD Suite | Tests the entire opening sequence headlessly before any rendering code is wired up. |

---

### Clean Code & TDD Workflow

* **Descriptive Naming:** Every variable, function, and type must state its exact purpose without abbreviations (e.g., `narrator_line_index`, `elapsed_in_line_seconds`, `entry_prompt_visible`, `jungu_reached_threshold`).
* **Zero Comments:** Code must be self-documenting through structure, naming, and test names.
* **Strict Separation:** `game_state.rs` and `cutscene.rs` never depend on `renderer.rs` or window/input libraries, keeping the core simulation pure and testable.
* **TDD Cycle:**
1. Write a failing test in `tests/opening_flow_tests.rs` for one behavior (e.g., initial phase is `Cutscene`, lines advance in exact order, final line unlocks `PromptingEntry`, confirming in `PromptingEntry` transitions to `EnteringHouse`).
2. Write the minimal Rust code to make that test pass.
3. Refactor for clarity while keeping all tests green.