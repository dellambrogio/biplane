use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::game::{Balloon, Cloud, Difficulty, GROUND_Y, GameMode, Plane, WORLD_H, WORLD_W, World};

// Exact palette matched to the original Intellivision Triple Action: Biplanes screenshot
const COL_BORDER_ORANGE: Color = Color::from_rgba(248, 138, 0, 255);
const COL_SKY_PERIWINKLE: Color = Color::from_rgba(154, 162, 255, 255);
const COL_CLOUD_WHITE: Color = Color::from_rgba(249, 250, 248, 255);
const COL_TOWER_BLACK: Color = Color::from_rgba(12, 12, 14, 255);
const COL_PLANE_GREEN: Color = Color::from_rgba(0, 184, 24, 255);
const COL_PLANE_RED: Color = Color::from_rgba(232, 20, 12, 255);
const COL_BALLOON_ORANGE: Color = Color::from_rgba(255, 142, 0, 255);
const COL_WHITE: Color = Color::from_rgba(250, 250, 250, 255);
const COL_BLACK: Color = Color::from_rgba(14, 14, 18, 255);

// Fine crisp retro pixel step (much cleaner than chunky 3.0 blocks!)
const PX: f32 = 1.5;

#[derive(Clone, Copy)]
pub struct Viewport {
    pub ox: f32,
    pub oy: f32,
    pub scale: f32,
}

impl Viewport {
    pub fn compute() -> Self {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / WORLD_W).min(sh / WORLD_H).max(0.5);
        let ox = (sw - WORLD_W * scale) * 0.5;
        let oy = (sh - WORLD_H * scale) * 0.5;
        Self { ox, oy, scale }
    }

    #[inline]
    fn x(&self, wx: f32) -> f32 {
        self.ox + wx * self.scale
    }
    #[inline]
    fn y(&self, wy: f32) -> f32 {
        self.oy + wy * self.scale
    }
    #[inline]
    fn s(&self, v: f32) -> f32 {
        v * self.scale
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppScreen {
    Title,
    Playing,
    Paused,
    GameOver,
}

#[inline]
fn snap(v: f32) -> f32 {
    (v / PX).floor() * PX
}

#[inline]
fn r(vp: Viewport, x: f32, y: f32, w: f32, h: f32, col: Color) {
    draw_rectangle(vp.x(snap(x)), vp.y(snap(y)), vp.s(w), vp.s(h), col);
}

#[inline]
fn px(vp: Viewport, x: f32, y: f32, w: f32, h: f32, col: Color) {
    let sx = snap(x);
    let sy = snap(y);
    let sw = (w / PX).round().max(1.0) * PX;
    let sh = (h / PX).round().max(1.0) * PX;
    draw_rectangle(vp.x(sx), vp.y(sy), vp.s(sw), vp.s(sh), col);
}

pub fn render_frame(
    world: &World,
    screen: AppScreen,
    mode: GameMode,
    difficulty: Difficulty,
    muted: bool,
    pause_sel: usize,
    gameover_sel: usize,
) {
    // Classic bright orange outer border filling the whole frame
    clear_background(COL_BORDER_ORANGE);

    let vp = Viewport::compute();

    // Playfield bounds inside the orange border
    // (slightly thicker left edge just like the original Intellivision screen!)
    let sky_x = 12.0;
    let sky_y = 14.0;
    let sky_w = WORLD_W - sky_x - 6.0;
    let sky_h = GROUND_Y - sky_y;

    // Flat calm periwinkle/lavender sky
    draw_rectangle(vp.x(sky_x), vp.y(sky_y), vp.s(sky_w), vp.s(sky_h), COL_SKY_PERIWINKLE);

    // Background clouds (behind planes)
    for c in &world.clouds {
        if !c.foreground {
            draw_cloud(vp, c);
        }
    }

    // Minimalist black silhouette control tower resting right on the orange ground
    draw_control_tower(vp, world);

    // Solid orange teardrop hot air balloon + detached basket
    if world.balloon.active {
        draw_balloon(vp, &world.balloon);
    }

    // Crisp bright white square bullets (identical for both planes like the original!)
    for b in &world.bullets {
        px(vp, b.x - 1.5, b.y - 1.5, 3.0, 3.0, COL_WHITE);
    }

    // Crisp small solid-color biplanes (drawn behind foreground clouds for real cover!)
    for p in &world.planes {
        if p.alive {
            draw_plane(vp, p, world.time);
        }
    }

    // Brief solid square flash on mid-air plane-to-plane collision
    for f in &world.flashes {
        let col = Color::from_rgba(f.color[0], f.color[1], f.color[2], 255);
        px(vp, f.x - 5.0, f.y - 5.0, 10.0, 10.0, col);
    }

    // Iconic expanding ring/crosshair of pixel dots in the destroyed object's color
    for ring in &world.rings {
        let col = Color::from_rgba(ring.color[0], ring.color[1], ring.color[2], 255);
        for k in 0..8 {
            let a = (k as f32) * (TAU / 8.0);
            let rx = ring.x + a.cos() * ring.radius;
            let ry = ring.y + a.sin() * ring.radius;
            px(vp, rx - 1.5, ry - 1.5, 3.0, 3.0, col);
        }
    }

    // Foreground fluffy white clouds (hide planes flying through them!)
    for c in &world.clouds {
        if c.foreground {
            draw_cloud(vp, c);
        }
    }

    // Re-draw clean orange border around sky so wrapped sprites/clouds clip cleanly
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, vp.x(sky_x), sh, COL_BORDER_ORANGE);
    draw_rectangle(vp.x(sky_x + sky_w), 0.0, sw - vp.x(sky_x + sky_w), sh, COL_BORDER_ORANGE);
    draw_rectangle(0.0, 0.0, sw, vp.y(sky_y), COL_BORDER_ORANGE);
    draw_rectangle(0.0, vp.y(GROUND_Y), sw, sh - vp.y(GROUND_Y), COL_BORDER_ORANGE);

    // Authentic crisp white scores in top-left and top-right sky corners!
    draw_hud(vp, world, mode, muted);

    // Overlays
    match screen {
        AppScreen::Title => draw_title_overlay(vp, mode, difficulty, muted, world.time),
        AppScreen::Paused => draw_pause_overlay(vp, muted, pause_sel),
        AppScreen::GameOver => draw_gameover_overlay(vp, gameover_sel),
        AppScreen::Playing => {}
    }
}

fn draw_cloud(vp: Viewport, c: &Cloud) {
    // Classic smooth-stepped oval white Intellivision cloud (like the screenshot!)
    let cx = snap(c.x);
    let cy = snap(c.y);
    let rx = c.w * 0.52;
    let ry = c.h * 0.58;
    let steps = (ry / PX).ceil() as i32;

    for row in -steps..=steps {
        let y_off = row as f32 * PX;
        let t = (y_off / ry).clamp(-1.0, 1.0);
        let base_half_w = rx * (1.0 - t * t).sqrt();
        // Gentle scalloped top lobe bump just like the original cloud sprite
        let lump = if row < -steps / 3 {
            ((y_off.abs() * 0.2).cos().abs()) * 3.0
        } else {
            0.0
        };
        let hw = ((base_half_w + lump) / PX).round() * PX;
        if hw > PX {
            r(vp, cx - hw, cy + y_off, hw * 2.0, PX + 0.1, COL_CLOUD_WHITE);
        }
    }
}

fn draw_control_tower(vp: Viewport, world: &World) {
    // Minimalist black open-frame control tower matching the screenshot
    let cx = snap(world.tower_base.x + world.tower_base.w * 0.5);
    let ground = GROUND_Y;
    let leg_h = 34.0;
    let leg_top = ground - leg_h;
    let leg_sep = 11.0;

    // Two vertical black legs
    px(vp, cx - leg_sep * 0.5 - 1.5, leg_top, 3.0, leg_h, COL_TOWER_BLACK);
    px(vp, cx + leg_sep * 0.5 - 1.5, leg_top, 3.0, leg_h, COL_TOWER_BLACK);
    // Horizontal cross-brace midway up legs
    px(vp, cx - leg_sep * 0.5, ground - 16.0, leg_sep, 2.5, COL_TOWER_BLACK);
    // Upper floor of leg frame
    px(vp, cx - leg_sep * 0.5 - 1.5, leg_top, leg_sep + 3.0, 3.0, COL_TOWER_BLACK);

    // Narrow neck under observation cab
    px(vp, cx - 5.0, leg_top - 4.5, 10.0, 4.5, COL_TOWER_BLACK);

    // Hollow observation cab (sky shows right through!)
    let cab_bottom = leg_top - 4.5;
    let cab_top = cab_bottom - 10.5;
    px(vp, cx - 9.0, cab_bottom - 2.5, 18.0, 2.5, COL_TOWER_BLACK); // cab floor
    px(vp, cx - 9.0, cab_top, 2.5, 10.5, COL_TOWER_BLACK); // left wall
    px(vp, cx + 6.5, cab_top, 2.5, 10.5, COL_TOWER_BLACK); // right wall

    // Wide flat overhanging roof bar
    px(vp, cx - 12.0, cab_top - 2.5, 24.0, 3.0, COL_TOWER_BLACK);
}

fn draw_balloon(vp: Viewport, b: &Balloon) {
    // Simple bright solid orange teardrop balloon + detached small square basket!
    let cx = snap(b.x);
    let cy = snap(b.y - 6.0);

    // Rounded orange bulb (stepped crisp pixels)
    let rows = [
        (-10.5, 4.5),
        (-9.0, 7.5),
        (-7.5, 9.0),
        (-6.0, 10.5),
        (-4.5, 10.5),
        (-3.0, 10.5),
        (-1.5, 9.0),
        (0.0, 7.5),
        (1.5, 6.0),
        (3.0, 4.5),
    ];
    for (dy, hw) in rows {
        r(vp, cx - hw, cy + dy, hw * 2.0, PX + 0.1, COL_BALLOON_ORANGE);
    }

    // Small detached orange/brown square basket right below the bulb
    px(vp, cx - 3.0, cy + 8.5, 6.0, 5.0, COL_BALLOON_ORANGE);
}

fn draw_plane(vp: Viewport, p: &Plane, _time: f32) {
    // Original Triple Action: Biplanes — Red (left, P1) vs Green (right, P2/AI)
    // Keep solid with zero flicker during respawn or stall.
    let draw_col = if p.id == 0 { COL_PLANE_RED } else { COL_PLANE_GREEN };

    // Quantize to authentic 16 directions
    let step = TAU / 16.0;
    let q_angle = (p.angle / step).round() * step;
    let ca = q_angle.cos();
    let sa = q_angle.sin();
    let flip = if ca >= -0.05 { 1.0 } else { -1.0 };

    let d = |lx: f32, ly: f32| {
        let ry = ly * flip;
        let wx = p.x + lx * ca - ry * sa;
        let wy = p.y + lx * sa + ry * ca;
        r(vp, wx, wy, PX + 0.2, PX + 0.2, draw_col);
    };

    // Sleek classic horizontal biplane silhouette (matches the screenshot!)
    // Main fuselage line
    for lx in [-10.5, -9.0, -7.5, -6.0, -4.5, -3.0, -1.5, 0.0, 1.5, 3.0, 4.5, 6.0, 7.5, 9.0] {
        d(lx, 0.0);
    }
    // Lower slightly thicker fuselage under nose/body
    for lx in [-6.0, -4.5, -3.0, -1.5, 0.0, 1.5, 3.0, 4.5, 6.0] {
        d(lx, 1.5);
    }
    // Tail fin (tiny clean notch)
    d(-10.5, -1.5);
    d(-9.0, -1.5);

    // Compact upper wing bar hovering cleanly above fuselage
    for lx in [-3.0, -1.5, 0.0, 1.5, 3.0] {
        d(lx, -4.5);
    }
    for lx in [-1.5, 0.0, 1.5] {
        d(lx, -3.0);
    }

    // Tiny lower wheel/wing bump
    d(0.0, 3.0);
    d(1.5, 3.0);

    // Steady nose/prop tip (no rapid 1-pixel flicker)
    d(10.5, 0.0);

    // Muzzle flash
    if p.muzzle_flash > 0.0 {
        let wx = p.x + 13.0 * ca;
        let wy = p.y + 13.0 * sa;
        r(vp, wx, wy, 2.5, 2.5, COL_WHITE);
    }
}

fn draw_hud(vp: Viewport, world: &World, mode: GameMode, muted: bool) {
    // Authentic white score numbers directly in top-left and top-right sky corners
    let p1_txt = format!("{}", world.planes[0].score);
    draw_bmp_centered(vp, &p1_txt, 46.0, 22.0, 2.3, COL_WHITE, None);

    if mode != GameMode::Practice {
        let p2_txt = format!("{}", world.planes[1].score);
        draw_bmp_centered(vp, &p2_txt, WORLD_W - 42.0, 22.0, 2.3, COL_WHITE, None);
    }

    if muted {
        draw_bmp_centered(vp, "MUTE", WORLD_W * 0.5, 4.0, 1.0, COL_BLACK, None);
    }
}

fn draw_title_overlay(
    vp: Viewport,
    mode: GameMode,
    difficulty: Difficulty,
    muted: bool,
    time: f32,
) {
    // Clean minimal card matching the orange & periwinkle aesthetic
    r(vp, 92.0, 46.0, 296.0, 154.0, COL_BLACK);
    draw_rectangle_lines(
        vp.x(92.0),
        vp.y(46.0),
        vp.s(296.0),
        vp.s(154.0),
        vp.s(2.5),
        COL_BORDER_ORANGE,
    );

    draw_bmp_centered(vp, "TRIPLE ACTION", WORLD_W * 0.5, 58.0, 1.5, COL_BORDER_ORANGE, None);
    draw_bmp_centered(vp, "BIPLANES", WORLD_W * 0.5, 75.0, 3.2, COL_WHITE, Some(COL_PLANE_RED));

    let m0 = if mode == GameMode::Practice {
        "> 0: PRACTICE <"
    } else {
        "  0: PRACTICE  "
    };
    let m1 = if mode == GameMode::OnePlayer {
        "> 1: 1P VS AI <"
    } else {
        "  1: 1P VS AI  "
    };
    let m2 = if mode == GameMode::TwoPlayer {
        "> 2: 2P LOCAL <"
    } else {
        "  2: 2P LOCAL  "
    };
    draw_bmp_centered(
        vp,
        m0,
        WORLD_W * 0.5,
        102.0,
        1.25,
        if mode == GameMode::Practice { COL_BORDER_ORANGE } else { COL_WHITE },
        None,
    );
    draw_bmp_centered(
        vp,
        m1,
        WORLD_W * 0.5,
        114.0,
        1.25,
        if mode == GameMode::OnePlayer { COL_PLANE_RED } else { COL_WHITE },
        None,
    );
    draw_bmp_centered(
        vp,
        m2,
        WORLD_W * 0.5,
        126.0,
        1.25,
        if mode == GameMode::TwoPlayer { COL_PLANE_GREEN } else { COL_WHITE },
        None,
    );
    draw_bmp_centered(
        vp,
        &format!("D: AI {}", difficulty.label()),
        WORLD_W * 0.5,
        139.0,
        1.15,
        COL_BORDER_ORANGE,
        None,
    );

    if ((time * 2.5).sin()) > -0.2 {
        draw_bmp_centered(vp, "PRESS ENTER OR SPACE", WORLD_W * 0.5, 155.0, 1.3, COL_WHITE, None);
    }

    draw_bmp_centered(vp, "P1 RED: WASD  SPACE/F/; FIRE", WORLD_W * 0.5, 170.0, 0.96, COL_PLANE_RED, None);
    draw_bmp_centered(vp, "P2 GRN: ARROWS  ENTER FIRE", WORLD_W * 0.5, 180.0, 0.96, COL_PLANE_GREEN, None);
    let snd = if muted { "OFF" } else { "ON" };
    draw_bmp_centered(
        vp,
        &format!("P PAUSE  R RESET  M SOUND {}", snd),
        WORLD_W * 0.5,
        190.0,
        0.95,
        COL_WHITE,
        None,
    );
}

fn draw_pause_overlay(vp: Viewport, muted: bool, selected: usize) {
    r(vp, 140.0, 82.0, 200.0, 96.0, COL_BLACK);
    draw_rectangle_lines(
        vp.x(140.0),
        vp.y(82.0),
        vp.s(200.0),
        vp.s(96.0),
        vp.s(2.5),
        COL_BORDER_ORANGE,
    );

    draw_bmp_centered(vp, "PAUSED", WORLD_W * 0.5, 94.0, 2.2, COL_WHITE, None);

    let items = ["RESUME", "RESTART", "QUIT TO MENU"];
    for (idx, label) in items.iter().enumerate() {
        let is_sel = idx == selected;
        let text = if is_sel {
            format!("> {} <", label)
        } else {
            format!("  {}  ", label)
        };
        let col = if is_sel {
            match idx {
                0 => COL_PLANE_GREEN,
                1 => COL_BORDER_ORANGE,
                _ => COL_PLANE_RED,
            }
        } else {
            COL_WHITE
        };
        draw_bmp_centered(vp, &text, WORLD_W * 0.5, 118.0 + idx as f32 * 13.0, 1.2, col, None);
    }

    draw_bmp_centered(
        vp,
        &format!("M: SOUND {}", if muted { "OFF" } else { "ON" }),
        WORLD_W * 0.5,
        162.0,
        0.95,
        COL_WHITE,
        None,
    );
}

fn draw_gameover_overlay(vp: Viewport, selected: usize) {
    // Authentic original Intellivision Game Over: clean white text right across the sky!
    draw_bmp_centered(vp, "GAME OVER", WORLD_W * 0.5, 112.0, 3.4, COL_WHITE, None);

    let play_txt = if selected == 0 { "> PLAY AGAIN <" } else { "  PLAY AGAIN  " };
    let menu_txt = if selected == 1 { "> MENU <" } else { "  MENU  " };
    draw_bmp_centered(
        vp,
        play_txt,
        WORLD_W * 0.5,
        150.0,
        1.25,
        if selected == 0 { COL_PLANE_GREEN } else { COL_WHITE },
        Some(COL_BLACK),
    );
    draw_bmp_centered(
        vp,
        menu_txt,
        WORLD_W * 0.5,
        165.0,
        1.25,
        if selected == 1 { COL_BORDER_ORANGE } else { COL_WHITE },
        Some(COL_BLACK),
    );
}

// ---------------------------------------------------------------------------
// Crisp 5x7 retro bitmap font
// ---------------------------------------------------------------------------

fn draw_bmp_centered(
    vp: Viewport,
    text: &str,
    center_wx: f32,
    top_wy: f32,
    pix: f32,
    col: Color,
    shadow: Option<Color>,
) {
    let chars: Vec<char> = text.to_ascii_uppercase().chars().collect();
    if chars.is_empty() {
        return;
    }
    let char_w = 6.0 * pix;
    let total_w = chars.len() as f32 * char_w - pix;
    let start_x = center_wx - total_w * 0.5;

    for (i, ch) in chars.iter().enumerate() {
        let gx = start_x + i as f32 * char_w;
        let glyph = glyph_5x7(*ch);
        for (row, bits) in glyph.iter().enumerate() {
            for col_i in 0..5 {
                if (bits >> (4 - col_i)) & 1 == 1 {
                    let wx = gx + col_i as f32 * pix;
                    let wy = top_wy + row as f32 * pix;
                    if let Some(sh) = shadow {
                        draw_rectangle(vp.x(wx + pix * 0.55), vp.y(wy + pix * 0.55), vp.s(pix + 0.1), vp.s(pix + 0.1), sh);
                    }
                    draw_rectangle(vp.x(wx), vp.y(wy), vp.s(pix + 0.1), vp.s(pix + 0.1), col);
                }
            }
        }
    }
}

fn glyph_5x7(c: char) -> [u8; 7] {
    match c {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x10, 0x1E, 0x01, 0x01, 0x1E],
        '6' => [0x0E, 0x10, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x01, 0x0E],
        ':' => [0x00, 0x04, 0x04, 0x00, 0x04, 0x04, 0x00],
        ';' => [0x00, 0x04, 0x04, 0x00, 0x04, 0x04, 0x08],
        '/' => [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
        '!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
        '>' => [0x10, 0x08, 0x04, 0x02, 0x04, 0x08, 0x10],
        '<' => [0x01, 0x02, 0x04, 0x08, 0x04, 0x02, 0x01],
        _ => [0x00; 7],
    }
}
