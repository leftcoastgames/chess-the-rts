//! systems.rs
//! Produces: the fixed-tick systems of the movement slice — bodies translate
//! and wheel toward their orders (acceleration-limited, wheel-before-step-off),
//! and members seek their world-slot with the prototype's arrive law
//! (velocity ∝ distance, dead-zone, hurry cap).
//! Consumes: world resources/components, sim-data cfg.
//! SKELETON: member acceleration ramps, collisions, traffic, passages —
//! plans 01–03.

use crate::formation::Formation;
use crate::math::{F64x2, wrap_angle};
use crate::member::Member;
use crate::v8_trig;
use crate::world::{BodyPose, BodyPoses, STEP};
use bevy_ecs::prelude::*;
use sim_data::config::cfg;

/// SYSTEM 1 — bodies: more misaligned than TURN_INPLACE and the body wheels
/// before stepping off; otherwise it walks at WALK_ANCHOR × own pace while
/// turning, anchor velocity acceleration-limited (ANCHOR_ACCEL/DECEL × speed).
pub fn update_bodies(mut bodies: Query<(Entity, &mut Formation)>, mut poses: ResMut<BodyPoses>) {
    for (entity, mut f) in bodies.iter_mut() {
        let mut walk = 0.0_f64;
        let mut turn = 0.0_f64;
        if let Some(dest) = f.dest {
            let dist = f.anchor.dist_to(dest);
            let misalign = if dist > 1e-9 {
                wrap_angle(f.anchor.bearing_to(dest) - f.facing)
            } else {
                0.0
            };
            let wheel =
                (cfg::TURN_K * f.speed / f.bound_radius).clamp(cfg::TURN_MIN, cfg::TURN_MAX);
            if misalign.abs() > cfg::TURN_INPLACE {
                turn = wheel * misalign.signum();
            } else {
                walk = cfg::WALK_ANCHOR * f.speed;
                turn = wheel * (misalign / cfg::TURN_INPLACE);
            }
            // brake onto the order point (v²/2a — ANCHOR_DECEL exists to shed
            // speed) and stop once inside ARRIVE_DEAD × 4; a fixed stop radius
            // alone makes the body coast-oscillate around the point forever
            let av_len = F64x2::new(f.avx, f.avy).length();
            let braking = av_len * av_len / (2.0 * cfg::ANCHOR_DECEL * f.speed);
            if dist < braking.max(cfg::ARRIVE_DEAD * 4.0) {
                walk = 0.0;
            }
        }
        let target = F64x2::new(walk * v8_trig::cos(f.facing), walk * v8_trig::sin(f.facing));
        let dv = target - F64x2::new(f.avx, f.avy);
        let rate = if walk > 0.0 {
            cfg::ANCHOR_ACCEL
        } else {
            cfg::ANCHOR_DECEL
        };
        let max_dv = rate * f.speed * STEP;
        let dv = if dv.length() > max_dv {
            dv * (max_dv / dv.length())
        } else {
            dv
        };
        f.avx += dv.x;
        f.avy += dv.y;
        f.anchor = f.anchor + F64x2::new(f.avx, f.avy) * STEP;
        f.facing = wrap_angle(f.facing + turn * STEP);
        poses.0.insert(
            entity,
            BodyPose {
                anchor: f.anchor,
                facing: f.facing,
            },
        );
    }
}

/// SYSTEM 2 — members: approach speed ∝ distance to the slot (no overshoot, no
/// fidget), dead inside ARRIVE_DEAD, capped at HURRY_MAX × walk.
pub fn members_seek_slots(mut members: Query<&mut Member>, poses: Res<BodyPoses>) {
    for mut m in members.iter_mut() {
        if m.dead {
            continue;
        }
        let Some(pose) = poses.0.get(&m.formation) else {
            continue;
        };
        let place = pose.anchor + m.slot_local.rotated(pose.facing);
        let here = F64x2::new(m.x, m.y);
        let dist = here.dist_to(place);
        m.dev = dist;
        if dist <= cfg::ARRIVE_DEAD {
            m.vx = 0.0;
            m.vy = 0.0;
        } else {
            let want = (cfg::ARRIVE_GAIN * dist).min(cfg::HURRY_MAX * m.speed);
            let dir = here.dir_to(place);
            m.vx = dir.x * want;
            m.vy = dir.y * want;
        }
        // SKELETON: instant velocity — the ACCEL/DECEL ramp, collisions and the
        // step-aside law arrive with plans 01/03
        m.x += m.vx * STEP;
        m.y += m.vy * STEP;
    }
}
