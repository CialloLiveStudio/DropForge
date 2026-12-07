use crate::{battle::*, forge::*};
use serde::Serialize;

#[derive(Clone, Debug)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    pub fn below(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((x ^ (x >> 31)) % n as u64) as u32
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Phase {
    Battle,
    Upgrade,
    Victory,
    Defeat,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(usize)]
pub enum Module {
    Venom,
    Twin,
    Rage,
    Fire,
    Sapper,
    Volley,
    Tungsten,
    Overload,
    Carnival,
}
impl Module {
    pub const ALL: [Self; 9] = [
        Self::Venom,
        Self::Twin,
        Self::Rage,
        Self::Fire,
        Self::Sapper,
        Self::Volley,
        Self::Tungsten,
        Self::Overload,
        Self::Carnival,
    ];
}
#[derive(Default, Clone, Debug, Serialize)]
pub struct Modules(pub [u8; 9]);
impl std::ops::Index<Module> for Modules {
    type Output = u8;
    fn index(&self, i: Module) -> &u8 {
        &self.0[i as usize]
    }
}
#[derive(Clone, Copy, Debug, Serialize, Default)]
pub struct Metrics {
    pub units: u32,
    pub drains: u32,
    pub ramps: u32,
    pub orbits: u32,
    pub multiballs: u32,
    pub max_multiplier: u8,
    pub bumpers: u32,
    pub barrages: u32,
    pub skills: u32,
}
#[derive(Clone, Debug, Serialize)]
pub struct Event {
    pub kind: &'static str,
    pub from: Vec2,
    pub to: Option<Vec2>,
}
#[derive(Clone, Serialize)]
pub struct Game {
    pub phase: Phase,
    pub wave: usize,
    pub balls: Vec<Ball>,
    pub lift: [f32; 3],
    pub lanes: [bool; 3],
    pub flashing: usize,
    pub drops: [bool; 3],
    pub lock_lit: bool,
    pub multiplier: u8,
    pub energy: u8,
    pub power: f32,
    pub save: u16,
    pub reload: u16,
    pub nudge: u16,
    pub combo: u32,
    pub multiball: bool,
    pub frame: u32,
    pub battle: Battle,
    pub metrics: Metrics,
    pub modules: Modules,
    pub offers: Vec<Module>,
    #[serde(skip)]
    rng: Rng,
    #[serde(skip)]
    last: Input,
    #[serde(skip)]
    next_ball: u32,
    #[serde(skip)]
    events: Vec<Event>,
}
const UNIT_SCALE: [f32; 4] = [1., 1.25, 1.55, 1.9];

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let flashing = rng.below(3) as usize;
        Self {
            phase: Phase::Battle,
            wave: 1,
            balls: vec![Ball::new(1)],
            lift: [0.; 3],
            lanes: [false; 3],
            flashing,
            drops: [false; 3],
            lock_lit: false,
            multiplier: 1,
            energy: 0,
            power: 0.,
            save: 0,
            reload: 0,
            nudge: 0,
            combo: 0,
            multiball: false,
            frame: 0,
            battle: Battle::new(1, 100.),
            metrics: Metrics {
                max_multiplier: 1,
                ..Default::default()
            },
            modules: Modules::default(),
            offers: vec![],
            rng,
            last: Input::default(),
            next_ball: 2,
            events: vec![],
        }
    }
    pub fn set_pull(&mut self, power: f32) {
        if self.phase == Phase::Battle && self.balls.first().is_some_and(|b| b.mode == Mode::Ready)
        {
            self.power = power.clamp(0., 1.);
            self.last.plunge = true;
        }
    }
    pub fn choose(&mut self, slot: usize) -> bool {
        if self.phase != Phase::Upgrade || slot >= self.offers.len() {
            return false;
        }
        self.modules.0[self.offers[slot] as usize] += 1;
        self.offers.clear();
        self.wave += 1;
        self.phase = Phase::Battle;
        self.battle = Battle::new(self.wave, self.battle.camp_hp);
        true
    }
    pub fn step(&mut self, input: Input) -> &[Event] {
        self.events.clear();
        if self.phase != Phase::Battle {
            return &self.events;
        }
        self.frame += 1;
        for (idx, down, prev) in [
            (0, input.left, self.last.left),
            (1, input.right, self.last.right),
        ] {
            if down && !prev {
                if idx == 0 {
                    self.lanes.rotate_left(1)
                } else {
                    self.lanes.rotate_right(1)
                }
                self.emit("Clack", PIVOTS[idx], None);
            }
        }
        if input.nudge && !self.last.nudge && self.nudge == 0 {
            self.nudge = 150;
            for b in &mut self.balls {
                if b.mode == Mode::Free {
                    b.vel = b.vel + vec2(if b.p.x < 193. { 76. } else { -76. }, -124.)
                }
            }
        } else {
            self.nudge = self.nudge.saturating_sub(1);
        }
        self.save = self.save.saturating_sub(1);
        if self.reload > 0 {
            self.reload -= 1;
            if self.reload == 0 {
                let b = self.fresh();
                self.balls.push(b);
            }
        }
        if self.balls.first().is_some_and(|b| b.mode == Mode::Ready) {
            if input.plunge {
                self.power = input.drag.unwrap_or(self.power + 1. / 48.).clamp(0., 1.);
                self.balls[0].p.y = FEED.y + 22. * self.power;
            } else if self.last.plunge {
                self.balls[0].launch(self.power);
                self.save = 300;
                self.power = 0.;
                self.emit("Plunge", FEED, None);
            }
        }
        self.last = input;
        let mut hits = Vec::new();
        for _ in 0..4 {
            let old = self.lift;
            self.lift = lift_flippers(old, input.left, input.right);
            let n = self.balls.len();
            for i in 0..n {
                self.balls[i].step(
                    old,
                    self.lift,
                    self.lock_lit && !self.multiball,
                    self.drops,
                    self.modules[Module::Tungsten],
                    &mut hits,
                );
                for h in hits.drain(..) {
                    self.handle(i, h);
                }
            }
            let old_count = self.balls.len();
            self.balls.retain(|b| b.p.y < 508.);
            if self.balls.len() < old_count {
                self.drain(old_count - self.balls.len());
            }
        }
        self.battle.step(self.wave, &mut self.rng);
        if self.battle.camp_hp <= 0. {
            self.phase = Phase::Defeat
        } else if self.battle.remaining == 0 && self.battle.outpost_hp <= 0. {
            if self.wave == 5 {
                self.phase = Phase::Victory
            } else {
                self.phase = Phase::Upgrade;
                let mut pool = Module::ALL;
                for i in 0..3 {
                    let j = i + self.rng.below((9 - i) as u32) as usize;
                    pool.swap(i, j);
                }
                self.offers = pool[..3].to_vec();
            }
        }
        &self.events
    }
    fn fresh(&mut self) -> Ball {
        let b = Ball::new(self.next_ball);
        self.next_ball += 1;
        b
    }
    fn emit(&mut self, kind: &'static str, from: Vec2, to: Option<f32>) {
        self.events.push(Event {
            kind,
            from,
            to: to.map(|x| vec2(x, GROUND - 12.)),
        });
    }
    fn set_multiplier(&mut self, level: u8) {
        if level == self.multiplier {
            return;
        }
        let ratio = UNIT_SCALE[level as usize - 1] / UNIT_SCALE[self.multiplier as usize - 1];
        for unit in self.battle.units.iter_mut().filter(|u| u.ally) {
            unit.hp *= ratio;
            unit.max_hp *= ratio;
            unit.atk *= ratio;
        }
        self.multiplier = level;
        self.metrics.max_multiplier = self.metrics.max_multiplier.max(level);
    }
    fn unit(&mut self, kind: Kind, x: f32) {
        let scale = UNIT_SCALE[self.multiplier as usize - 1]
            * (1. + 0.25 * self.modules[Module::Tungsten] as f32);
        self.battle.spawn(kind, x, scale, &self.modules);
        self.metrics.units += 1;
    }
    fn handle(&mut self, ball: usize, h: Hit) {
        match h {
            Hit::Flip(i) => self.emit("Flip", tip(i, self.lift[i]), None),
            Hit::Lane(i, launch) => {
                self.lanes[i] = true;
                if self.lanes.iter().all(|&lit| lit) {
                    self.set_multiplier((self.multiplier + 1).min(4));
                    self.lanes = [false; 3];
                    self.emit("Multiplier", LANES[i], Some(CAMP));
                }
                if launch && self.flashing == i {
                    for _ in 0..2 {
                        self.unit(Kind::Elite, CAMP + 12.);
                    }
                    self.metrics.skills += 1;
                    self.emit("Skill", LANES[i], Some(CAMP + 12.));
                } else {
                    self.emit("Lane", LANES[i], None);
                }
                if launch {
                    self.flashing = self.rng.below(3) as usize;
                }
            }
            Hit::Pop(i) => {
                self.metrics.bumpers += 1;
                self.combo += 1;
                let extra = if self.metrics.bumpers.is_multiple_of(3) {
                    self.modules[Module::Twin]
                } else {
                    0
                };
                for _ in 0..=extra {
                    self.unit(Kind::Vanguard, CAMP + 12.);
                }
                self.emit("Pop", POPS[i], Some(CAMP + 12.));
            }
            Hit::Ramp => {
                self.metrics.ramps += 1;
                let x = (self.battle.frontline() - 28.).clamp(CAMP + 24., OUTPOST - 80.);
                self.unit(Kind::Knight, x);
                let fire = self.modules[Module::Fire];
                if fire > 0 {
                    self.battle
                        .blast(x, 94., 18. * fire as f32, 180 * fire as u16);
                }
                for _ in 0..self.modules[Module::Sapper] {
                    self.unit(Kind::Sapper, CAMP + 12.);
                    self.emit("Sapper", RAMP, Some(CAMP + 12.));
                }
                self.emit("Ramp", RAMP, Some(x));
            }
            Hit::Orbit => {
                self.metrics.orbits += 1;
                self.unit(Kind::Ranger, CAMP + 6.);
                self.emit("Orbit", ORBIT, Some(CAMP + 6.));
            }
            Hit::Drop(i) => {
                if self.drops[i] {
                    return;
                }
                self.drops[i] = true;
                self.emit("Drop", DROPS[i], None);
                let count = self.drops.iter().filter(|&&lit| lit).count();
                if count >= 2 && self.modules[Module::Overload] > 0 && !self.lock_lit {
                    self.lock_lit = true;
                    self.emit("Lit", DROPS[i], None);
                }
                if count == 3 {
                    self.drops = [false; 3];
                    self.lock_lit = true;
                    self.metrics.barrages += 1;
                    self.battle.blast(
                        OUTPOST,
                        OUTPOST - CAMP + 30.,
                        42. * (1. + 0.6 * self.modules[Module::Overload] as f32),
                        0,
                    );
                    self.emit("Barrage", DROPS[i], Some(OUTPOST - 50.));
                    self.emit("Lit", LOCK, None);
                }
            }
            Hit::Lock => {
                self.lock_lit = false;
                self.emit("Charge", LOCK, None);
            }
            Hit::Eject => {
                let carnival = self.modules[Module::Carnival];
                self.balls[ball].free(LOCK, vec2(140., 120.));
                let target = if carnival > 0 { 4 } else { 3 };
                while self.balls.len() < target {
                    let mut b = self.fresh();
                    let k = self.balls.len() as f32;
                    b.free(LOCK, vec2(90. + 85. * k, -160. + 62. * k));
                    self.balls.push(b);
                }
                if carnival > 0 {
                    self.save = 480 + 60 * (carnival as u16 - 1);
                }
                self.multiball = true;
                self.metrics.multiballs += 1;
                self.emit("Multi", LOCK, Some(CAMP));
            }
            Hit::Sling(at) => {
                self.energy += 20;
                if self.energy >= 100 {
                    self.energy = 0;
                    self.battle.pulse();
                    self.emit("Pulse", at, Some(CAMP));
                } else {
                    self.emit("Sling", at, None);
                }
            }
        }
    }
    fn drain(&mut self, count: usize) {
        self.emit("Drain", vec2(190., 494.), None);
        if self.save > 0 {
            for _ in 0..count {
                let mut b = self.fresh();
                b.launch(0.5);
                self.balls.push(b);
            }
        } else {
            self.metrics.drains += count as u32;
        }
        if self.balls.is_empty() {
            self.set_multiplier(1);
            self.combo = 0;
            self.reload = 150;
        }
        if self.balls.len() <= 1 {
            self.multiball = false
        }
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
