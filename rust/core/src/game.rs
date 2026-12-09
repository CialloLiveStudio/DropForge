use crate::{ArcKind, CoreType, Daemon, IceKind, IceNode, Reward, ToyArc};
use crate::{battle::*, forge::*};
use serde::Serialize;
mod cyberware;
mod round;
pub use round::*;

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
    pub fn class(self) -> crate::Ultimate {
        use crate::Ultimate::*;
        [
            Jaunt, Slam, Slam, Beam, Beam, Frost, Dome, Dome, Venom, Slam, Jaunt, Frost,
        ][self as usize]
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
    pub rounds: u32,
    pub revives: u32,
    pub interrupts: u32,
    pub cores: u32,
    pub daemons: u32,
    pub overclocks: u32,
    pub ice_cleared: u32,
    pub stacks: u32,
    pub strikes: u32,
    pub banks: u32,
    pub chevrons: u32,
    pub surges: u32,
    pub spins: u32,
    pub post_saves: u32,
    pub drains: u32,
    pub ramps: u32,
    pub orbits: u32,
    pub multiballs: u32,
    pub max_multiplier: u8,
    pub bumpers: u32,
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
    /// Front is the next paid launch. Rotate only when the plunger releases.
    pub core_queue: std::collections::VecDeque<CoreType>,
    pub daemons: u8,
    pub rewards: Vec<Reward>,
    pub ice: [Option<IceNode>; 3],
    pub frenzy_frames: u16,
    pub stack_frames: u16,
    pub burnout_frames: u16,
    pub arcs: Vec<ToyArc>,
    bumper_parity: bool,
    pub phase: Phase,
    pub wave: usize,
    pub balls: Vec<Ball>,
    pub lift: [f32; 3],
    pub lanes: [bool; 3],
    pub spotlight: u8,
    pub surge_age_left: u8,
    pub flashing: usize,
    pub drops: [bool; 3],
    pub lock_lit: bool,
    pub multiplier: u8,
    pub energy: u8,
    pub power: f32,
    pub save: u16,
    pub reload: u16,
    pub plunger_ball_ready: bool,
    pub new_ball_alert_timer: u32,
    pub ammo_reload_just_triggered: bool,
    pub magazine: std::collections::VecDeque<Ammo>,
    pub emergency: u16,
    pub milestones: u8,
    pub embers: Vec<(Vec2, u8)>,
    pub kicker_flash: u8,
    pub feedback: Vec<(f32, u8, Ammo)>,
    pub post_timer: u16,
    post_hits: u8,
    pub kickback: bool,
    pub gate_angle: f32,
    pub spinner_angle: f32,
    pub spinner_speed: f32,
    spin_travel: f32,
    spin_owner: u32,
    pub nudge: u16,
    pub combo: u32,
    pub multiball: bool,
    pub frame: u32,
    pub round: Round,
    pub battle: Battle,
    pub metrics: Metrics,
    pub effects: Vec<CabinetEffect>,
    pub selected_ball: u32,
    pub flash: [u8; 4],
    pub contacts: [Vec2; 4],
    pub modules: Modules,

    #[serde(skip)]
    rng: Rng,
    #[serde(skip)]
    last: Input,
    #[serde(skip)]
    next_ball: u32,
    #[serde(skip)]
    events: Vec<Event>,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let flashing = rng.below(3) as usize;
        let mut core_queue = std::collections::VecDeque::from(CoreType::CYCLE);
        core_queue.rotate_left((seed % 4) as usize);
        let mut first = Ball::new(1);
        first.core = core_queue[0];
        let mut game = Self {
            round: Round::default(),
            core_queue,
            daemons: 0,
            rewards: vec![],
            ice: [None; 3],
            frenzy_frames: 0,
            stack_frames: 0,
            burnout_frames: 0,
            arcs: vec![],
            bumper_parity: false,
            phase: Phase::Battle,
            wave: 1,
            balls: vec![first],
            lift: [0.; 3],
            lanes: [false; 3],
            spotlight: 1 << (seed % 5) | 1 << ((seed % 5 + 2) % 5),
            surge_age_left: 0,
            flashing,
            drops: [false; 3],
            lock_lit: false,
            multiplier: 1,
            energy: 0,
            power: 0.,
            save: 0,
            reload: 0,
            plunger_ball_ready: true,
            new_ball_alert_timer: 0,
            ammo_reload_just_triggered: true,
            magazine: [Ammo::Standard; 3].into(),
            emergency: 0,
            milestones: 0,
            feedback: vec![],
            embers: vec![],
            kicker_flash: 0,
            post_timer: 0,
            post_hits: 0,
            kickback: true,
            gate_angle: 0.,
            spinner_angle: 0.,
            spinner_speed: 0.,
            spin_travel: 0.,
            spin_owner: 0,
            nudge: 0,
            combo: 0,
            multiball: false,
            frame: 0,
            battle: Battle::default(),
            metrics: Metrics {
                max_multiplier: 1,
                ..Default::default()
            },
            effects: vec![],
            selected_ball: 1,
            flash: [0; 4],
            contacts: [Vec2::default(); 4],
            modules: Modules::default(),

            rng,
            last: Input::default(),
            next_ball: 2,
            events: vec![],
        };
        game.encounter();
        game
    }
    pub(crate) fn card_ball(&self) -> Option<usize> {
        self.balls
            .iter()
            .position(|b| b.id == self.selected_ball && !b.support)
            .or_else(|| self.balls.iter().position(|b| !b.support))
    }
    pub fn set_pull(&mut self, power: f32) {
        if self.phase == Phase::Battle && self.balls.iter().any(|b| b.mode == Mode::Ready) {
            self.power = power.clamp(0., 1.);
            self.plunger_ball_ready = false;
            self.last.plunge = true;
        }
    }
    pub fn choose(&mut self, slot: usize) -> bool {
        if self.phase != Phase::Upgrade || slot >= self.rewards.len() {
            return false;
        }
        if let Some(&reward) = self.rewards.get(slot) {
            self.apply_reward(reward);
        }
        self.rewards.clear();
        self.ice = [None; 3];

        self.wave += 1;
        self.phase = Phase::Battle;
        self.milestones = 0;
        self.encounter();
        self.chamber();
        true
    }
    pub fn step(&mut self, input: Input) -> &[Event] {
        self.events.clear();
        if self.phase != Phase::Battle {
            return &self.events;
        }
        self.ammo_reload_just_triggered = self.frame == 0;
        if self.ammo_reload_just_triggered {
            self.emit("BallReady", FEED, None);
        }
        if self.plunger_ball_ready {
            self.new_ball_alert_timer += 1;
        }
        self.effects.retain_mut(|fx| {
            fx.age += 1;
            fx.age
                < if matches!(
                    fx.kind,
                    Impact::Death
                        | Impact::Ultimate
                        | Impact::Shatter
                        | Impact::Jackpot
                        | Impact::DropFlight
                ) {
                    48
                } else {
                    18
                }
        });
        self.frame += 1;
        self.tick_effect_timers();
        let resolving = self.round.phase == BattlePhase::Resolution;
        if resolving && self.balls.is_empty() {
            self.nudge = self.nudge.saturating_sub(1);
            self.last = input;
            self.resolve_frame();
            return &self.events;
        }
        if self
            .balls
            .iter()
            .any(|b| !b.support && b.mode != Mode::Ready)
        {
            self.round.active_frames += 1;
            self.bridge_motion(self.round.time_scale());
            self.tick_cyberware();
        }
        self.surge_age_left = self.surge_age_left.saturating_sub(1);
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
        self.kicker_flash = self.kicker_flash.saturating_sub(1);
        self.post_timer = self.post_timer.saturating_sub(1);
        self.feedback.retain_mut(|(_, age, _)| {
            *age += 1;
            *age < 54
        });
        let waiting = self.balls.iter().position(|b| b.mode == Mode::Ready);
        let fire = input.plunge && !self.last.plunge && input.drag.is_none();
        let swivel = self.balls.iter().position(|b| b.mode == Mode::Swivel);
        if !resolving
            && fire
            && let Some(i) = swivel
        {
            self.balls[i].fire_swivel();
            self.handle(i, Hit::SwivelFire);
        }
        if let Some(i) = waiting
            && self.balls[i].mode == Mode::Ready
            && self.reload == 0
        {
            if input.plunge {
                self.plunger_ball_ready = false;
                self.power = input.drag.unwrap_or(self.power + 1. / 48.).clamp(0., 1.);
                self.balls[i].p.y = FEED.y + 22. * self.power;
            } else if self.last.plunge {
                self.spend_core();
                self.balls[i].launch(self.power);
                self.save = 0;
                self.power = 0.;
                self.emit("Plunge", FEED, None);
            }
        }
        self.last = input;
        let mut hits = Vec::new();
        for _ in 0..4 {
            self.spin();
            self.gate_angle =
                (self.gate_angle + (if self.lock_lit { 0.03 } else { -0.03 })).clamp(0., 1.);
            let old = self.lift;
            self.lift = lift_flippers(old, input.left, input.right);
            let n = self.balls.len();

            for i in 0..n {
                self.balls[i].trauma_active = self.round.trauma_hits > 0;
                self.balls[i].ice_mask = self.ice_mask();
                self.balls[i].post = self.post_timer > 0;
                self.balls[i].kicker = self.kickback;
                self.balls[i].gate_angle = self.gate_angle;
                self.balls[i].hardware = self.modules.0.map(|m| (m as usize % 3) as u8);
                self.balls[i].step(old, self.lift, self.lock_lit, self.drops, 0, &mut hits);
                for h in hits.drain(..) {
                    if self.round.phase == BattlePhase::BulletTime {
                        self.handle(i, h);
                    } else if h == Hit::Eject {
                        self.balls[i].free(LOCK, vec2(140., 120.));
                    }
                }
            }
            let mut i = 0;
            while i < self.balls.len() {
                if self.balls[i].support && self.balls[i].shadow <= 1 {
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
            self.refresh_stack();
            if self.round.phase == BattlePhase::Resolution && !resolving {
                break;
            }
        }
        if resolving {
            self.resolve_frame();
        }
        &self.events
    }
    pub fn showcase_scene(&mut self, scene: u8) {
        *self = Self::new(u64::from(scene));
        self.wave = match scene {
            40 => 2,
            41 | 42 => 3,
            43 => 5,
            _ => 1 + usize::from(scene) % 5,
        };
        self.encounter();
        if !(40..=43).contains(&scene) {
            return;
        }
        // Stage the table; the replay advances ordinary ticks through each combat beat.
        self.round.active_frames = 438;
        self.round.charges = [3, 4, 2, 3];
        let lock_x = match scene {
            40 => 532.,
            42 => 162.,
            _ => 402.,
        };
        for _ in 0..3 {
            self.round.impact(lock_x);
        }
        self.daemons = Daemon::ArcJump.bit() | Daemon::ShieldCounter.bit();
        self.balls[0].free(vec2(209., 353.), vec2(285., -190.));
        self.plunger_ball_ready = false;
        self.spend_core();
        if scene == 42 {
            self.battle.units[3].hp = 0.;
            self.round.trauma_hits = 2;
            let bomb = IceKind::LogicBomb;
            self.ice[bomb as usize] = Some(IceNode::new(bomb));
            self.spawn_support(CoreType::NanoSplit, bomb.center(), vec2(-90., 210.), 180);
        }
        // Keep an interruptible telegraph alive through the slash sequence.
        let e = &mut self.battle.units[5];
        e.intent_interruptible = true;
        e.intent_kind = Intent::Ultimate;
        e.intent_dmg = 96.;
        if matches!(scene, 41 | 43) {
            if scene == 43 {
                self.round.charges = [5; 4];
            }
            let mut main = self.balls.remove(0);
            main.p.x = 221.;
            self.drain(main);
        }
    }

    fn spend_core(&mut self) {
        self.magazine.rotate_left(1);
        self.core_queue.rotate_left(1);
        self.metrics.cores += 1;
    }
    fn chamber(&mut self) {
        if self.reload != 0 || self.balls.iter().any(|b| !b.support) {
            return;
        }
        if let Some(&ammo) = self.magazine.front() {
            self.emergency = 0;
            let mut b = self.fresh();
            b.core = self.core_queue[0];
            b.ammo = ammo;
            match ammo {
                Ammo::Gold => b.points = 5,
                Ammo::Flame => b.traits = 1024,
                _ => {}
            }
            self.balls.push(b);
            self.plunger_ball_ready = true;
            self.new_ball_alert_timer = 0;
            self.ammo_reload_just_triggered = true;
            self.emit("BallReady", FEED, None);
        }
    }
    fn spin(&mut self) {
        use std::f32::consts::TAU;
        let previous = (self.spin_travel / TAU) as u32;
        let arc = (self.spinner_speed * DT).min((10. * TAU - self.spin_travel).max(0.));
        self.spinner_angle = (self.spinner_angle + arc) % TAU;
        self.spin_travel += arc;
        self.spinner_speed *= 0.992;
        let turns = (self.spin_travel / TAU) as u32;
        if turns > previous {
            self.metrics.spins += 1;
            self.emit("Spinner", SPINNER, None);
            if turns.is_multiple_of(2)
                && let Some(b) = self.balls.iter_mut().find(|b| b.id == self.spin_owner)
            {
                b.points = b.points.saturating_add(1);
            }
        }
    }
    fn fresh(&mut self) -> Ball {
        let mut b = Ball::new(self.next_ball);
        b.core = self.core_queue[self.balls.len() % self.core_queue.len()];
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
        self.multiplier = level;
        self.metrics.max_multiplier = self.metrics.max_multiplier.max(level);
    }
    fn effect(&mut self, kind: Impact, from: Vec2, x: f32) {
        self.effects.push(CabinetEffect {
            kind,
            from,
            x,
            age: 0,
        });
    }
    fn strike(&mut self, kind: Impact, from: Vec2) {
        let x = deployment_x(from.x);
        let damage = if kind == Impact::Heavy { 4. } else { 1. };
        if let Some(i) = self.enemy_target(screen_x(from.x)) {
            self.battle.units[i].hp -= damage * self.orbital_multiplier();
        }
        self.effect(kind, from, x);
        self.metrics.strikes += 1;
        if kind == Impact::Heavy {
            self.emit("Barrage", from, Some(x));
        }
    }
    fn handle(&mut self, ball: usize, h: Hit) {
        match h {
            Hit::Ice(kind) => self.hit_ice(ball, kind),
            Hit::Boost => {
                self.bind(ball, 2, 2, POD);
                self.emit("BoostEjector", POD, None);
                self.effect(Impact::Pulse, POD, deployment_x(POD.x));
            }
            Hit::Trauma => self.revive_hit(ball),
            Hit::SwivelFire => {
                self.bind(ball, 1, 2, SWIVEL);
                self.emit("Cannon", SWIVEL, None);
                self.strike(Impact::Heavy, SWIVEL);
            }
            Hit::Chevron(i) => {
                let lit = self.lit_lanes() & (1 << i) != 0;
                let b = &mut self.balls[ball];
                b.points = b.points.saturating_add(if lit { 2 } else { 1 });
                if lit {
                    self.toy_hit(ball, CHEVRONS[i]);

                    self.strike(Impact::Pulse, CHEVRONS[i]);
                    self.metrics.chevrons += 1;
                    self.set_multiplier((self.multiplier + 1).min(4));
                    let next = (i + 1 + self.rng.below(4) as usize) % 5;
                    self.spotlight = 1 << next;
                    if self.metrics.chevrons.is_multiple_of(2) {
                        let second = (next + 2) % 5;
                        let second = if second == i {
                            (second + 1) % 5
                        } else {
                            second
                        };
                        self.spotlight |= 1 << second;
                    }
                    self.emit("Chevron", CHEVRONS[i], None);
                    if self.metrics.chevrons.is_multiple_of(3) {
                        for b in &mut self.balls {
                            b.points = b.points.saturating_add(2);
                        }
                        self.metrics.surges += 1;
                        self.surge_age_left = 60;
                        self.strike(Impact::Heavy, CHEVRONS[i]);

                        self.emit("Surge", CHEVRONS[i], Some(CAMP));
                    }
                }
            }
            Hit::FlipperTouch => self.balls[ball].streak = 0,
            Hit::Flip(i) => {
                self.emit("Flip", tip(i, self.lift[i]), None);
            }
            Hit::Lane(i, launch) => {
                self.lanes[i] = true;
                if self.lanes.iter().all(|&lit| lit) {
                    self.set_multiplier((self.multiplier + 1).min(4));
                    self.post_timer = if self.has(Daemon::NoSafetyOverdrive) {
                        0
                    } else {
                        POST_TICKS
                    };
                    self.lanes = [false; 3];
                    self.emit("Multiplier", LANES[i], Some(CAMP));
                }
                if launch && self.flashing == i && self.balls[ball].accurate_launch() {
                    self.round.skill_shot = true;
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
                self.round.bumpers += 1;
                self.bind(
                    ball,
                    3,
                    u16::from(self.round.bumpers.is_multiple_of(2)),
                    POPS[i],
                );
                self.cabinet_hit(0, POPS[i]);
                self.arc_jump(ball, POPS[i]);
            }
            Hit::Ramp => {
                if self.balls[ball].mode == Mode::Ramp {
                    self.metrics.ramps += 1;
                }
                self.bind(ball, 1, 1, RAMP);
                self.cabinet_hit(1, RAMP);
            }
            Hit::Orbit => {
                self.bind(ball, 2, 1, ORBIT);
                self.metrics.orbits += 1;
                self.emit("Orbit", ORBIT, None);
            }
            Hit::Drop(i) => {
                if !self.drops[i] {
                    self.drops[i] = true;
                    let clear = self.drops == [true; 3];
                    self.bind(ball, 0, if clear { 3 } else { 1 }, DROPS[i]);
                    self.cabinet_hit(2, DROPS[i]);
                    if clear {
                        self.metrics.banks += 1;
                        self.lock_lit = true;
                        self.drops = [false; 3];
                        self.shatter_split();
                    }
                }
            }
            Hit::Sling(at) => {
                self.toy_hit(ball, at);
                self.cabinet_hit(3, at);
            }
            Hit::Spinner(speed) => {
                self.toy_hit(ball, SPINNER);
                self.spinner_speed = (speed * 0.18).min(155.);
                self.spin_travel = 0.;
                self.spin_owner = self.balls[ball].id;
            }
            Hit::Kickback => {
                self.kickback = false;
                self.kicker_flash = 12;
                self.emit("Kickback", vec2(32., 465.), None);
            }
            Hit::PostSave => self.metrics.post_saves += 1,
            Hit::SaucerReward => {
                self.toy_hit(ball, SAUCER);

                self.kickback = true;
                self.balls[ball].points = self.balls[ball].points.saturating_add(3);
            }
            Hit::Lock => {
                self.lock_lit = false;
                self.emit("Charge", LOCK, None);
            }
            Hit::Eject => {
                self.balls[ball].free(LOCK, vec2(140., 120.));
                let target = 3;
                while self.balls.len() < target {
                    let k = self.balls.len() as f32;
                    self.spawn_support(
                        CoreType::NanoSplit,
                        LOCK,
                        vec2(90. + 85. * k, -160. + 62. * k),
                        1560,
                    );
                }
                self.multiball = true;
                self.metrics.multiballs += 1;
                self.emit("Multi", LOCK, Some(CAMP));
            }
        }
    }
    fn cabinet_hit(&mut self, bay: usize, at: Vec2) {
        self.flash[bay] = 14;
        self.contacts[bay] = at;
        self.emit(["Pop", "Ramp", "Drop", "Sling"][bay], at, None);
        self.post_hits += 1;
        if self.post_hits >= 6 {
            self.post_hits = 0;
            if !self.has(Daemon::NoSafetyOverdrive) {
                self.post_timer = POST_TICKS;
            }
        }
    }
    fn drain(&mut self, b: Ball) {
        if b.support {
            return;
        }
        self.round.impact(screen_x(b.p.x));
        self.round.phase = BattlePhase::Resolution;
        self.round.multiplier =
            self.orbital_multiplier()
                .max(if self.stack_frames > 0 { 3. } else { 1. });
        self.round.heavy = b.core == CoreType::GorillaHeavy;
        self.metrics.rounds += 1;
        self.metrics.drains += 1;
        self.emit("Drain", b.p, None);
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "game_tests_v3.rs"]
mod tests_v3;

pub const BRIDGE_SCALE: f32 = 672. / (OUTPOST - CAMP);

pub fn deployment_x(x: f32) -> f32 {
    (CAMP + (screen_x(x) - 24.) / BRIDGE_SCALE).clamp(CAMP, OUTPOST)
}
pub fn screen_y(y: f32) -> f32 {
    74. + (y - 48.) * 1.25
}

pub fn screen_x(x: f32) -> f32 {
    670. + (x - 370.) * if x > 370. { 1.14 } else { 1.8 }
}
pub fn field_x(x: f32) -> f32 {
    24. + (x - CAMP) * BRIDGE_SCALE
}
