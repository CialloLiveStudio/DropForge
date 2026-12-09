use super::*;
impl Game {
    pub fn has(&self, d: Daemon) -> bool {
        self.daemons & d.bit() != 0
    }
    pub(super) fn offer(&mut self) {
        self.rewards.clear();
        let mut pool: Vec<_> = Daemon::ALL.into_iter().filter(|&d| !self.has(d)).collect();
        for _ in 0..3 {
            let index = self.rng.below(pool.len() as u32) as usize;
            self.rewards.push(Reward::Equip(pool.swap_remove(index)));
        }
    }
    pub(super) fn split(&mut self, at: Vec2) {
        for vx in [-210., 210.] {
            let mut b = Ball::new(self.next_ball);
            self.next_ball += 1;
            b.core = CoreType::NanoSplit;
            b.support = true;
            b.shadow = 1440;
            b.free(at, vec2(vx, -260.));
            self.balls.push(b);
        }
    }
    pub(super) fn credit(&mut self, i: usize) {
        let b = &mut self.balls[i];
        let core = b.core;
        b.toy_hits = (b.toy_hits + 1) % 3;
        let split = !b.support && core == CoreType::NanoSplit && b.toy_hits == 0;
        let at = b.p;
        self.dash_charge = (self.dash_charge
            + (if core == CoreType::Sandevistan {
                1.5
            } else {
                1.
            }) * (if self.frenzy > 0. { 2. } else { 1. })
                / 7.)
            .min(2.);
        if split {
            self.split(at)
        }
    }
    pub(super) fn shatter(&mut self, slot: usize) {
        if self.ice[slot].take().is_none() {
            return;
        }
        let (kind, p) = ICE_PORTS[slot];
        self.fx(Cue::Shatter, p, p);
        self.metrics.ice_cleared += 1;
        if kind == IceKind::LogicBomb {
            self.blast(p, 68., 24.)
        } else {
            self.frenzy = 10.
        }
        if self.has(Daemon::ShatterSplit) {
            self.split(p)
        }
    }
}
