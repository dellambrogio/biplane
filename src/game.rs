use std::f32::consts::{PI, TAU};

pub const WORLD_W: f32 = 480.0;
pub const WORLD_H: f32 = 270.0;
pub const GROUND_Y: f32 = 258.0;
pub const TARGET_SCORE: i32 = 15;

// Flight physics constants — balanced using flight telemetry
pub const CRUISE_SPEED: f32 = 104.0;
pub const BOOST_SPEED: f32 = 130.0;
pub const BRAKE_SPEED: f32 = 60.0;
pub const MIN_SPEED: f32 = 22.0;
pub const MAX_SPEED: f32 = 162.0;
pub const STALL_SPEED: f32 = 44.0;
pub const RECOVER_SPEED: f32 = 60.0;
pub const TURN_RATE: f32 = 3.55;
pub const GRAVITY_ALONG_NOSE: f32 = 88.0;
pub const STALL_GRAVITY: f32 = 104.0;
pub const BULLET_SPEED: f32 = 270.0;
pub const BULLET_LIFETIME: f32 = 1.45;
pub const FIRE_COOLDOWN: f32 = 0.24;
pub const MAX_BULLETS_PER_PLANE: usize = 4;
pub const RESPAWN_TIME: f32 = 1.35;
pub const INVULN_TIME: f32 = 1.3;

// Authentic Triple Action: Biplanes colors
pub const COLOR_RED: [u8; 4] = [232, 20, 12, 255];
pub const COLOR_GREEN: [u8; 4] = [0, 184, 24, 255];
pub const COLOR_ORANGE: [u8; 4] = [255, 142, 0, 255];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Practice,
    OnePlayer,
    TwoPlayer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Normal,
    Ace,
}

impl Difficulty {
    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Easy => "EASY",
            Difficulty::Normal => "NORMAL",
            Difficulty::Ace => "ACE",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Difficulty::Easy => Difficulty::Normal,
            Difficulty::Normal => Difficulty::Ace,
            Difficulty::Ace => Difficulty::Easy,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PlaneInput {
    pub turn_left: bool,           // CCW
    pub turn_right: bool,          // CW
    pub target_angle: Option<f32>, // Direct directional steering
    pub throttle: bool,
    pub brake: bool,
    pub fire: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum SoundEvent {
    Shoot,
    Explosion,
    BalloonPop,
    MenuMove,
}

#[derive(Clone, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains_circle(&self, cx: f32, cy: f32, r: f32) -> bool {
        let closest_x = cx.clamp(self.x, self.x + self.w);
        let closest_y = cy.clamp(self.y, self.y + self.h);
        let dx = cx - closest_x;
        let dy = cy - closest_y;
        dx * dx + dy * dy <= r * r
    }
}

#[derive(Clone, Debug)]
pub struct Plane {
    pub id: usize, // 0 = P1 Red (left), 1 = P2/AI Green (right)
    pub x: f32,
    pub y: f32,
    pub angle: f32, // 0 = right, PI = left, -PI/2 = up, PI/2 = down
    pub speed: f32,
    pub vy_stall: f32,
    pub alive: bool,
    pub stalling: bool,
    pub respawn_timer: f32,
    pub invuln_timer: f32,
    pub fire_cooldown: f32,
    pub muzzle_flash: f32,
    pub prop_phase: f32,
    pub on_ground: bool,
    pub score: i32,
}

impl Plane {
    pub fn new(id: usize) -> Self {
        let mut p = Self {
            id,
            x: 0.0,
            y: 0.0,
            angle: 0.0,
            speed: CRUISE_SPEED,
            vy_stall: 0.0,
            alive: true,
            stalling: false,
            respawn_timer: 0.0,
            invuln_timer: 0.0,
            fire_cooldown: 0.0,
            muzzle_flash: 0.0,
            prop_phase: 0.0,
            on_ground: false,
            score: 0,
        };
        p.reset_position();
        p
    }

    pub fn reset_position(&mut self) {
        if self.id == 0 {
            // Red starts on the left side near the bottom edge
            self.x = 58.0;
            self.y = GROUND_Y - 22.0;
            self.angle = 0.0;
        } else {
            // Green starts on the right side near the bottom edge
            self.x = WORLD_W - 58.0;
            self.y = GROUND_Y - 22.0;
            self.angle = PI;
        }
        self.speed = CRUISE_SPEED;
        self.vy_stall = 0.0;
        self.alive = true;
        self.stalling = false;
        self.respawn_timer = 0.0;
        self.invuln_timer = INVULN_TIME;
        self.fire_cooldown = 0.16;
        self.muzzle_flash = 0.0;
        self.on_ground = false;
    }

    pub fn nose_pos(&self) -> (f32, f32) {
        (self.x + self.angle.cos() * 12.0, self.y + self.angle.sin() * 12.0)
    }

    pub fn facing_right(&self) -> bool {
        self.angle.cos() >= 0.0
    }
}

#[derive(Clone, Debug)]
pub struct Bullet {
    pub owner: usize,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
}

#[derive(Clone, Debug)]
pub struct Balloon {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub rising: bool,
    pub launch_timer: f32,
    pub respawn_timer: f32,
}

impl Balloon {
    pub fn perched() -> Self {
        Self {
            active: true,
            x: WORLD_W * 0.5,
            y: GROUND_Y - 62.0,
            vx: 0.0,
            vy: 0.0,
            rising: false,
            launch_timer: 5.5,
            respawn_timer: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Cloud {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub speed: f32,
    pub foreground: bool,
}

/// Iconic Triple Action expanding ring/crosshair of pixel dots
#[derive(Clone, Debug)]
pub struct ExplosionRing {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub life: f32,
    pub color: [u8; 4],
}

/// Brief solid red/green square flash on mid-air collision
#[derive(Clone, Debug)]
pub struct CrashFlash {
    pub x: f32,
    pub y: f32,
    pub life: f32,
    pub color: [u8; 4],
}

pub struct World {
    pub planes: [Plane; 2],
    pub bullets: Vec<Bullet>,
    pub balloon: Balloon,
    pub clouds: Vec<Cloud>,
    pub rings: Vec<ExplosionRing>,
    pub flashes: Vec<CrashFlash>,
    pub tower_base: Rect,
    pub tower_shaft: Rect,
    pub tower_cab: Rect,
    pub time: f32,
    pub shake: f32,
    pub rng_state: u64,
    pub events: Vec<SoundEvent>,
    pub winner: Option<usize>,
    pub win_delay: f32,
}

impl World {
    pub fn new() -> Self {
        let cx = WORLD_W * 0.5;
        // Authentic 2 large fluffy white oval clouds from the original Intellivision game
        let clouds = vec![
            Cloud { x: 158.0, y: 128.0, w: 94.0, h: 42.0, speed: 4.5, foreground: true },
            Cloud { x: 382.0, y: 74.0, w: 96.0, h: 42.0, speed: 4.5, foreground: true },
        ];

        Self {
            planes: [Plane::new(0), Plane::new(1)],
            bullets: Vec::new(),
            balloon: Balloon::perched(),
            clouds,
            rings: Vec::new(),
            flashes: Vec::new(),
            tower_base: Rect { x: cx - 10.0, y: GROUND_Y - 34.0, w: 20.0, h: 34.0 },
            tower_shaft: Rect { x: cx - 6.0, y: GROUND_Y - 40.0, w: 12.0, h: 8.0 },
            tower_cab: Rect { x: cx - 11.0, y: GROUND_Y - 52.0, w: 22.0, h: 13.0 },
            time: 0.0,
            shake: 0.0,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            events: Vec::new(),
            winner: None,
            win_delay: 0.0,
        }
    }

    pub fn reset_match(&mut self) {
        self.planes = [Plane::new(0), Plane::new(1)];
        self.bullets.clear();
        self.rings.clear();
        self.flashes.clear();
        self.balloon = Balloon::perched();
        self.winner = None;
        self.win_delay = 0.0;
        self.shake = 0.0;
    }

    pub fn rand_u32(&mut self) -> u32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        (x >> 32) as u32
    }

    pub fn rand_f32(&mut self) -> f32 {
        (self.rand_u32() as f32) / (u32::MAX as f32)
    }

    pub fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.rand_f32() * (hi - lo)
    }

    pub fn take_events(&mut self) -> Vec<SoundEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn tick_attract(&mut self, dt: f32) {
        self.time += dt;
        self.update_clouds(dt);
        self.update_fx(dt);
    }

    pub fn step(&mut self, dt: f32, inputs: [PlaneInput; 2]) {
        self.step_inner(dt, inputs, false);
    }

    pub fn step_practice(&mut self, dt: f32, input: PlaneInput) {
        self.planes[1].alive = false;
        self.planes[1].respawn_timer = 999.0;
        self.step_inner(dt, [input, PlaneInput::default()], true);
    }

    fn step_inner(&mut self, dt: f32, inputs: [PlaneInput; 2], practice: bool) {
        self.time += dt;
        if self.shake > 0.0 {
            self.shake = (self.shake - dt * 22.0).max(0.0);
        }

        self.update_clouds(dt);
        self.update_balloon(dt);

        // Update planes
        self.update_plane(0, inputs[0], dt);
        if !practice {
            self.update_plane(1, inputs[1], dt);
        }

        // Plane-to-plane mid-air collision (brief square block flash + ring explosions!)
        if !practice
            && self.planes[0].alive
            && self.planes[1].alive
            && self.planes[0].invuln_timer <= 0.0
            && self.planes[1].invuln_timer <= 0.0
        {
            let dx = wrap_dx(self.planes[0].x, self.planes[1].x);
            let dy = self.planes[0].y - self.planes[1].y;
            if dx * dx + dy * dy < 14.0 * 14.0 {
                let mx = (self.planes[0].x + self.planes[1].x) * 0.5;
                let my = (self.planes[0].y + self.planes[1].y) * 0.5;
                self.flashes.push(CrashFlash {
                    x: mx,
                    y: my,
                    life: 0.28,
                    color: COLOR_RED,
                });
                self.destroy_plane(0, false);
                self.destroy_plane(1, false);
            }
        }

        // Update bullets (remain live even after winning shot!)
        self.update_bullets(dt);

        // Update rings and flashes
        self.update_fx(dt);

        // First to TARGET_SCORE wins (never ends in Practice mode!)
        if !practice {
            let max_score = self.planes[0].score.max(self.planes[1].score);
            if max_score >= TARGET_SCORE && self.winner.is_none() {
                self.win_delay += dt;
                if self.win_delay >= 0.7 {
                    if self.planes[0].score > self.planes[1].score {
                        self.winner = Some(0);
                    } else if self.planes[1].score > self.planes[0].score {
                        self.winner = Some(1);
                    }
                }
            }
        }
    }

    fn update_clouds(&mut self, dt: f32) {
        for c in &mut self.clouds {
            c.x += c.speed * dt;
            if c.x - c.w * 0.5 > WORLD_W + 24.0 {
                c.x = -c.w * 0.5 - 12.0;
            }
        }
    }

    fn launch_balloon(&mut self) {
        if self.balloon.active && !self.balloon.rising {
            self.balloon.rising = true;
            self.balloon.vy = -self.rand_range(16.0, 24.0);
            self.balloon.vx = self.rand_range(-12.0, 12.0);
        }
    }

    fn update_balloon(&mut self, dt: f32) {
        if self.balloon.active {
            if !self.balloon.rising {
                self.balloon.launch_timer -= dt;
                if self.balloon.launch_timer <= 0.0 {
                    self.launch_balloon();
                }
            } else {
                self.balloon.x += self.balloon.vx * dt;
                self.balloon.y += self.balloon.vy * dt;
                if self.balloon.x < 16.0 {
                    self.balloon.x += WORLD_W - 16.0;
                } else if self.balloon.x > WORLD_W - 10.0 {
                    self.balloon.x -= WORLD_W - 16.0;
                }
                if self.balloon.y < 10.0 {
                    // Drifted off top: respawn perched above tower after brief pause
                    self.balloon.active = false;
                    self.balloon.respawn_timer = 1.6;
                }
            }
        } else {
            self.balloon.respawn_timer -= dt;
            if self.balloon.respawn_timer <= 0.0 {
                self.balloon = Balloon::perched();
                self.balloon.launch_timer = self.rand_range(4.0, 8.0);
            }
        }
    }

    fn update_plane(&mut self, idx: usize, input: PlaneInput, dt: f32) {
        let plane = &mut self.planes[idx];
        if !plane.alive {
            plane.respawn_timer -= dt;
            if plane.respawn_timer <= 0.0 {
                plane.reset_position();
            }
            return;
        }

        plane.invuln_timer = (plane.invuln_timer - dt).max(0.0);
        plane.fire_cooldown = (plane.fire_cooldown - dt).max(0.0);
        plane.muzzle_flash = (plane.muzzle_flash - dt).max(0.0);

        let sin_a = plane.angle.sin();
        let cos_a = plane.angle.cos();

        let target_speed = if input.throttle {
            BOOST_SPEED
        } else if input.brake {
            BRAKE_SPEED
        } else {
            CRUISE_SPEED
        };

        if !plane.stalling {
            let mut turn = 0.0;
            if let Some(target) = input.target_angle {
                let diff = normalize_angle(target - plane.angle);
                if diff.abs() > 0.04 {
                    turn = (diff / 0.22).clamp(-1.0, 1.0);
                }
            } else {
                if input.turn_left {
                    turn -= 1.0;
                }
                if input.turn_right {
                    turn += 1.0;
                }
            }
            let speed_factor = (plane.speed / CRUISE_SPEED).clamp(0.75, 1.15);
            plane.angle += turn * TURN_RATE * speed_factor * dt;
            plane.angle = normalize_angle(plane.angle);

            // Engine provides consistent thrust so:
            //  - 30 deg climb settles cleanly around ~65 px/s (never stalls)
            //  - 45 deg climb feels heavy around ~49 px/s (never stalls)
            //  - Steep/vertical climb (~75-90 deg) drains down below 42 and stalls!
            let thrust = (target_speed - plane.speed) * 1.0;
            plane.speed += (thrust + sin_a * GRAVITY_ALONG_NOSE) * dt;
            plane.speed = plane.speed.clamp(MIN_SPEED, MAX_SPEED);
            plane.vy_stall = 0.0;

            if plane.speed < STALL_SPEED && sin_a < -0.55 && !plane.on_ground {
                plane.stalling = true;
                plane.vy_stall = 8.0;
            }
        } else {
            // Stalling: NO auto-turn, NO blink, NO sound — pilot must steer nose down to recover
            let mut turn = 0.0;
            if let Some(target) = input.target_angle {
                let diff = normalize_angle(target - plane.angle);
                if diff.abs() > 0.04 {
                    turn = (diff / 0.22).clamp(-1.0, 1.0);
                }
            } else {
                if input.turn_left {
                    turn -= 1.0;
                }
                if input.turn_right {
                    turn += 1.0;
                }
            }
            plane.angle += turn * TURN_RATE * 0.85 * dt;
            plane.angle = normalize_angle(plane.angle);

            plane.vy_stall = (plane.vy_stall + STALL_GRAVITY * dt).min(115.0);
            let thrust = if plane.angle.sin() < -0.45 {
                (target_speed * 0.35 - plane.speed) * 0.5
            } else {
                (target_speed * 0.9 - plane.speed) * 1.0
            };
            plane.speed += (thrust + plane.angle.sin() * GRAVITY_ALONG_NOSE * 0.9) * dt;
            plane.speed = plane.speed.clamp(MIN_SPEED, MAX_SPEED);

            if plane.speed >= RECOVER_SPEED && plane.angle.sin() > -0.35 {
                plane.stalling = false;
                plane.vy_stall = 0.0;
            }
        }

        plane.x += plane.angle.cos() * plane.speed * dt;
        plane.y += plane.angle.sin() * plane.speed * dt + plane.vy_stall * dt;
        plane.prop_phase += dt * (18.0 + plane.speed * 0.28);

        // Horizontal screen wrap
        if plane.x < 12.0 {
            plane.x += WORLD_W - 18.0;
        } else if plane.x >= WORLD_W - 6.0 {
            plane.x -= WORLD_W - 18.0;
        }

        // Ceiling soft clamp
        if plane.y < 18.0 {
            plane.y = 18.0;
            if plane.angle.sin() < 0.0 {
                let sign = if cos_a >= 0.0 { 1.0 } else { -1.0 };
                plane.angle += sign * 2.2 * dt;
                plane.speed = (plane.speed - 28.0 * dt).max(MIN_SPEED);
            }
        }

        // Ground collision (bottom orange edge): touching the ground always destroys the plane!
        let plane_y = self.planes[idx].y;
        let plane_invuln = self.planes[idx].invuln_timer > 0.0;

        self.planes[idx].on_ground = false;
        if plane_y >= GROUND_Y - 5.5 {
            if !plane_invuln {
                self.destroy_plane(idx, true);
                return;
            } else {
                self.planes[idx].y = GROUND_Y - 5.5;
            }
        }

        // Central black silhouette control tower collision
        let px = self.planes[idx].x;
        let py = self.planes[idx].y;
        let hit_tower = self.tower_base.contains_circle(px, py, 6.0)
            || self.tower_shaft.contains_circle(px, py, 5.5)
            || self.tower_cab.contains_circle(px, py, 6.0);
        if hit_tower && self.planes[idx].invuln_timer <= 0.0 {
            self.destroy_plane(idx, true);
            return;
        }

        // Fire weapon
        if input.fire && self.planes[idx].fire_cooldown <= 0.0 {
            let owned = self.bullets.iter().filter(|b| b.owner == idx).count();
            if owned < MAX_BULLETS_PER_PLANE {
                let (nx, ny) = self.planes[idx].nose_pos();
                let a = self.planes[idx].angle;
                let sp = self.planes[idx].speed * 0.25 + BULLET_SPEED;
                self.bullets.push(Bullet {
                    owner: idx,
                    x: nx,
                    y: ny,
                    vx: a.cos() * sp,
                    vy: a.sin() * sp,
                    life: BULLET_LIFETIME,
                });
                self.planes[idx].fire_cooldown = FIRE_COOLDOWN;
                self.planes[idx].muzzle_flash = 0.045;
                self.events.push(SoundEvent::Shoot);
            }
        }
    }

    fn update_bullets(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.bullets.len() {
            let b = &mut self.bullets[i];
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.life -= dt;

            if b.x < 12.0 {
                b.x += WORLD_W - 18.0;
            } else if b.x >= WORLD_W - 6.0 {
                b.x -= WORLD_W - 18.0;
            }

            let bx = b.x;
            let by = b.y;
            let owner = b.owner;
            let mut remove = b.life <= 0.0 || by < 14.0 || by >= GROUND_Y;

            // Tower stops bullets
            if !remove
                && (self.tower_base.contains_circle(bx, by, 1.5)
                    || self.tower_shaft.contains_circle(bx, by, 1.5)
                    || self.tower_cab.contains_circle(bx, by, 1.5))
            {
                remove = true;
            }

            // Balloon hit!
            if !remove && self.balloon.active {
                let dx = bx - self.balloon.x;
                let dy = by - (self.balloon.y - 4.0);
                if dx * dx + dy * dy < 12.0 * 12.0 {
                    remove = true;
                    let bx0 = self.balloon.x;
                    let by0 = self.balloon.y - 4.0;
                    self.balloon.active = false;
                    self.balloon.respawn_timer = 2.0;
                    self.planes[owner].score += 1;
                    self.spawn_ring(bx0, by0, COLOR_ORANGE, 0.42);
                    self.events.push(SoundEvent::BalloonPop);
                }
            }

            // Hit opponent plane!
            if !remove {
                let target = 1 - owner;
                if self.planes[target].alive && self.planes[target].invuln_timer <= 0.0 {
                    let dx = wrap_dx(bx, self.planes[target].x);
                    let dy = by - self.planes[target].y;
                    if dx * dx + dy * dy < 11.0 * 11.0 {
                        remove = true;
                        self.destroy_plane(target, true);
                    }
                }
            }

            if remove {
                self.bullets.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    pub fn destroy_plane(&mut self, idx: usize, award_opponent: bool) {
        if !self.planes[idx].alive {
            return;
        }
        let x = self.planes[idx].x;
        let y = self.planes[idx].y;
        self.planes[idx].alive = false;
        self.planes[idx].respawn_timer = RESPAWN_TIME;
        self.planes[idx].stalling = false;
        self.shake = 2.5;

        let color = if idx == 0 { COLOR_RED } else { COLOR_GREEN };
        self.spawn_ring(x, y, color, 0.52);
        self.events.push(SoundEvent::Explosion);

        // Just like the original: balloon often lifts off after a crash/kill!
        if self.balloon.active && !self.balloon.rising && self.rand_f32() < 0.55 {
            self.launch_balloon();
        }

        if award_opponent {
            let opp = 1 - idx;
            self.planes[opp].score += 1;
        }
    }

    fn spawn_ring(&mut self, x: f32, y: f32, color: [u8; 4], life: f32) {
        self.rings.push(ExplosionRing {
            x,
            y,
            radius: 3.0,
            life,
            color,
        });
    }

    fn update_fx(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.rings.len() {
            let r = &mut self.rings[i];
            r.radius += 28.0 * dt;
            r.life -= dt;
            if r.life <= 0.0 {
                self.rings.swap_remove(i);
            } else {
                i += 1;
            }
        }
        let mut j = 0;
        while j < self.flashes.len() {
            self.flashes[j].life -= dt;
            if self.flashes[j].life <= 0.0 {
                self.flashes.swap_remove(j);
            } else {
                j += 1;
            }
        }
    }
}

pub fn normalize_angle(mut a: f32) -> f32 {
    while a > PI {
        a -= TAU;
    }
    while a < -PI {
        a += TAU;
    }
    a
}

pub fn wrap_dx(from: f32, to: f32) -> f32 {
    let mut dx = to - from;
    let span = WORLD_W - 18.0;
    if dx > span * 0.5 {
        dx -= span;
    } else if dx < -span * 0.5 {
        dx += span;
    }
    dx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stall_triggers_on_slow_steep_climb() {
        let mut world = World::new();
        let p = &mut world.planes[0];
        p.x = 120.0;
        p.y = 140.0;
        p.angle = -PI * 0.45;
        p.speed = 36.0;
        p.invuln_timer = 0.0;
        world.step(1.0 / 60.0, [PlaneInput::default(), PlaneInput::default()]);
        assert!(world.planes[0].stalling);
    }

    #[test]
    fn steep_climb_from_cruise_loses_momentum_and_stalls() {
        let mut world = World::new();
        let p = &mut world.planes[0];
        p.x = 120.0;
        p.y = 240.0;
        p.angle = -PI * 0.5;
        p.speed = CRUISE_SPEED;
        p.invuln_timer = 0.0;
        for _ in 0..120 {
            world.step_practice(1.0 / 60.0, PlaneInput::default());
        }
        assert!(world.planes[0].stalling, "expected plane to stall after vertical climb");
        assert!(world.planes[0].speed < STALL_SPEED);
    }

    #[test]
    fn screen_wraps_horizontally() {
        let mut world = World::new();
        world.planes[0].x = WORLD_W - 7.0;
        world.planes[0].y = 120.0;
        world.planes[0].angle = 0.0;
        world.planes[0].speed = 120.0;
        world.step(1.0 / 60.0, [PlaneInput::default(), PlaneInput::default()]);
        assert!(world.planes[0].x >= 12.0 && world.planes[0].x < 24.0);
    }

    #[test]
    fn shooting_balloon_awards_point() {
        let mut world = World::new();
        world.balloon.active = true;
        world.balloon.x = 200.0;
        world.balloon.y = 80.0;
        world.bullets.push(Bullet {
            owner: 0,
            x: 200.0,
            y: 76.0,
            vx: 0.0,
            vy: 0.0,
            life: 1.0,
        });
        world.step(1.0 / 60.0, [PlaneInput::default(), PlaneInput::default()]);
        assert_eq!(world.planes[0].score, 1);
        assert!(!world.balloon.active);
    }

    #[test]
    fn win_condition_triggers_at_target_score() {
        let mut world = World::new();
        world.planes[0].score = TARGET_SCORE;
        for _ in 0..60 {
            world.step(1.0 / 60.0, [PlaneInput::default(), PlaneInput::default()]);
        }
        assert_eq!(world.winner, Some(0));
    }

    #[test]
    fn print_flight_telemetry() {
        let dt = 1.0 / 60.0;

        // 1. 30-degree climb
        let mut w = World::new();
        w.planes[0].x = 60.0;
        w.planes[0].y = 220.0;
        w.planes[0].angle = -0.52; // 30 deg up
        w.planes[0].invuln_timer = 0.0;
        let mut min_sp = w.planes[0].speed;
        let mut stalled_at = None;
        for f in 0..180 {
            w.step_practice(dt, PlaneInput::default());
            min_sp = min_sp.min(w.planes[0].speed);
            if stalled_at.is_none() && w.planes[0].stalling {
                stalled_at = Some(f as f32 * dt);
            }
        }
        println!("30deg climb: min_speed={min_sp:.1}, final_speed={:.1}, stalled_at={stalled_at:?}", w.planes[0].speed);

        // 2. 45-degree climb
        let mut w = World::new();
        w.planes[0].x = 60.0;
        w.planes[0].y = 220.0;
        w.planes[0].angle = -PI * 0.25;
        w.planes[0].invuln_timer = 0.0;
        let mut min_sp = w.planes[0].speed;
        let mut stalled_at = None;
        for f in 0..180 {
            w.step_practice(dt, PlaneInput::default());
            min_sp = min_sp.min(w.planes[0].speed);
            if stalled_at.is_none() && w.planes[0].stalling {
                stalled_at = Some(f as f32 * dt);
            }
        }
        println!("45deg climb: min_speed={min_sp:.1}, final_speed={:.1}, stalled_at={stalled_at:?}", w.planes[0].speed);

        // 3. Vertical climb
        let mut w = World::new();
        w.planes[0].x = 60.0;
        w.planes[0].y = 220.0;
        w.planes[0].angle = -PI * 0.5;
        w.planes[0].invuln_timer = 0.0;
        let mut min_sp = w.planes[0].speed;
        let mut stalled_at = None;
        for f in 0..180 {
            w.step_practice(dt, PlaneInput::default());
            min_sp = min_sp.min(w.planes[0].speed);
            if stalled_at.is_none() && w.planes[0].stalling {
                stalled_at = Some(f as f32 * dt);
            }
        }
        println!("90deg climb: min_speed={min_sp:.1}, final_speed={:.1}, stalled_at={stalled_at:?}", w.planes[0].speed);

        // 4. Full loop holding W (CCW) from level flight
        let mut w = World::new();
        w.planes[0].x = 120.0;
        w.planes[0].y = 200.0;
        w.planes[0].angle = 0.0;
        w.planes[0].invuln_timer = 0.0;
        let mut min_sp = w.planes[0].speed;
        let mut stalled_at = None;
        let mut flipped_at = None;
        for f in 0..150 {
            w.step_practice(dt, PlaneInput { turn_left: true, ..Default::default() });
            min_sp = min_sp.min(w.planes[0].speed);
            if stalled_at.is_none() && w.planes[0].stalling {
                stalled_at = Some(f as f32 * dt);
            }
            if flipped_at.is_none() && w.planes[0].angle.cos() < -0.95 {
                flipped_at = Some(f as f32 * dt);
            }
        }
        println!("Hold W loop: min_speed={min_sp:.1}, flipped_at={flipped_at:?}, stalled_at={stalled_at:?}");
    }
}
