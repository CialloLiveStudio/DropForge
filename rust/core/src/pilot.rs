//! Controllers for reproducible replays and balance comparisons. The planner varies
//! button timing, then evaluates the resulting ball flight on the live table geometry.
use crate::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Strategy {
    NoFlipper,
    BlindSpam,
    Skilled,
}
pub struct Pilot {
    strategy: Strategy,
    rng: Rng,
    input: Input,
    delay: [u8; 2],
    hold: [u8; 2],
}
impl Pilot {
    pub fn new(strategy: Strategy, seed: u64) -> Self {
        Self {
            strategy,
            rng: Rng::new(seed ^ 7919),
            input: Input::default(),
            delay: [0; 2],
            hold: [0; 2],
        }
    }
    pub fn pick(&self, g: &Game) -> usize {
        if self.strategy == Strategy::Skilled {
            for m in [
                Module::Tungsten,
                Module::Overload,
                Module::Fire,
                Module::Twin,
                Module::Volley,
                Module::Rage,
            ] {
                if let Some(i) = g.offers.iter().position(|&k| k == m) {
                    return i;
                }
            }
        }
        0
    }
    pub fn input(&mut self, g: &Game) -> Input {
        let aim = if self.strategy == Strategy::Skilled {
            [0.86, 0.55, 0.28][g.flashing]
        } else {
            0.85
        };
        self.input.plunge = g.balls.first().is_some_and(|b| b.mode == Mode::Ready) && g.power < aim;
        match self.strategy {
            Strategy::NoFlipper => {}
            Strategy::BlindSpam => {
                if g.frame.is_multiple_of(3) {
                    self.input.left = self.rng.below(2) == 1;
                    self.input.right = self.rng.below(2) == 1;
                }
            }
            Strategy::Skilled => {
                let previous = self.input;
                self.input.nudge = false;
                for b in g.balls.iter().filter(|b| b.mode == Mode::Free) {
                    for (i, p) in PIVOTS.iter().enumerate() {
                        let side = usize::from(i != 0);
                        let radial = (b.p.x - p.x) * (if side == 0 { 1. } else { -1. });
                        if self.hold[side] == 0
                            && g.lift[i] < 0.25
                            && (-28. ..86.).contains(&radial)
                            && (p.y - 47. ..p.y + 22.).contains(&b.p.y)
                            && b.vel.y > -30.
                        {
                            let delay = plan(g, b, i);
                            self.delay[side] = delay;
                            self.hold[side] = 9;
                        }
                    }
                    let at_pivot =
                        PIVOTS.iter().any(|p| (b.p - *p).len() < 26.) && b.vel.len() < 85.;
                    let near_drain = b.p.y > 448. && (178. ..200.).contains(&b.p.x) && b.vel.y > 0.;
                    if g.nudge == 0 && (near_drain || at_pivot) {
                        self.input.nudge = true;
                    }
                }
                for side in 0..2 {
                    let down = self.delay[side] == 0 && self.hold[side] > 0;
                    if down {
                        self.hold[side] -= 1;
                    } else {
                        self.delay[side] = self.delay[side].saturating_sub(1);
                    }
                    if side == 0 {
                        self.input.left = down
                    } else {
                        self.input.right = down
                    }
                }
                // Line up an unlit rollover with the intended skill-shot lane before release.
                if self.input.plunge && g.lanes[g.flashing] {
                    self.input.left = !previous.left && !g.lanes[(g.flashing + 1) % 3];
                    self.input.right =
                        !self.input.left && !previous.right && !g.lanes[(g.flashing + 2) % 3];
                }
            }
        }
        self.input
    }
}
fn plan(g: &Game, b: &Ball, index: usize) -> u8 {
    let mut best = (-1e6, 0);
    for delay in 0..20 {
        let mut b = b.clone();
        let mut lift = g.lift;
        let mut score = 0.;
        let mut hits = Vec::new();
        let mut swung = false;
        for frame in 0..95 {
            let held = (delay..delay + 9).contains(&frame);
            for _ in 0..4 {
                let old = lift;
                lift = lift_flippers(old, held && index == 0, held && index != 0);
                b.step(
                    old,
                    lift,
                    g.lock_lit,
                    g.drops,
                    g.modules[Module::Tungsten],
                    &mut hits,
                );
                for h in hits.drain(..) {
                    score += match h {
                        Hit::Flip(_) => {
                            swung = true;
                            0.
                        }
                        Hit::Ramp => {
                            if g.metrics.ramps < 2
                                || g.battle.units.iter().all(|u| u.kind != Kind::Knight)
                            {
                                34.
                            } else {
                                12.
                            }
                        }
                        Hit::Orbit => {
                            if g.battle.units.iter().all(|u| u.kind != Kind::Ranger) {
                                22.
                            } else {
                                14.
                            }
                        }
                        Hit::Drop(_) => {
                            if g.lock_lit {
                                5.
                            } else {
                                27.
                            }
                        }
                        Hit::Lock => 90.,
                        Hit::Pop(_) => 3.,
                        _ => 0.,
                    };
                }
            }
            if b.p.y > 500. {
                score -= 28.;
                break;
            }
            if frame > delay + 8 && !swung {
                score -= 3.;
                break;
            }
            if b.mode != Mode::Free {
                break;
            }
        }
        if swung {
            score += 2. + (449. - b.p.y).clamp(0., 400.) * 0.008;
        }
        if score > best.0 {
            best = (score, delay)
        }
    }
    best.1
}
