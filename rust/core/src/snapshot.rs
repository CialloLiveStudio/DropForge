use crate::*;
fn point(out: &mut Vec<f32>, p: Vec2) {
    let p = screen(p);
    out.extend([p.x, p.y]);
}
impl Game {
    /// Headerless ball rows: id, x, y, vx, vy, radius, core, mode, support, opacity.
    pub fn pack(&self, out: &mut Vec<f32>) {
        out.clear();
        for b in &self.balls {
            out.push(b.id as f32);
            point(out, b.p);
            out.extend([
                b.vel.x * 1.8,
                b.vel.y * screen_y_scale(b.p.y),
                b.radius() * 1.8,
                b.core as u8 as f32,
                b.mode as u8 as f32,
                b.support as u8 as f32,
                b.micro_fade(),
            ]);
        }
    }
    /// Phase, wave, HP, shield, save seconds, dash bars, aiming, angle (screen radians),
    /// dash seconds, barrier seconds, bounces, frenzy seconds, plunger compression, bat lifts, drop flags, spinner angle, kickback, hitstop, barrage delay, three bat tip x/y pairs, pending barrage x/y (zero if idle).
    pub fn pack_round(&self, out: &mut Vec<f32>) {
        out.clear();
        let y_scale = screen_y_scale(self.balls[0].p.y);
        out.extend([
            self.phase as u8 as f32,
            self.wave as f32,
            self.hp,
            self.shield,
            self.save,
            self.dash_charge,
            self.dash_aiming as u8 as f32,
            (self.dash_aim_angle.sin() * y_scale).atan2(self.dash_aim_angle.cos() * 1.8),
            self.dash_active_timer,
            self.barrier,
            self.bounces as f32,
            self.frenzy,
            self.power,
        ]);
        out.extend(self.lift);
        out.extend(self.drops.map(|b| b as u8 as f32));
        out.extend([
            self.spinner_angle,
            self.kickback as u8 as f32,
            self.hitstop,
            self.barrage.map_or(0., |(_, t)| t),
        ]);
        for (i, lift) in self.lift.into_iter().enumerate() {
            point(out, tip(i, lift));
        }
        if let Some((p, _)) = self.barrage {
            point(out, p)
        } else {
            out.extend([0., 0.])
        }
    }
    /// Core queue (active first), equipped daemon mask, Paladin/Hacker/Demolisher/Berserker pips.
    pub fn pack_cyber_state(&self, out: &mut Vec<i32>) {
        out.clear();
        out.extend(self.core_queue.map(|c| c as i32));
        out.push(self.daemons as i32);
        out.extend(self.pips.map(i32::from));
    }
    /// ICE rows: kind, x, y, radius, seconds remaining.
    pub fn pack_cyber_field(&self, out: &mut Vec<f32>) {
        out.clear();
        for (slot, n) in self.ice.iter().enumerate() {
            let Some(n) = n else { continue };
            out.push(n.kind as u8 as f32);
            point(out, ICE_PORTS[slot].1);
            out.extend([ICE_RADIUS * 1.8, n.frames_left as f32 / 60.]);
        }
    }
    /// Stable formation order, including destroyed parts. Kind, x, y, radius, vx, vy, HP, max HP,
    /// shield HP, max shield, countdown, period, red, attack kind, attack damage, stun, vulnerable.
    pub fn pack_enemies(&self, out: &mut Vec<f32>) {
        out.clear();
        for e in &self.enemies {
            out.push(e.kind as u8 as f32);
            point(out, e.p);
            out.extend([
                e.radius * 1.8,
                e.vel.x * 1.8,
                e.vel.y * 1.8,
                e.hp,
                e.max_hp,
                e.shield_hp,
                e.shield_max_hp,
                e.countdown,
                e.period,
                e.red() as u8 as f32,
                e.attack as u8 as f32,
                e.attack_damage,
                e.stun,
                e.vulnerable,
            ]);
        }
    }
    /// Active VFX/popup rows: Cue ID, start x/y, end x/y, seconds remaining, creation frame.
    pub fn pack_events(&self, out: &mut Vec<f32>) {
        out.clear();
        for e in &self.events {
            out.push(e.kind as u8 as f32);
            point(out, e.from);
            point(out, e.to);
            out.extend([e.lifetime, e.frame as f32]);
        }
    }
}
