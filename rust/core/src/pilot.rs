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
    pending_tactic: bool,
    steering: Option<i8>,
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
            pending_tactic: false,
            steering: None,
            delay: [0; 2],
            hold: [0; 2],
        }
    }
    pub fn pick(&self, g: &Game) -> usize {
        if self.strategy == Strategy::Skilled {
            for preferred in [
                Daemon::DashReset,
                Daemon::VulnExecution,
                Daemon::ShatterSplit,
                Daemon::ArcBumper,
            ] {
                if let Some(index) = g
                    .rewards
                    .iter()
                    .position(|reward| *reward == Reward::Equip(preferred))
                {
                    return index;
                }
            }
        }
        0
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
        if (g.balls[0].mode == Mode::Free || self.strategy == Strategy::Skilled)
            && !g.balls[0].in_plunger_lane()
        {
            self.input.plunge = match self.strategy {
                Strategy::Skilled => g.dash_charge >= 1. && !g.dash_aiming,
                Strategy::CasualHuman => g.dash_charge >= 1. && g.frame.is_multiple_of(72),
                Strategy::BlindSpam => g.frame % 359 < 73,
                Strategy::NoFlipper => false,
            };
        }
        match self.strategy {
            Strategy::NoFlipper => {}
            Strategy::BlindSpam => {
                if g.frame.is_multiple_of(14) {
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
        if matches!(self.strategy, Strategy::Skilled | Strategy::CasualHuman)
            && g.balls
                .iter()
                .any(|b| b.mode == Mode::Swivel && b.timer >= 24)
        {
            self.input.plunge = true;
        }
        self.input.aim_axis = 0.;
        if g.dash_aiming && self.strategy == Strategy::Skilled {
            self.input.left = false;
            self.input.right = false;
            let steering = self.steering.get_or_insert_with(|| plan_redirect(g));
            self.input.plunge = *steering != 0;
            self.input.aim_axis = steering.signum() as f32;
            *steering -= steering.signum();
        } else {
            self.steering = None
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
            self.input.nudge = self.pending_tactic;
            let nudge = g.nudge == 0
                && g.balls.iter().any(|b| {
                    b.mode == Mode::Free
                        && (b.vel.len() < 80. && b.p.y > 300.
                            || b.p.y > 425. && (174. ..205.).contains(&b.p.x))
                });
            self.pending_tactic = nudge;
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
    for delay in (0..20).step_by(3) {
        let mut b = b.clone();
        let mut lift = g.lift;
        let mut score = 0.;
        let mut hits = Vec::new();
        let mut swung = false;
        for frame in 0..48 {
            let held = (delay..delay + 9).contains(&frame);
            for _ in 0..4 {
                let old = lift;
                lift = lift_flippers(old, held && index == 0, held && index != 0);
                b.step(old, lift, false, g.drops, 0, &mut hits);
                for h in hits.drain(..) {
                    score += match h {
                        Hit::Flip(_) => {
                            swung = true;
                            0.
                        }
                        Hit::Ramp => 34.,
                        Hit::Orbit => 22.,
                        Hit::Drop(_) => 27.,
                        Hit::SaucerReward => 35.,
                        Hit::Spinner(_) => 50.,
                        Hit::Ice(_) => 85.,
                        Hit::Chevron(i) if i == g.flashing => 45.,
                        Hit::Boost => 160.,
                        Hit::Lock => 90.,
                        Hit::Pop(_) => 3.,
                        _ => 0.,
                    };
                }
            }
            if swung
                && g.enemies
                    .iter()
                    .any(|e| e.alive() && (e.p - b.p).len() <= e.radius + b.radius())
            {
                score += 70.;
                break;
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

// Try reachable angles against the same rails, toys and flippers the real shot will meet.
// The controller can only enact the result by holding the aim button and steering.
fn plan_redirect(g: &Game) -> i8 {
    let mut best = (f32::NEG_INFINITY, 0);
    let mut hits = Vec::new();
    for offset in (-24i8..=24).step_by(3) {
        let mut b = g.balls[0].clone();
        let angle = g.dash_aim_angle + offset as f32 * 0.042;
        b.free(b.p, vec2(angle.cos(), angle.sin()) * 1700.);
        b.dashing = true;
        let mut score = -f32::from(offset.abs()) * 0.2;
        for tick in 0..60 {
            hits.clear();
            b.step(g.lift, g.lift, false, g.drops, 0, &mut hits);
            if let Some(e) = g
                .enemies
                .iter()
                .find(|e| e.alive() && (b.p - e.p).len() <= e.radius + b.radius())
            {
                score += 75.
                    + if e.red() { 50. } else { 0. }
                    + if e.hp <= 35. { 18. } else { 0. }
                    + if e.kind == EnemyKind::Boss { 30. } else { 0. }
                    - tick as f32 * 0.5;
                break;
            }
            if hits.iter().any(|h| matches!(h, Hit::Ice(_))) {
                score += 20.
            }
            if b.p.y > 493. {
                score -= 55.;
                break;
            }
        }
        if score > best.0 {
            best = (score, offset)
        }
    }
    best.1
}
