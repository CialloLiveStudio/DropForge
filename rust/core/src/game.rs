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
    Bumper,
    Spore,
    Furnace,
    Ramp,
    Mortar,
    Frost,
    Targets,
    Ward,
    Prism,
    Sling,
    Mine,
    Magnet,
}
impl Module {
    pub const ALL: [Self; 12] = [
        Self::Bumper,
        Self::Spore,
        Self::Furnace,
        Self::Ramp,
        Self::Mortar,
        Self::Frost,
        Self::Targets,
        Self::Ward,
        Self::Prism,
        Self::Sling,
        Self::Mine,
        Self::Magnet,
    ];
    pub fn bay(self) -> usize {
        self as usize / 3
    }
    pub fn kind(self) -> Kind {
        use Kind::*;
        [
            Vanguard, Slime, Golem, Knight, Bombardier, Mage, Ranger, Paladin, Raider, Runner,
            Sapper, Warden,
        ][self as usize]
    }
    pub fn affix(self) -> u16 {
        1 << [0, 2, 8, 1, 3, 5, 4, 6, 7, 9, 3, 1][self as usize]
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Modules(pub [Module; 4]);
impl Default for Modules {
    fn default() -> Self {
        Self([Module::Bumper, Module::Ramp, Module::Targets, Module::Sling])
    }
}
#[derive(Clone, Copy, Debug, Serialize, Default)]
pub struct Metrics {
    pub units: u32,
    pub heroes: u32,
    pub meteors: u32,
    pub tier_sum: u32,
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
    pub flash: [u8; 4],
    pub contacts: [Vec2; 4],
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
            flash: [0; 4],
            contacts: [Vec2::default(); 4],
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
        let m = self.offers[slot];
        self.modules.0[m.bay()] = m;
        self.flash = [0; 4];
        if m.bay() == 2 {
            self.drops = [false; 3];
            self.lock_lit = false;
        }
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
        for f in &mut self.flash {
            *f = f.saturating_sub(1);
        }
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
                self.save = 240;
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
                self.balls[i].hardware = self.modules.0.map(|m| (m as usize % 3) as u8);
                self.balls[i].step(old, self.lift, self.lock_lit, self.drops, 0, &mut hits);
                for h in hits.drain(..) {
                    self.handle(i, h);
                }
            }
            let mut i = 0;
            while i < self.balls.len() {
                if self.balls[i].shadow == 1 {
                    self.balls.remove(i);
                } else if self.balls[i].p.y >= 508. {
                    let ball = self.balls.remove(i);
                    self.drain(ball);
                } else {
                    self.balls[i].shadow = self.balls[i].shadow.saturating_sub(1);
                    i += 1;
                }
            }
            self.multiball = self.balls.len() > 1;
            if self.balls.is_empty() && self.reload == 0 {
                self.reload = 120;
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
                let mut pool: Vec<_> = Module::ALL
                    .into_iter()
                    .filter(|m| !self.modules.0.contains(m))
                    .collect();
                for i in 0..3 {
                    let j = i + self.rng.below((pool.len() - i) as u32) as usize;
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
        for unit in self
            .battle
            .units
            .iter_mut()
            .filter(|u| u.ally && u.tier == 0)
        {
            unit.hp *= ratio;
            unit.max_hp *= ratio;
            unit.atk *= ratio;
        }
        self.multiplier = level;
        self.metrics.max_multiplier = self.metrics.max_multiplier.max(level);
    }
    fn unit(&mut self, kind: Kind, x: f32) {
        let scale =
            UNIT_SCALE[self.multiplier as usize - 1] * if kind == Kind::Elite { 2.2 } else { 0.75 };
        self.battle.spawn(kind, x, scale, &self.modules);
        self.metrics.units += 1;
    }
    fn handle(&mut self, ball: usize, h: Hit) {
        match h {
            Hit::Flip(i) => {
                self.battle.intercept = (self.battle.intercept + 1).min(3);
                self.emit("Flip", tip(i, self.lift[i]), None);
            }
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
                self.module_hit(ball, 0, POPS[i], None);
            }
            Hit::Ramp => {
                self.metrics.ramps += 1;
                self.module_hit(ball, 1, RAMP, None);
            }
            Hit::Orbit => {
                self.metrics.orbits += 1;
                self.emit("Orbit", ORBIT, None);
            }
            Hit::Drop(i) => {
                if !self.drops[i] {
                    self.module_hit(ball, 2, DROPS[i], Some(i));
                }
            }
            Hit::Sling(at) => self.module_hit(ball, 3, at, None),
            Hit::Meteor => {
                let b = self.fresh();
                let old = std::mem::replace(&mut self.balls[ball], b);
                let x = self.battle.densest();
                self.hero(&old, x, true);
                self.balls[ball].launch(0.55);
                self.reload = 0;
            }
            Hit::Lock => {
                self.lock_lit = false;
                self.emit("Charge", LOCK, None);
            }
            Hit::Eject => {
                self.balls[ball].free(LOCK, vec2(140., 120.));
                let target = 3;
                while self.balls.len() < target {
                    let mut b = self.fresh();
                    let k = self.balls.len() as f32;
                    b.free(LOCK, vec2(90. + 85. * k, -160. + 62. * k));
                    self.balls.push(b);
                }
                self.multiball = true;
                self.metrics.multiballs += 1;
                self.emit("Multi", LOCK, Some(CAMP));
            }
        }
    }
    fn module_hit(&mut self, i: usize, bay: usize, at: Vec2, target: Option<usize>) {
        let m = self.modules.0[bay];
        let b = &mut self.balls[i];
        if b.hit_delay > 0 {
            return;
        }
        b.hit_delay = 29;
        b.points = b.points.saturating_add(1);
        b.traits |= m.affix();
        self.flash[bay] = 14;
        self.contacts[bay] = at;
        self.combo += 1;
        let x = screen_x(at.x);
        self.unit(m.kind(), x);
        let u = self.battle.units.last_mut().unwrap();
        u.fall = 30;
        u.origin_y = screen_y(at.y);
        u.traits = m.affix();
        self.emit(["Pop", "Ramp", "Drop", "Sling"][bay], at, Some(x));
        match m {
            Module::Bumper => self.metrics.bumpers += 1,
            Module::Furnace => self.balls[i].capture(at),
            Module::Mortar => {
                let x = self
                    .battle
                    .units
                    .iter()
                    .filter(|u| !u.ally)
                    .map(|u| u.x)
                    .max_by(f32::total_cmp)
                    .unwrap_or(OUTPOST);
                self.battle.shots.push(Shot {
                    from: screen_x(at.x),
                    to: x,
                    ally: true,
                    ticks: 12,
                    fan: 1,
                });
                self.battle.blast(x, 65., 24., 0);
            }
            Module::Frost => {
                let x = self.battle.frontline();
                for u in &mut self.battle.units {
                    if !u.ally && (u.x - x).abs() < 70. {
                        u.chill = 150;
                    }
                }
            }
            Module::Ward => self.battle.camp_hp = (self.battle.camp_hp + 3.).min(100.),
            Module::Prism if self.balls.len() < 3 => {
                let mut b = self.fresh();
                b.free(at, vec2(180., -300.));
                b.shadow = 840;
                self.balls.push(b);
            }
            Module::Sling => {
                self.energy += 20;
                if self.energy >= 100 {
                    self.energy = 0;
                    self.battle.pulse();
                }
            }
            Module::Magnet => {
                self.balls[i].vel = vec2(if at.x < 193. { 90. } else { -90. }, -260.);
                if let Some(u) = self
                    .battle
                    .units
                    .iter_mut()
                    .filter(|u| u.ally)
                    .max_by(|a, b| a.x.total_cmp(&b.x))
                {
                    u.shield = 120;
                }
            }
            _ => {}
        }
        if let Some(j) = target {
            self.drops[j] = true;
            if self.drops == [true; 3] {
                self.drops = [false; 3];
                self.lock_lit = true;
                if m == Module::Targets {
                    self.battle.blast(OUTPOST, OUTPOST - CAMP + 30., 42., 0);
                    self.metrics.barrages += 1;
                }
                if m == Module::Ward {
                    self.battle.pulse();
                }
            }
        }
    }
    fn hero(&mut self, b: &Ball, x: f32, meteor: bool) {
        let tier = b.tier();
        self.battle
            .spawn(Kind::Elite, x, [1., 1.5, 2.2, 3.2][tier - 1], &self.modules);
        let u = self.battle.units.last_mut().unwrap();
        u.tier = tier as u8;
        u.traits = b.traits;
        u.fall = 30;
        u.origin_y = if meteor { screen_y(POD.y) } else { 374. };
        u.meteor = meteor;
        self.metrics.heroes += 1;
        self.metrics.tier_sum += tier as u32;
        if meteor {
            self.metrics.meteors += 1;
            self.emit("Meteor", POD, Some(x));
        }
    }
    fn drain(&mut self, mut b: Ball) {
        self.emit("Drain", b.p, None);
        if self.save > 0 {
            b.p = FEED;
            b.launch(0.5);
            self.balls.push(b);
            return;
        }
        let x = if b.p.x < 55. {
            CAMP + 36.
        } else if b.p.x > 328. {
            OUTPOST - 44.
        } else {
            self.battle.frontline().min(600.)
        };
        self.hero(&b, x, false);
        self.metrics.drains += 1;
        self.set_multiplier(1);
        self.combo = 0;
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;

pub fn screen_x(x: f32) -> f32 {
    300. + (x - 12.) * 0.9
}
pub fn screen_y(y: f32) -> f32 {
    6. + (y - 48.) * 0.8
}
