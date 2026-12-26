use std::f32::consts::PI;

use crate::game::{Difficulty, GROUND_Y, PlaneInput, WORLD_W, World, normalize_angle, wrap_dx};

pub fn compute_ai_input(world: &World, ai_idx: usize, difficulty: Difficulty) -> PlaneInput {
    let me = &world.planes[ai_idx];
    let opp = &world.planes[1 - ai_idx];
    if !me.alive {
        return PlaneInput::default();
    }

    let mut out = PlaneInput::default();

    // Difficulty tuning
    let (aim_tolerance, fire_range, lead_time, turn_deadzone, throttle_bias) = match difficulty {
        Difficulty::Easy => (0.28, 175.0, 0.08, 0.14, 0.25),
        Difficulty::Normal => (0.19, 235.0, 0.22, 0.09, 0.55),
        Difficulty::Ace => (0.13, 285.0, 0.34, 0.06, 0.8),
    };

    // 1. Choose target: opponent if alive, otherwise hot air balloon!
    let (tx, ty) = if opp.alive {
        let mut pred_x = opp.x + opp.angle.cos() * opp.speed * lead_time;
        let pred_y = (opp.y + opp.angle.sin() * opp.speed * lead_time).clamp(24.0, GROUND_Y - 22.0);
        if pred_x < 0.0 {
            pred_x += WORLD_W;
        } else if pred_x >= WORLD_W {
            pred_x -= WORLD_W;
        }

        // Occasionally go for balloon if it's close and convenient
        if world.balloon.active {
            let db_x = wrap_dx(me.x, world.balloon.x);
            let db_y = world.balloon.y - me.y;
            let dist_b = (db_x * db_x + db_y * db_y).sqrt();
            let do_x = wrap_dx(me.x, opp.x);
            let do_y = opp.y - me.y;
            let dist_o = (do_x * do_x + do_y * do_y).sqrt();
            if dist_b < 115.0 && dist_b < dist_o * 0.72 {
                (world.balloon.x, world.balloon.y - 4.0)
            } else {
                (pred_x, pred_y)
            }
        } else {
            (pred_x, pred_y)
        }
    } else if world.balloon.active {
        (world.balloon.x, world.balloon.y - 4.0)
    } else {
        (WORLD_W * 0.5 + if me.id == 0 { -120.0 } else { 120.0 }, 110.0)
    };

    let dx = wrap_dx(me.x, tx);
    let dy = ty - me.y;
    let dist = (dx * dx + dy * dy).sqrt();
    let mut desired_angle = dy.atan2(dx);

    // 2. Recover from stall by pitching nose gently down to gain speed
    if me.stalling {
        let down = PI * 0.5;
        let diff = normalize_angle(down - me.angle);
        if diff > 0.08 {
            out.turn_right = true;
        } else if diff < -0.08 {
            out.turn_left = true;
        }
        out.throttle = true;
        return out;
    }

    // 3. Avoid stalling proactively when climbing slow
    if me.speed < 62.0 && me.angle.sin() < -0.45 {
        desired_angle = if me.facing_right() { 0.15 } else { PI - 0.15 };
        out.throttle = true;
    }

    // 4. Avoid central control tower!
    let tower_cx = WORLD_W * 0.5;
    let tdx = wrap_dx(me.x, tower_cx);
    let future_x = me.x + me.angle.cos() * 48.0;
    let heading_toward_tower = wrap_dx(future_x, tower_cx).abs() < 28.0 && tdx.abs() < 86.0;
    if heading_toward_tower && me.y > GROUND_Y - 94.0 {
        // Climb cleanly over the tower
        desired_angle = if tdx >= 0.0 { -0.58 } else { PI + 0.58 };
        out.throttle = true;
    }

    // 5. Ground avoidance (strong priority!)
    let look_y = me.y + me.angle.sin() * 52.0;
    if look_y > GROUND_Y - 26.0 || me.y > GROUND_Y - 34.0 {
        desired_angle = if me.facing_right() { -0.45 } else { PI + 0.45 };
        out.throttle = true;
    }

    // 6. Ceiling avoidance
    if me.y < 30.0 && me.angle.sin() < -0.1 {
        desired_angle = if me.facing_right() { 0.32 } else { PI - 0.32 };
    }

    // Steer toward desired angle
    let diff = normalize_angle(desired_angle - me.angle);
    if diff > turn_deadzone {
        out.turn_right = true;
    } else if diff < -turn_deadzone {
        out.turn_left = true;
    }

    // Throttle / brake management
    if me.speed < 78.0 || (me.angle.sin() < -0.2 && throttle_bias > 0.2) {
        out.throttle = true;
    } else if dist < 68.0 && diff.abs() > 0.9 {
        out.brake = true;
    } else if dist > 180.0 && throttle_bias > 0.45 {
        out.throttle = true;
    }

    // 7. Firing logic (don't shoot right into the tower!)
    let mut shot_blocked_by_tower = false;
    if tdx.abs() < dist && (tdx * me.angle.cos()) > 0.0 {
        let t_height_at_tower = me.y + me.angle.sin() * (tdx / me.angle.cos().max(0.05).abs()).abs();
        if t_height_at_tower > GROUND_Y - 74.0 && tdx.abs() < 120.0 {
            shot_blocked_by_tower = true;
        }
    }

    if !shot_blocked_by_tower && dist < fire_range && diff.abs() < aim_tolerance {
        // On easy, fire slightly less aggressively
        if difficulty != Difficulty::Easy || (world.time * 3.0).sin() > -0.2 {
            out.fire = true;
        }
    }

    out
}
