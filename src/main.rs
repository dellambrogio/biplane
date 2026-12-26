mod ai;
mod audio;
mod game;
mod render;

use macroquad::prelude::*;

use ai::compute_ai_input;
use audio::RetroAudio;
use game::{Difficulty, GameMode, PlaneInput, SoundEvent, World};
use render::{AppScreen, render_frame};

const FIXED_DT: f32 = 1.0 / 60.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Triple Action: Biplanes".to_owned(),
        window_width: 1152,
        window_height: 648,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[derive(Default)]
struct PitchLatch {
    prev_up: bool,
    prev_down: bool,
    up_dir: f32,   // -1.0 = CCW, +1.0 = CW
    down_dir: f32, // -1.0 = CCW, +1.0 = CW
}

impl PitchLatch {
    fn compute(
        &mut self,
        plane_angle: f32,
        left: bool,
        right: bool,
        up: bool,
        down: bool,
    ) -> PlaneInput {
        let facing_right = plane_angle.cos() >= 0.0;

        // If left/right is also pressed, use direct heading steering
        if left || right {
            self.prev_up = up;
            self.prev_down = down;
            let dx = (right as i32 - left as i32) as f32;
            let dy = (down as i32 - up as i32) as f32;
            return PlaneInput {
                target_angle: Some(dy.atan2(dx)),
                ..Default::default()
            };
        }

        // Pure W/Up held: latch turn direction so holding W loops cleanly over the top!
        if up && !down {
            if !self.prev_up {
                // Facing right -> CCW (-1) pitches nose up & over to the left
                // Facing left  -> CW  (+1) pitches nose up & over to the right
                self.up_dir = if facing_right { -1.0 } else { 1.0 };
            }
            self.prev_up = true;
            self.prev_down = false;
            return PlaneInput {
                turn_left: self.up_dir < 0.0,
                turn_right: self.up_dir > 0.0,
                ..Default::default()
            };
        }

        // Pure S/Down held: latch turn direction so holding S loops cleanly underneath!
        if down && !up {
            if !self.prev_down {
                // Facing right -> CW  (+1) pitches nose down & back to the left
                // Facing left  -> CCW (-1) pitches nose down & back to the right
                self.down_dir = if facing_right { 1.0 } else { -1.0 };
            }
            self.prev_down = true;
            self.prev_up = false;
            return PlaneInput {
                turn_left: self.down_dir < 0.0,
                turn_right: self.down_dir > 0.0,
                ..Default::default()
            };
        }

        self.prev_up = false;
        self.prev_down = false;
        PlaneInput::default()
    }
}

fn read_p1_input(allow_arrows: bool, plane_angle: f32, latch: &mut PitchLatch) -> PlaneInput {
    let left = is_key_down(KeyCode::A) || (allow_arrows && is_key_down(KeyCode::Left));
    let right = is_key_down(KeyCode::D) || (allow_arrows && is_key_down(KeyCode::Right));
    let up = is_key_down(KeyCode::W) || (allow_arrows && is_key_down(KeyCode::Up));
    let down = is_key_down(KeyCode::S) || (allow_arrows && is_key_down(KeyCode::Down));
    let mut input = latch.compute(plane_angle, left, right, up, down);
    input.fire = is_key_down(KeyCode::Space)
        || is_key_down(KeyCode::F)
        || is_key_down(KeyCode::Semicolon)
        || is_key_down(KeyCode::LeftShift)
        || (allow_arrows && is_key_down(KeyCode::Enter));
    input
}

fn read_p2_input(plane_angle: f32, latch: &mut PitchLatch) -> PlaneInput {
    let left = is_key_down(KeyCode::Left);
    let right = is_key_down(KeyCode::Right);
    let up = is_key_down(KeyCode::Up);
    let down = is_key_down(KeyCode::Down);
    let mut input = latch.compute(plane_angle, left, right, up, down);
    input.fire = is_key_down(KeyCode::Enter)
        || is_key_down(KeyCode::RightShift)
        || is_key_down(KeyCode::Slash);
    input
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut world = World::new();
    let mut audio = RetroAudio::new().await;
    let mut screen = AppScreen::Title;
    let mut mode = GameMode::OnePlayer;
    let mut difficulty = Difficulty::Normal;
    let mut pause_sel: usize = 0;    // 0=Resume, 1=Restart, 2=Quit to Menu
    let mut gameover_sel: usize = 0; // 0=Play Again, 1=Menu
    let mut accumulator = 0.0f32;
    let mut p1_latch = PitchLatch::default();
    let mut p2_latch = PitchLatch::default();

    loop {
        let frame_dt = get_frame_time().min(0.05);

        // Global mute toggle
        if is_key_pressed(KeyCode::M) {
            audio.muted = !audio.muted;
        }
        audio.set_drone(screen == AppScreen::Playing);

        match screen {
            AppScreen::Title => {
                if is_key_pressed(KeyCode::Key0) {
                    mode = GameMode::Practice;
                    audio.play(SoundEvent::MenuMove);
                }
                if is_key_pressed(KeyCode::Key1) {
                    mode = GameMode::OnePlayer;
                    audio.play(SoundEvent::MenuMove);
                }
                if is_key_pressed(KeyCode::Key2) {
                    mode = GameMode::TwoPlayer;
                    audio.play(SoundEvent::MenuMove);
                }
                if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    mode = match mode {
                        GameMode::Practice => GameMode::TwoPlayer,
                        GameMode::OnePlayer => GameMode::Practice,
                        GameMode::TwoPlayer => GameMode::OnePlayer,
                    };
                    audio.play(SoundEvent::MenuMove);
                }
                if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    mode = match mode {
                        GameMode::Practice => GameMode::OnePlayer,
                        GameMode::OnePlayer => GameMode::TwoPlayer,
                        GameMode::TwoPlayer => GameMode::Practice,
                    };
                    audio.play(SoundEvent::MenuMove);
                }
                if is_key_pressed(KeyCode::D)
                    || is_key_pressed(KeyCode::Left)
                    || is_key_pressed(KeyCode::Right)
                {
                    difficulty = difficulty.next();
                    audio.play(SoundEvent::MenuMove);
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    world.reset_match();
                    screen = AppScreen::Playing;
                    accumulator = 0.0;
                    audio.play(SoundEvent::MenuMove);
                }

                // Live AI-vs-AI attract-mode dogfight in the background!
                accumulator += frame_dt;
                while accumulator >= FIXED_DT {
                    let ai0 = compute_ai_input(&world, 0, Difficulty::Normal);
                    let ai1 = compute_ai_input(&world, 1, Difficulty::Normal);
                    world.step(FIXED_DT, [ai0, ai1]);
                    // Keep attract mode running endlessly without declaring a winner
                    if world.winner.is_some()
                        || world.planes[0].score >= 12
                        || world.planes[1].score >= 12
                    {
                        world.planes[0].score = 0;
                        world.planes[1].score = 0;
                        world.winner = None;
                        world.win_delay = 0.0;
                    }
                    // Swallow sound events on title screen
                    let _ = world.take_events();
                    accumulator -= FIXED_DT;
                }
            }
            AppScreen::Playing => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    pause_sel = 0;
                    screen = AppScreen::Paused;
                    audio.play(SoundEvent::MenuMove);
                } else if is_key_pressed(KeyCode::R) {
                    world.reset_match();
                    accumulator = 0.0;
                    audio.play(SoundEvent::MenuMove);
                } else {
                    accumulator += frame_dt;
                    while accumulator >= FIXED_DT {
                        let p1 = read_p1_input(
                            mode != GameMode::TwoPlayer,
                            world.planes[0].angle,
                            &mut p1_latch,
                        );
                        match mode {
                            GameMode::Practice => world.step_practice(FIXED_DT, p1),
                            GameMode::OnePlayer => {
                                let p2 = compute_ai_input(&world, 1, difficulty);
                                world.step(FIXED_DT, [p1, p2]);
                            }
                            GameMode::TwoPlayer => {
                                let p2 = read_p2_input(world.planes[1].angle, &mut p2_latch);
                                world.step(FIXED_DT, [p1, p2]);
                            }
                        }
                        for ev in world.take_events() {
                            audio.play(ev);
                        }
                        if world.winner.is_some() {
                            gameover_sel = 0;
                            screen = AppScreen::GameOver;
                            break;
                        }
                        accumulator -= FIXED_DT;
                    }
                }
            }
            AppScreen::Paused => {
                if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    pause_sel = (pause_sel + 2) % 3;
                    audio.play(SoundEvent::MenuMove);
                } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    pause_sel = (pause_sel + 1) % 3;
                    audio.play(SoundEvent::MenuMove);
                } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    match pause_sel {
                        0 => screen = AppScreen::Playing,
                        1 => {
                            world.reset_match();
                            screen = AppScreen::Playing;
                        }
                        _ => {
                            world.reset_match();
                            screen = AppScreen::Title;
                        }
                    }
                    accumulator = 0.0;
                    audio.play(SoundEvent::MenuMove);
                } else if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    screen = AppScreen::Playing;
                    accumulator = 0.0;
                    audio.play(SoundEvent::MenuMove);
                } else if is_key_pressed(KeyCode::R) {
                    world.reset_match();
                    screen = AppScreen::Playing;
                    accumulator = 0.0;
                    audio.play(SoundEvent::MenuMove);
                } else if is_key_pressed(KeyCode::Q) {
                    world.reset_match();
                    screen = AppScreen::Title;
                    accumulator = 0.0;
                    audio.play(SoundEvent::MenuMove);
                }
            }
            AppScreen::GameOver => {
                world.tick_attract(frame_dt);
                if is_key_pressed(KeyCode::Up)
                    || is_key_pressed(KeyCode::Down)
                    || is_key_pressed(KeyCode::Left)
                    || is_key_pressed(KeyCode::Right)
                    || is_key_pressed(KeyCode::W)
                    || is_key_pressed(KeyCode::S)
                {
                    gameover_sel = 1 - gameover_sel;
                    audio.play(SoundEvent::MenuMove);
                } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    world.reset_match();
                    screen = if gameover_sel == 0 {
                        AppScreen::Playing
                    } else {
                        AppScreen::Title
                    };
                    accumulator = 0.0;
                    audio.play(SoundEvent::MenuMove);
                } else if is_key_pressed(KeyCode::R) {
                    world.reset_match();
                    screen = AppScreen::Playing;
                    accumulator = 0.0;
                    audio.play(SoundEvent::MenuMove);
                } else if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Q) {
                    world.reset_match();
                    screen = AppScreen::Title;
                    accumulator = 0.0;
                    audio.play(SoundEvent::MenuMove);
                }
            }
        }

        render_frame(
            &world,
            screen,
            mode,
            difficulty,
            audio.muted,
            pause_sel,
            gameover_sel,
        );
        next_frame().await;
    }
}
