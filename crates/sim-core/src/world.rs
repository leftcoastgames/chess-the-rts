//! world.rs
//! Produces: SimWorld — the owned bevy_ecs World + fixed-tick Schedule (the
//! whole simulation behind one handle; Godot sees only this, via sim-gdext).
//! Consumes: systems, components, sim-data (the ONE table).

use crate::formation::{Formation, Muster};
use crate::math::F64x2;
use crate::member::{Member, MoraleState};
use crate::rng::Mulberry32;
use crate::systems::{members_seek_slots, update_bodies};
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::SingleThreadedExecutor;
use sim_data::config::cfg;
use sim_data::tables;
use std::collections::HashMap;

/// One tick of simulation time (SIM_HZ = 30 → 1/30 s).
pub const STEP: f64 = 1.0 / cfg::SIM_HZ;

#[derive(Resource)]
#[allow(dead_code)] // seed/rng are the determinism handle; read from plan 01 on
pub struct SimClock {
    pub tick: u64,
    pub seed: u32,
    pub rng: Mulberry32,
}

#[derive(Resource, Default)]
pub struct BodyPoses(pub HashMap<Entity, BodyPose>);

#[derive(Clone, Copy, Debug)]
pub struct BodyPose {
    pub anchor: F64x2,
    pub facing: f64,
}

pub struct SimWorld {
    world: World,
    schedule: Schedule,
    formation_seq: u32,
    member_seq: u32,
    /// muster order — the deterministic walk order for every read
    formation_ents: Vec<Entity>,
}

impl SimWorld {
    pub fn new(seed: u32) -> Self {
        let mut world = World::new();
        world.insert_resource(SimClock {
            tick: 0,
            seed,
            rng: Mulberry32::new(seed),
        });
        world.init_resource::<BodyPoses>();
        let mut schedule = Schedule::default();
        // determinism law: one thread, one order, every run identical
        schedule.set_executor(SingleThreadedExecutor::new());
        schedule.add_systems((update_bodies, members_seek_slots));
        Self {
            world,
            schedule,
            formation_seq: 0,
            member_seq: 0,
            formation_ents: Vec::new(),
        }
    }

    /// Muster one cohort; its members spawn settled on their places.
    pub fn spawn_formation(&mut self, muster: Muster) -> Entity {
        let t = tables::unit(muster.type_key);
        let files = Formation::lattice_files(muster.men);
        let ranks = muster.men.div_ceil(files);
        self.formation_seq += 1;
        let formation = Formation {
            id: self.formation_seq,
            army: muster.army,
            name: muster.name,
            anchor: F64x2::new(muster.x, muster.y),
            facing: muster.facing,
            avx: 0.0,
            avy: 0.0,
            dest: None,
            dest_facing: None,
            files,
            spacing: t.spacing,
            speed: t.speed,
            bound_radius: Formation::bound_radius(files, ranks, t.spacing),
            turn_rate: (cfg::TURN_K * t.speed / Formation::bound_radius(files, ranks, t.spacing))
                .clamp(cfg::TURN_MIN, cfg::TURN_MAX),
            cohesion: 100.0,
            shock: 0.0,
            morale: t.morale_base,
            morale_base: t.morale_base,
            state: MoraleState::Steady,
            members: Vec::new(),
        };
        let f_ent = self.world.spawn(formation).id();
        let mut member_ents = Vec::with_capacity(muster.men as usize);
        for slot in 0..muster.men {
            let local = Formation::slot_local(files, slot, t.spacing);
            let place = F64x2::new(muster.x, muster.y) + local.rotated(muster.facing);
            self.member_seq += 1;
            let m = Member {
                id: self.member_seq,
                type_key: muster.type_key,
                speed: t.speed,
                hp: t.hp,
                stamina: 1.0,
                x: place.x,
                y: place.y,
                vx: 0.0,
                vy: 0.0,
                formation: f_ent,
                slot,
                slot_local: local,
                state: MoraleState::Steady,
                morale: t.morale_base,
                dev: 0.0,
                stuck_t: 0.0,
                dead: false,
            };
            member_ents.push(self.world.spawn(m).id());
        }
        if let Some(mut f) = self.world.get_mut::<Formation>(f_ent) {
            f.members = member_ents;
        }
        self.formation_ents.push(f_ent);
        f_ent
    }

    /// Order a body to march to a point (optionally wheeling to a facing there).
    pub fn order(&mut self, formation: Entity, dest: (f64, f64), dest_facing: Option<f64>) {
        if let Some(mut f) = self.world.get_mut::<Formation>(formation) {
            f.dest = Some(F64x2::new(dest.0, dest.1));
            f.dest_facing = dest_facing;
        }
    }

    /// Advance the simulation exactly one fixed tick.
    pub fn step(&mut self) {
        self.world.resource_mut::<SimClock>().tick += 1;
        self.schedule.run(&mut self.world);
    }

    pub fn tick(&self) -> u64 {
        self.world.resource::<SimClock>().tick
    }

    /// Every live member's position — the view's whole world.  Walks the
    /// formations' member lists in muster order (deterministic by law).
    pub fn member_positions(&self) -> Vec<(f64, f64)> {
        let mut out = Vec::with_capacity(self.member_seq as usize);
        for fe in &self.formation_ents {
            let Some(f) = self.world.get::<Formation>(*fe) else {
                continue;
            };
            for me in &f.members {
                if let Some(m) = self.world.get::<Member>(*me) {
                    out.push((m.x, m.y));
                }
            }
        }
        out
    }

    /// Live member count, walked in muster order.
    pub fn member_count(&self) -> usize {
        let mut n = 0;
        for fe in &self.formation_ents {
            if let Some(f) = self.world.get::<Formation>(*fe) {
                n += f.members.len();
            }
        }
        n
    }

    /// Mean slot deviation across the field — the movement slice's health read.
    pub fn mean_slot_dev(&self) -> f64 {
        let (mut n, mut sum) = (0u64, 0.0f64);
        for fe in &self.formation_ents {
            let Some(f) = self.world.get::<Formation>(*fe) else {
                continue;
            };
            for me in &f.members {
                if let Some(m) = self.world.get::<Member>(*me) {
                    n += 1;
                    sum += m.dev;
                }
            }
        }
        if n == 0 { 0.0 } else { sum / (n as f64) }
    }

    pub fn formation_anchor(&self, formation: Entity) -> Option<F64x2> {
        self.world.get::<Formation>(formation).map(|f| f.anchor)
    }

    /// The founding demo: two pawn cohorts march across each other's path.
    pub fn demo(seed: u32) -> Self {
        let mut w = Self::new(seed);
        let red = w.spawn_formation(Muster {
            army: 0,
            type_key: "pawnH",
            men: 16,
            x: 600.0,
            y: 800.0,
            facing: 0.0,
            name: "Red Pawns",
        });
        let blue = w.spawn_formation(Muster {
            army: 1,
            type_key: "pawnH",
            men: 16,
            x: 1800.0,
            y: 800.0,
            facing: std::f64::consts::PI,
            name: "Blue Pawns",
        });
        w.order(red, (1500.0, 800.0), None);
        w.order(blue, (900.0, 800.0), None);
        w
    }
}
