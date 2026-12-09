use crate::*;
// Header (17), then balls (9), bats (4), bays (6), units (9), shots (4), bursts (3).
impl Game {
    pub fn pack(&self, out: &mut Vec<f32>) {
        out.clear();
        out.extend([
            self.frame as f32,
            self.phase as usize as f32,
            self.wave as f32,
            self.battle.camp_hp,
            self.battle.remaining as f32,
            self.battle.quota as f32,
            self.multiplier as f32,
            self.lock_lit as u8 as f32,
            self.power,
            self.reload as f32,
            self.save as f32,
            self.balls.len() as f32,
            self.battle.units.len() as f32,
            self.battle.shots.len() as f32,
            self.battle.bursts.len() as f32,
            self.combo as f32,
            self.flashing as f32,
        ]);
        for b in &self.balls {
            out.extend([
                b.id as f32,
                screen_x(b.p.x),
                screen_y(b.p.y),
                b.tier() as f32,
                b.gravity(),
                b.traits as f32,
                b.points as f32,
                b.mode as usize as f32,
                b.class as u8 as f32,
            ]);
        }
        for (i, p) in PIVOTS.iter().enumerate() {
            let end = tip(i, self.lift[i]);
            out.extend([
                screen_x(p.x),
                screen_y(p.y),
                screen_x(end.x),
                screen_y(end.y),
            ]);
        }
        for (i, m) in self.modules.0.iter().enumerate() {
            out.extend([
                *m as usize as f32,
                self.flash[i] as f32,
                self.energy as f32,
                self.drops
                    .iter()
                    .enumerate()
                    .fold(0, |n, (j, &v)| n | ((v as u8) << j)) as f32,
                screen_x(self.contacts[i].x),
                screen_y(self.contacts[i].y),
            ]);
        }
        for u in &self.battle.units {
            let progress = 1. - u.fall as f32 / 30.;
            let lane = if u.tier > 0 {
                11.
            } else if matches!(
                u.kind,
                Kind::Hexer | Kind::Archer | Kind::Ranger | Kind::Mage | Kind::Bombardier
            ) {
                -11.
            } else {
                0.
            };
            let y = u.origin_y + (GROUND + lane - u.origin_y) * progress * progress;
            out.extend([
                field_x(u.x),
                y,
                u.archetype() as u8 as f32,
                u.ally as u8 as f32,
                u.hp / u.max_hp,
                u.tier as f32,
                u.fall as f32,
                u.drop as u8 as f32,
                u.stun as f32,
            ]);
        }
        for s in &self.battle.shots {
            out.extend([
                field_x(s.from),
                field_x(s.to),
                s.ticks as f32,
                s.style as f32,
            ]);
        }
        for b in &self.battle.bursts {
            out.extend([field_x(b.x), b.radius * BRIDGE_SCALE, b.ticks as f32]);
        }
        // Cabinet section: fixed scalars, six queue slots, per-ball details, reward flights.
        out.extend([
            self.spinner_angle,
            self.spinner_speed,
            self.gate_angle,
            self.post_timer as f32,
            self.kickback as u8 as f32,
            self.emergency as f32,
            self.milestones as f32,
            self.magazine.len() as f32,
        ]);
        for i in 0..6 {
            out.push(self.magazine.get(i).map_or(-1., |a| *a as u8 as f32));
        }
        for b in &self.balls {
            out.extend([
                b.ammo as u8 as f32,
                (b.mode == Mode::Ramp) as u8 as f32,
                if b.mode == Mode::Saucer {
                    b.timer as f32 / 192.
                } else {
                    -1.
                },
            ]);
        }
        out.push(self.feedback.len() as f32);
        for &(x, age, ammo) in &self.feedback {
            out.extend([field_x(x), age as f32, ammo as u8 as f32]);
        }
        out.push(self.embers.len() as f32);
        for &(p, age) in &self.embers {
            out.extend([screen_x(p.x), screen_y(p.y), age as f32]);
        }
        for u in &self.battle.units {
            out.extend([
                u.frenzy as f32,
                u.traits as f32,
                u.origin_y,
                u.hit_flash as f32,
                u.slash as f32,
            ]);
        }
        for u in &self.battle.units {
            out.extend([
                u.star as f32,
                u.ultimate as u8 as f32,
                u.energy,
                u.charge as f32,
                field_x(u.aim),
                if u.overcharged {
                    -(u.ascension as f32)
                } else {
                    u.ascension as f32
                },
                u.frozen as f32,
            ]);
        }
        out.extend([
            self.plunger_ball_ready as u8 as f32,
            self.new_ball_alert_timer as f32,
            self.ammo_reload_just_triggered as u8 as f32,
            self.battle.zones.len() as f32,
        ]);
        for z in &self.battle.zones {
            out.extend([
                z.kind as u8 as f32,
                z.star as f32,
                field_x(z.origin),
                field_x(z.x),
                z.radius * BRIDGE_SCALE,
                z.left as f32,
                z.duration as f32,
                self.battle
                    .units
                    .iter()
                    .position(|u| u.id == z.owner)
                    .map_or(-1., |i| i as f32),
            ]);
        }
        out.push(self.metrics.multiballs as f32);
        out.push(self.kicker_flash as f32);
        // Open card, per-unit attack phase / crystal socket, followed by five-float effect records.
        let card = self.card_ball().map(|i| &self.balls[i]);
        let pivot = self.balls.iter().find(|b| b.mode == Mode::Swivel);
        out.extend([
            card.map_or(self.modules.0[0].class(), |b| b.class) as u8 as f32,
            card.map_or(0, |b| b.pips) as f32,
            if self.wave == 1 {
                self.battle.crystal_mask() as f32
            } else {
                0.
            },
            swivel_angle(pivot.map_or((self.frame.wrapping_mul(4)) as u16, |b| b.swivel_clock)),
            pivot.is_some() as u8 as f32,
        ]);
        for u in &self.battle.units {
            let (state, phase) = if u.hit_flash > 0 {
                (4, f32::from(u.hit_flash) / 5.)
            } else if u.charge > 0 {
                (5, 1. - f32::from(u.charge) / 22.)
            } else if u.slash > 0 {
                (3, 1. - f32::from(u.slash) / 12.)
            } else if !u.moving && (1..=10).contains(&u.cooldown) {
                (2, 1. - f32::from(u.cooldown) / 10.)
            } else if u.moving {
                (1, ((self.frame + u.id) % 32) as f32 / 32.)
            } else {
                (0, ((self.frame + u.id) % 120) as f32 / 120.)
            };
            out.extend([
                u.cooldown as f32,
                u.crystal.map_or(-1., |slot| slot as f32),
                state as f32,
                phase.clamp(0., 1.),
                if matches!(
                    u.archetype(),
                    Archetype::Shield | Archetype::TowerKnight | Archetype::ArmoredGuard
                ) {
                    u.hit_flash as f32
                } else {
                    0.
                },
                u.veteran_rank as f32,
            ]);
        }
        out.push(self.effects.len() as f32);
        for fx in &self.effects {
            out.extend([
                fx.kind as u8 as f32,
                if matches!(fx.kind, Impact::Death | Impact::Merge) {
                    fx.from.x
                } else {
                    screen_x(fx.from.x)
                },
                screen_y(fx.from.y),
                field_x(fx.x),
                fx.age as f32,
            ]);
        }
        out.extend([
            self.lit_lanes() as f32,
            self.metrics.chevrons as f32,
            self.metrics.surges as f32,
            self.surge_age_left as f32,
        ]);
        // HUD tail: manual_drop_ready, banner, fuses, shock, danger, clash, lanes.
        // Magnetic balls carry Mode::Magnetic in their normal packed mode slot.
        // A falling unit's DropKind and origin_y describe its entire streak.
        out.extend([
            self.manual_candidate().is_some() as u8 as f32,
            self.battle.banner as f32,
            self.battle.fuses as f32,
            self.battle.shock as f32,
            self.battle.danger as u8 as f32,
            field_x(self.battle.clash()),
            self.lanes
                .iter()
                .enumerate()
                .fold(0, |mask, (j, &v)| mask | ((v as u8) << j)) as f32,
        ]);
    }
}

impl Game {
    /// V3 integer layout: current core, next three, equipped mask, main gauge,
    /// safe-ready, cyberpsychosis (4+), critical (5), burnout frames, frenzy frames,
    /// stacked frames remaining, lit lane mask, cycle length, then the full launch cycle.
    /// Then ball count and (id, core, rainbow, support, remaining 240Hz ticks, gauge,
    /// split progress, voltage streak) per ball. Then unit/arrival count and
    /// (id, armor-break frames, heavy landing, critical landing) in snapshot order,
    /// followed by counts of paid cores, daemons, overclocks, breaches and stacks.
    /// All timers except ball lifetimes use 60Hz game frames.
    pub fn pack_cyber_state(&self, out: &mut Vec<i32>) {
        out.clear();
        let main = self.card_ball().map(|i| &self.balls[i]);
        let current = main.map_or(self.core_queue[0], |b| b.core);
        let first_next = usize::from(main.is_none_or(|b| b.mode == Mode::Ready));
        let gauge = main.map_or(0, |b| b.pips);
        out.push(current as i32);
        out.extend(
            self.core_queue
                .iter()
                .cycle()
                .skip(first_next)
                .take(3)
                .map(|c| *c as i32),
        );
        out.extend([
            i32::from(self.daemons),
            i32::from(gauge),
            i32::from(gauge == 3),
            i32::from(gauge >= 4),
            i32::from(gauge == 5),
            i32::from(self.burnout_frames),
            i32::from(self.frenzy_frames),
            i32::from(self.stack_frames),
            i32::from(self.lit_lanes()),
            self.core_queue.len() as i32,
        ]);
        out.extend(self.core_queue.iter().map(|c| *c as i32));
        out.push(self.balls.len() as i32);
        for b in &self.balls {
            out.extend([
                b.id as i32,
                b.core as i32,
                i32::from(b.core == CoreType::Sandevistan),
                i32::from(b.support),
                i32::from(b.shadow),
                i32::from(b.pips),
                i32::from(b.toy_hits),
                i32::from(b.streak),
            ]);
        }
        out.push((self.battle.units.len() + self.battle.arrivals.len()) as i32);
        for u in self.battle.units.iter().chain(&self.battle.arrivals) {
            out.extend([
                u.id as i32,
                i32::from(u.armor_break),
                i32::from(u.heavy_landing),
                i32::from(u.critical_arrival),
            ]);
        }
        let m = &self.metrics;
        out.extend([m.cores, m.daemons, m.overclocks, m.ice_cleared, m.stacks].map(|v| v as i32));
    }

    /// V3 geometry in cabinet pixels: ICE count, (kind,x,y,frames_left,hp) per node,
    /// then arc count, (ball_id,from_x,from_y,to_x,to_y,age_frames,kind) per arc (0 Blackwall, 1 ArcJump).
    pub fn pack_cyber_field(&self, out: &mut Vec<f32>) {
        out.clear();
        out.push(self.ice.iter().flatten().count() as f32);
        for n in self.ice.iter().flatten() {
            let p = n.kind.center();
            out.extend([
                n.kind as u8 as f32,
                screen_x(p.x),
                screen_y(p.y),
                f32::from(n.frames_left),
                f32::from(n.hp),
            ]);
        }
        out.push(self.arcs.len() as f32);
        for a in &self.arcs {
            out.extend([
                a.ball as f32,
                screen_x(a.from.x),
                screen_y(a.from.y),
                screen_x(a.to.x),
                screen_y(a.to.y),
                f32::from(a.age),
                a.kind as u8 as f32,
            ]);
        }
    }
}
