use crate::*;
// Header (17), then balls (9), bats (4), bays (6), units (9), shots (4), bursts (3).
impl Game {
    pub fn pack(&self, out: &mut Vec<f32>) {
        out.clear();
        out.extend([
            self.frame as f32,
            self.phase as usize as f32,
            self.wave as f32,
            100.,
            self.battle.remaining as f32,
            self.battle.quota as f32,
            self.multiplier as f32,
            self.lock_lit as u8 as f32,
            self.power,
            self.reload as f32,
            self.save as f32,
            self.balls.len() as f32,
            self.battle.units.len() as f32,
            0.,
            0.,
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
            let y = u.y;
            out.extend([
                field_x(u.x),
                y,
                if u.kind == Kind::ShieldDrone {
                    Kind::ShoulderDrone
                } else {
                    u.kind
                } as u8 as f32,
                u.ally as u8 as f32,
                u.hp.max(0.) / u.max_hp,
                u.ally as u8 as f32,
                0.,
                0.,
                u.stun as f32,
            ]);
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
        // Preserve the v3 per-actor FX, ultimate and plunger record widths.
        for u in &self.battle.units {
            out.extend([0., 0., u.y, 0., 0.]);
        }
        for u in &self.battle.units {
            out.extend([
                u.ally as u8 as f32,
                u.ultimate as u8 as f32,
                0.,
                0.,
                field_x(u.x),
                0.,
                0.,
            ]);
        }
        out.extend([
            self.plunger_ball_ready as u8 as f32,
            self.new_ball_alert_timer as f32,
            self.ammo_reload_just_triggered as u8 as f32,
            0.,
        ]);
        out.push(self.metrics.multiballs as f32);
        out.push(self.kicker_flash as f32);
        // Open card, per-unit attack phase / crystal socket, followed by five-float effect records.
        let card = self.card_ball().map(|i| &self.balls[i]);
        let pivot = self.balls.iter().find(|b| b.mode == Mode::Swivel);
        out.extend([
            card.map_or(self.modules.0[0].class(), |b| b.class) as u8 as f32,
            card.map_or(0, |b| b.pips) as f32,
            0.,
            swivel_angle(pivot.map_or((self.frame.wrapping_mul(4)) as u16, |b| b.swivel_clock)),
            pivot.is_some() as u8 as f32,
        ]);
        for u in &self.battle.units {
            out.extend([0., -1., f32::from(u.anim), 0., 0., 0.]);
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
        out.extend([
            0.,
            0.,
            0.,
            0.,
            0.,
            self.round.target_x,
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
        out.push(self.battle.units.len() as i32);
        for u in &self.battle.units {
            out.extend([u.id as i32, i32::from(u.armor_break), 0, 0]);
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

impl Game {
    /// Header: phase, load fraction, bridge scale, resolution seconds, shield, column,
    /// cabinet X, revive hits left, revive X/Y, hero count, enemy count, ball count.
    /// Heroes in slot order: hp,max_hp,charge,downed,x,y,anim,tier,lane.
    /// Enemies: id,kind,hp,max_hp,x,y,lane,intent kind,damage,column,interruptible,stun,vulnerable,armor break.
    /// Balls: id,is_micro,fade opacity,radius (physics units). Finally the afterimage
    /// count and that many cabinet-space (x,y) pairs, then the Overclock impact flag.
    pub fn pack_round(&self, out: &mut Vec<f32>) {
        out.clear();
        let r = &self.round;
        out.extend([
            r.phase as u8 as f32,
            r.spine_load(),
            r.time_scale(),
            f32::from(r.resolution_frame) / 60.,
            r.team_shield,
            r.target_col as f32,
            r.target_x,
            f32::from(r.trauma_hits),
            screen_x(TRAUMA.x),
            screen_y(TRAUMA.y),
            4.,
            (self.battle.units.len() - 4) as f32,
            self.balls.len() as f32,
        ]);
        for (i, h) in self.battle.units[..4].iter().enumerate() {
            out.extend([
                h.hp,
                h.max_hp,
                f32::from(r.charges[i]),
                (h.hp <= 0.) as u8 as f32,
                field_x(h.x),
                h.y,
                f32::from(h.anim),
                f32::from(r.tier(i)),
                f32::from(h.lane),
            ]);
        }
        for e in &self.battle.units[4..] {
            out.extend([
                e.id as f32,
                e.kind as u8 as f32,
                e.hp.max(0.),
                e.max_hp,
                field_x(e.x),
                e.y,
                f32::from(e.lane),
                e.intent_kind as u8 as f32,
                self.intent_damage(e),
                e.intent_col as f32,
                e.intent_interruptible as u8 as f32,
                f32::from(e.stun),
                e.vulnerable as u8 as f32,
                f32::from(e.armor_break),
            ]);
        }
        for b in &self.balls {
            out.extend([
                b.id as f32,
                b.support as u8 as f32,
                b.micro_fade(),
                b.radius(),
            ]);
        }
        out.push(r.afterimage_count as f32);
        for p in &r.afterimages[..r.afterimage_count] {
            out.extend([p.x, p.y]);
        }
        out.push(
            (r.resolution_frame == 72
                && r.tier(1) == 3
                && self
                    .effects
                    .iter()
                    .any(|fx| fx.kind == Impact::Ultimate && fx.age == 0)) as u8 as f32,
        );
    }
}
