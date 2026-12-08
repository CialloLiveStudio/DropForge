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
            self.battle.crystal_mask() as f32,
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
            self.spotlight as f32,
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
