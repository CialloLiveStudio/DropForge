//! Controllers for reproducible replays and balance comparisons. The planner varies
//! button timing, then evaluates the resulting ball flight on the live table geometry.
use crate::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Strategy {
    NoFlipper,
    BlindSpam,
    CasualHuman,
    Skilled,
}
pub struct Pilot {
    strategy: Strategy,
    rng: Rng,
    input: Input,
    casual_power: f32,
    reaction_frames: u8,
    next_tactical: u32,
    pending_tactic: (bool, bool),
    delay: [u8; 2],
    hold: [u8; 2],
}
impl Pilot {
    pub fn new(strategy: Strategy, seed: u64) -> Self {
        Self {
            strategy,
            rng: Rng::new(seed ^ 7919),
            input: Input::default(),
            casual_power: 0.85,
            reaction_frames: 0,
            next_tactical: 0,
            pending_tactic: (false, false),
            delay: [0; 2],
            hold: [0; 2],
        }
    }
    pub fn pick(&self, g: &Game) -> usize {
        use Module::*;
        let priority: &[Module] = match self.strategy {
            Strategy::CasualHuman => &[Furnace, Ward, Frost, Mortar, Prism],
            Strategy::Skilled => &[Ward, Mortar, Furnace, Frost, Prism],
            _ => &[],
        };
        priority
            .iter()
            .find_map(|m| g.offers.iter().position(|offer| offer == m))
            .unwrap_or(0)
    }
    pub fn input(&mut self, g: &Game) -> Input {
        let aim = if self.strategy == Strategy::Skilled {
            [0.96, 0.55, 0.75][g.flashing]
        } else if self.strategy == Strategy::CasualHuman {
            if g.power == 0. && g.balls.iter().any(|b| b.mode == Mode::Ready) {
                // Aim at the flashing lane, with an imprecise plunger release.
                self.casual_power =
                    [0.95, 0.54, 0.74][g.flashing] + (self.rng.below(31) as f32 - 15.) * 0.0085;
            }
            self.casual_power.clamp(0., 1.)
        } else {
            0.85
        };
        self.input.plunge = g.balls.iter().any(|b| b.mode == Mode::Ready) && g.power < aim;
        match self.strategy {
            Strategy::NoFlipper => {}
            Strategy::BlindSpam => {
                if g.frame.is_multiple_of(3) {
                    self.input.left = self.rng.below(2) == 1;
                    self.input.right = self.rng.below(2) == 1;
                }
            }
            Strategy::CasualHuman => {
                let prev = self.input;
                self.casual_input(g);
                if self.input.plunge
                    && g.power > 0.20
                    && g.lanes[g.flashing]
                    && g.frame.is_multiple_of(14)
                {
                    self.input.left = !prev.left && !g.lanes[(g.flashing + 1) % 3];
                    self.input.right =
                        !prev.right && !self.input.left && !g.lanes[(g.flashing + 2) % 3];
                }
            }
            Strategy::Skilled => {
                let previous = self.input;
                self.input.manual_drop = !previous.manual_drop
                    && g.manual_candidate().is_some_and(|i| {
                        let b = &g.balls[i];
                        b.pips == 5 || b.p.y > 400. || g.battle.danger
                    });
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

    pub fn reaction_frames(&self) -> u8 {
        self.reaction_frames
    }

    fn casual_input(&mut self, g: &Game) {
        self.input.nudge = false;
        self.input.manual_drop = false;
        if g.frame >= self.next_tactical {
            (self.input.nudge, self.input.manual_drop) = self.pending_tactic;
            let nudge = g.nudge == 0
                && g.balls.iter().any(|b| {
                    b.mode == Mode::Free
                        && (b.vel.len() < 80. && b.p.y > 300.
                            || b.p.y > 425. && (174. ..205.).contains(&b.p.x))
                });
            let drop = g.manual_candidate().is_some_and(|i| {
                let b = &g.balls[i];
                let x = deployment_x(b.p.x);
                let danger = g.battle.danger && (x - g.battle.frontline()).abs() < 100.;
                danger
                    || b.pips == 5 && (x - g.battle.frontline()).abs() < 135.
                    || b.field_ticks > 240 * 12
                        && (b.p.y > 370. || (x - g.battle.frontline()).abs() < 72.)
            });
            self.pending_tactic = (nudge, drop);
            self.next_tactical = g.frame + 11 + self.rng.below(4);
        }
        for (side, pivot) in PIVOTS.iter().enumerate() {
            let hand = usize::from(side != 0);
            if self.hold[hand] != 0 {
                continue;
            }
            for b in g
                .balls
                .iter()
                .filter(|b| b.mode == Mode::Free && b.vel.y > 0.)
            {
                let sign = if side == 0 { 1. } else { -1. };
                let radial = (b.p.x - pivot.x) * sign;
                let ahead = pivot.y - b.p.y;
                // Watch a broad approach zone, then commit to one delayed swing.
                if !(-38.0..90.).contains(&radial) || ahead < -15. || ahead > 55. + 0.37 * b.vel.y {
                    continue;
                }
                self.reaction_frames = 11 + self.rng.below(4) as u8;
                // Contact radius changes exit angle by 106 degrees/bat length.
                // Sometimes aim a central shot toward the pod, otherwise return upfield.
                let desired = if self.rng.below(4) == 0 {
                    ((POD.x - pivot.x) * sign)
                        .atan2(pivot.y - POD.y)
                        .to_degrees()
                } else if side == 0 {
                    -12.
                } else {
                    22.
                };
                let jitter = self.rng.below(31) as f32 - 15.;
                let radius =
                    (0.22 + (desired + jitter + 12.) / 106.) * (tip(side, 0.) - *pivot).len();
                // Estimate fall and roll time from the observed velocity. An early
                // bounce or another ball can spoil the shot after the button is queued.
                let fall_distance = (ahead + 0.4 * radial - RADIUS - FLIP_RADIUS).max(0.);
                let fall = 2. * fall_distance
                    / (b.vel.y + (b.vel.y * b.vel.y + 980. * fall_distance).sqrt()).max(1.);
                let landing = radial + b.vel.x * sign * fall;
                let roll = ((radius - landing) / (b.vel.x * sign + 0.4 * b.vel.y).max(75.))
                    .clamp(0., 0.25);
                self.delay[hand] = ((fall + roll) * 60.)
                    .round()
                    .clamp(self.reaction_frames as f32, 39.)
                    as u8;
                self.hold[hand] = 8;
                break;
            }
        }
        for side in 0..2 {
            let fire = self.delay[side] == 0 && self.hold[side] > 0;
            if fire {
                self.hold[side] -= 1;
            } else {
                self.delay[side] = self.delay[side].saturating_sub(1);
            }
            if side == 0 {
                self.input.left = fire;
            } else {
                self.input.right = fire;
            }
        }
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
                b.step(old, lift, g.lock_lit, g.drops, 0, &mut hits);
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
                        Hit::SaucerReward => 35.,
                        Hit::Spinner(_) => 50.,
                        Hit::Ice(_) => 85.,
                        Hit::Chevron(i) if g.lit_lanes() & (1 << i) != 0 => 45.,
                        Hit::Meteor => 160.,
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
