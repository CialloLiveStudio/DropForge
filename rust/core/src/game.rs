use crate::{ArcKind, CoreType, Daemon, IceKind, IceNode, Reward, ToyArc};
use crate::{battle::*, forge::*};
use serde::Serialize;
mod cyberware;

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
    pub cores: u32,
    pub daemons: u32,
    pub overclocks: u32,
    pub ice_cleared: u32,
    pub stacks: u32,
    pub strikes: u32,
    pub crystals: u32,
    pub banks: u32,
    pub chevrons: u32,
    pub surges: u32,
    pub earned: u32,
    pub observe: u32,
    pub spins: u32,
    pub post_saves: u32,
    pub units: u32,
    pub heroes: u32,
    pub meteors: u32,
    pub manual_drops: u32,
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
    pub battle: Battle,
    pub metrics: Metrics,
    pub effects: Vec<CabinetEffect>,
    pub selected_ball: u32,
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
        let mut core_queue = std::collections::VecDeque::from(CoreType::CYCLE);
        core_queue.rotate_left((seed % 4) as usize);
        let mut first = Ball::new(1);
        first.core = core_queue[0];
        Self {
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
            battle: Battle::new(1, 100.),
            metrics: Metrics {
                max_multiplier: 1,
                ..Default::default()
            },
            effects: vec![],
            selected_ball: 1,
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
    pub fn manual_candidate(&self) -> Option<usize> {
        if self.phase != Phase::Battle {
            return None;
        }
        let i = self.card_ball()?;
        (self.balls[i].pips >= 3 && self.balls[i].mode != Mode::Deployed).then_some(i)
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
        if let Some(&reward) = self.rewards.get(slot) {
            self.apply_reward(reward);
        }
        self.rewards.clear();
        self.ice = [None; 3];
        self.offers.clear();
        self.wave += 1;
        self.phase = Phase::Battle;
        self.milestones = 0;
        self.battle.next_flag(self.wave);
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
        self.tick_cyberware();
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
        self.embers.retain_mut(|(origin, age)| {
            *age += 1;
            if *age == 20 {
                self.battle.blast(deployment_x(origin.x), 48., 12., 90);
                false
            } else {
                true
            }
        });
        self.post_timer = self.post_timer.saturating_sub(1);
        self.feedback.retain_mut(|(_, age, _)| {
            *age += 1;
            *age < 54
        });
        if self.reload > 0 {
            self.metrics.observe += 1;
            self.reload -= 1;
        } else if self.balls.is_empty() && self.magazine.is_empty() {
            self.emergency += 1;
            if self.emergency >= 600 {
                self.magazine.push_back(Ammo::Standard);
            }
        }
        self.chamber();
        let waiting = self.balls.iter().position(|b| b.mode == Mode::Ready);
        let fire = input.plunge && !self.last.plunge && input.drag.is_none();
        let swivel = self.balls.iter().position(|b| b.mode == Mode::Swivel);
        if ((input.manual_drop && !self.last.manual_drop) || fire)
            && let Some(i) = self.manual_candidate()
        {
            let b = self.balls[i].clone();
            if b.mode == Mode::Ready {
                self.spend_core();
                self.plunger_ball_ready = false;
            }
            self.hero(
                &b,
                deployment_x(b.p.x).clamp(CAMP, OUTPOST),
                DropKind::Tactical,
            );
            self.balls[i].mode = Mode::Deployed;
        } else if fire && let Some(i) = swivel {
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
                self.save = 360;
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
            let main_count = self.balls.iter().filter(|b| !b.support).count();
            for i in 0..n {
                self.balls[i].crystals = if self.wave == 1 {
                    self.battle.crystal_mask()
                } else {
                    0
                };
                self.balls[i].ice_mask = self.ice_mask();
                self.balls[i].post = self.post_timer > 0;
                self.balls[i].kicker = self.kickback;
                self.balls[i].gate_angle = self.gate_angle;
                self.balls[i].hardware = self.modules.0.map(|m| (m as usize % 3) as u8);
                self.balls[i].step(old, self.lift, self.lock_lit, self.drops, 0, &mut hits);
                for h in hits.drain(..) {
                    self.handle(i, h);
                }
            }
            let mut i = 0;
            while i < self.balls.len() {
                if self.balls[i].mode == Mode::Deployed || self.balls[i].shadow == 1 {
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
            if self.balls.iter().filter(|b| !b.support).count() < main_count
                && self
                    .balls
                    .iter()
                    .all(|b| b.support || b.mode == Mode::Ready)
            {
                self.reload = 270;
            }
        }
        let fuses = self.battle.fuses;
        let alarm = self.battle.danger;
        let casts = self.battle.casts;
        self.battle.step(self.wave, &mut self.rng);
        if self.has(Daemon::SandyResonance) {
            for _ in casts..self.battle.casts {
                self.spawn_support(
                    CoreType::Sandevistan,
                    vec2(190., 78.),
                    vec2(220., 320.),
                    8 * 240,
                );
            }
        }
        self.refresh_stack();
        for i in 0..self.battle.merges.len() {
            let (x, target) = self.battle.merges[i];
            self.effect(Impact::Merge, vec2(field_x(x), GROUND), target);
        }
        if self.battle.casts > casts
            && self
                .battle
                .zones
                .iter()
                .any(|z| z.star >= 2 && z.left + 1 >= z.duration)
        {
            if self
                .battle
                .zones
                .iter()
                .any(|z| z.star == 3 && z.left + 1 >= z.duration)
            {
                self.emit("UltImpact", POD, None);
            }
            self.effect(Impact::Ultimate, POD, self.battle.frontline());
        }
        if self.battle.meteor_impact {
            self.emit("MeteorImpact", vec2(0., GROUND), None);
        }
        if self.battle.fuses < fuses {
            self.emit("Shock", vec2(CAMP, GROUND), None);
        }
        if self.battle.danger && (!alarm || self.frame.is_multiple_of(60)) {
            self.emit("Alarm", vec2(CAMP, GROUND), None);
        }
        for i in 0..self.battle.deaths.len() {
            let (kind, x, allied_kill, rig, ally) = self.battle.deaths[i];
            self.effect(Impact::Death, vec2(f32::from(rig), GROUND), x);
            if ally {
                if kind == Kind::Elite
                    && self.has(Daemon::NeuralRecycle)
                    && let Some(i) = self.card_ball()
                {
                    self.balls[i].pips = (self.balls[i].pips + 1).min(5);
                }
                continue;
            }
            if matches!(kind, Kind::Guard | Kind::Troll) {
                self.reward(Ammo::Standard, x);
            }
            if allied_kill && self.reload == 0 && self.balls.is_empty() && self.magazine.is_empty()
            {
                self.emergency += 36;
            }
        }
        for (i, x) in CRATES.into_iter().enumerate() {
            if self.milestones & (1 << i) == 0 && self.battle.crates[i] <= 0. {
                self.milestones |= 1 << i;
                self.reward([Ammo::Gold, Ammo::Flame][i], x);
            }
        }
        if self.emergency >= 600 && self.magazine.is_empty() {
            self.magazine.push_back(Ammo::Standard);
        }
        self.chamber();
        if self.battle.camp_hp <= 0. {
            self.phase = Phase::Defeat
        } else if self.battle.remaining == 0 {
            for _ in 0..2 {
                self.reward(Ammo::Standard, CAMP);
            }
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
                self.roll_rewards();
            }
        }
        &self.events
    }
    /// Fixed exhibit inputs run through the same landing and ultimate systems as play.
    pub fn showcase_scene(&mut self, scene: u8) {
        *self = Self::new(19);
        if (16..20).contains(&scene) {
            self.showcase_v20(u8::from(scene != 16));
            match scene {
                17 => {
                    self.balls[0].core = CoreType::Sandevistan;
                    self.balls[0].pips = 5;
                    self.balls[0].free(vec2(160., 245.), vec2(540., -260.));
                    let hero = self.battle.units.last_mut().unwrap();
                    hero.fall = 0;
                    hero.ultimate = crate::Ultimate::Jaunt;
                    hero.energy = 100.;
                }
                18 => {
                    self.daemons = Daemon::IceFeedback.bit();
                    self.ice = IceKind::ALL.map(|k| Some(IceNode::new(k)));
                    self.balls[0].free(IceKind::LogicBomb.center(), vec2(0., -120.));
                    self.spawn_support(CoreType::NanoSplit, RAMP, vec2(180., -330.), 1440);
                }
                19 => {
                    self.phase = Phase::Upgrade;
                    self.roll_rewards();
                    self.offers = vec![Module::Frost, Module::Mine, Module::Prism];
                }
                _ => {}
            }
            return;
        }
        if scene >= 12 {
            self.showcase_v20(scene - 12);
            return;
        }
        if scene >= 8 {
            self.showcase_v10(scene - 8);
            return;
        }
        if scene >= 4 {
            self.showcase_v09(scene - 4);
            return;
        }
        if scene == 0 {
            for _ in 0..15 {
                self.step(Input::default());
            }
            return;
        }
        self.balls.clear();
        self.reload = 270;
        self.plunger_ball_ready = false;
        self.wave = if scene == 3 { 5 } else { 3 };
        self.battle = Battle::new(self.wave, 86.);
        self.battle.banner = 3;
        for i in 0..9 {
            self.battle.spawn(
                [Kind::Guard, Kind::Archer, Kind::Berserker][i % 3],
                540. + 23. * i as f32,
                12.,
                &self.modules,
            );
        }
        self.battle.reserve_showcase_roster(9);
        for i in 0..7 {
            self.battle.spawn(
                [Kind::Vanguard, Kind::Knight, Kind::Ranger][i % 3],
                305. + 21. * i as f32,
                2.,
                &self.modules,
            );
        }
        let traits = match scene {
            1 => [16, 128],
            2 => [32, 64],
            _ => [8, 4],
        };
        for (i, affix) in traits.into_iter().enumerate() {
            let mut ball = Ball::new(100 + i as u32);
            ball.points = 22;
            ball.traits = affix;
            ball.class = match affix {
                16 => crate::Ultimate::Beam,
                32 => crate::Ultimate::Frost,
                64 => crate::Ultimate::Dome,
                8 => crate::Ultimate::Slam,
                4 => crate::Ultimate::Venom,
                _ => crate::Ultimate::Jaunt,
            };
            self.hero(&ball, 350. + 128. * i as f32, DropKind::Drain);
            let hero = self.battle.units.last_mut().unwrap();
            hero.fall = 0;
            let scale = if scene == 3 && i == 0 { 1.5 } else { 2.15 };
            hero.max_hp *= scale;
            hero.hp = hero.max_hp;
            hero.atk *= scale;
            hero.star = 3;
            hero.energy = 100.;
            if scene == 3 && i == 0 {
                hero.star = 2;
                hero.energy = 0.;
            }
        }
        for u in self.battle.units.iter_mut().filter(|u| !u.ally) {
            u.cooldown = 300;
        }
        if scene == 3 {
            let mut ball = Ball::new(110);
            ball.traits = 8;
            self.hero(&ball, 560., DropKind::Super);
        }
        for _ in 0..if scene == 3 {
            33
        } else if scene == 2 {
            218
        } else {
            29
        } {
            self.step(Input::default());
        }
    }

    fn showcase_v20(&mut self, index: u8) {
        self.battle.reserve_showcase_roster(self.battle.quota);
        self.wave = if index == 0 { 1 } else { 5 };
        self.frame = 120;
        for (kind, x) in [
            (Kind::Ranger, 302.),
            (Kind::Knight, 429.),
            (Kind::Hexer, 590.),
            (Kind::Guard, 505.),
        ] {
            self.battle.spawn(kind, x, 8., &self.modules);
        }
        self.battle.spawn(
            if index == 0 {
                Kind::Goblin
            } else {
                Kind::Troll
            },
            713.,
            100.,
            &self.modules,
        );
        self.balls[0].pips = 3;
        self.balls[0].class = crate::Ultimate::Beam;
        let mut card = self.balls[0].clone();
        card.free(vec2(315., 155.), Vec2::default());
        self.hero(
            &card,
            if index == 1 {
                deployment_x(card.p.x)
            } else {
                360.
            },
            DropKind::Tactical,
        );
        let hero = self.battle.units.last_mut().unwrap();
        hero.star = 2;
        hero.fall = if index == 1 { 4 } else { 0 };
        if index != 0 {
            self.balls[0].free(if index == 1 { card.p } else { DROPS[2] }, Vec2::default());
            self.plunger_ball_ready = false;
        }
        if index == 2 {
            self.battle.units[1].slash = 7;
            self.battle.units[1].veteran_rank = 1;
            self.battle.units[3].hit_flash = 4;
            self.battle.units[4].cooldown = 2;
        }
        if index == 3 {
            self.battle.units.last_mut().unwrap().energy = 100.;
            for _ in 0..26 {
                self.battle.step(5, &mut self.rng);
            }
            self.strike(Impact::Heavy, DROPS[2]);
        }
    }
    fn showcase_v10(&mut self, index: u8) {
        self.showcase_v09(if index == 3 { 3 } else { 0 });
        self.balls = vec![Ball::new(1)];
        self.plunger_ball_ready = index == 0;
        if index != 0 {
            self.balls[0].free(CRYSTALS[0], vec2(-222., 310.));
        }
        if index != 3 {
            let mut hero = Ball::new(2);
            hero.class = crate::Ultimate::Beam;
            hero.points = 10;
            self.hero(&hero, 430., DropKind::Tactical);
            let h = self.battle.units.last_mut().unwrap();
            h.fall = 0;
            h.star = 2;
            self.battle.spawn(Kind::Guard, 630., 16., &self.modules);
            if index == 1 {
                self.handle(0, Hit::Crystal(0));
                for _ in 0..5 {
                    self.step(Input::default());
                }
            }
            if index == 2 {
                self.battle
                    .units
                    .iter_mut()
                    .find(|u| u.star > 0)
                    .unwrap()
                    .energy = 100.;
                for _ in 0..26 {
                    self.step(Input::default());
                }
                self.balls[0].pips = 3;
                self.balls[0].class = crate::Ultimate::Beam;
            }
        } else {
            self.phase = Phase::Upgrade;
            self.offers = vec![Module::Frost, Module::Ward, Module::Mine];
        }
    }
    fn showcase_v09(&mut self, index: u8) {
        self.battle.reserve_showcase_roster(self.battle.quota);
        if index == 0 {
            self.battle = Battle::new(1, 100.);
            self.plunger_ball_ready = false;
            self.balls[0].free(PIVOTS[0] + vec2(-39., -32.), vec2(132., 70.));
            self.lift[0] = 1.;
            for _ in 0..75 {
                self.step(Input {
                    left: true,
                    ..Input::default()
                });
            }
            let mut descending = self.fresh();
            descending.free(vec2(192., 382.), vec2(0., 110.));
            self.balls.push(descending);
            for (kind, x) in [
                (Kind::Ranger, 327.),
                (Kind::Knight, 430.),
                (Kind::Goblin, 566.),
                (Kind::Archer, 660.),
            ] {
                self.battle.spawn(kind, x, 12., &self.modules);
            }
            return;
        }
        self.balls.clear();
        self.reload = 180;
        self.plunger_ball_ready = false;
        if index == 3 {
            self.wave = 5;
            self.battle = Battle::new(5, 100.);
            self.battle.reserve_showcase_roster(self.battle.quota);
            self.battle.spawn(Kind::Troll, OUTPOST, 152., &self.modules);
            for (kind, x) in [
                (Kind::Knight, 522.),
                (Kind::Vanguard, 488.),
                (Kind::Ranger, 360.),
                (Kind::Paladin, 400.),
            ] {
                self.battle.spawn(kind, x, 12., &self.modules);
            }
            let mut ball = Ball::new(9);
            ball.traits = 1;
            ball.points = 9;
            self.hero(&ball, 490., DropKind::Tactical);
            let hero = self.battle.units.last_mut().unwrap();
            hero.fall = 0;
            for frame in 0..156 {
                if frame == 120 {
                    self.battle.units.last_mut().unwrap().energy = 100.;
                }
                self.battle.step(5, &mut self.rng);
            }
            // Keep the boss artwork visible during the captured slash.
            if let Some(boss) = self.battle.units.iter_mut().find(|u| u.kind == Kind::Troll) {
                boss.hit_flash = 0;
            }
            self.frame = 156;
            return;
        }
        for (i, kind) in [
            Kind::Knight,
            Kind::Runner,
            Kind::Vanguard,
            Kind::Ranger,
            Kind::Mage,
            Kind::Bombardier,
            Kind::Paladin,
            Kind::Raider,
        ]
        .into_iter()
        .enumerate()
        {
            self.battle
                .spawn(kind, 240. + 34. * i as f32, 12., &self.modules);
        }
        for (i, affix) in [16, 1, 8, 32, 64, 4].into_iter().enumerate() {
            let mut ball = Ball::new(32 + i as u32);
            ball.points = 18;
            ball.traits = affix;
            ball.class = match affix {
                16 => crate::Ultimate::Beam,
                32 => crate::Ultimate::Frost,
                64 => crate::Ultimate::Dome,
                8 => crate::Ultimate::Slam,
                4 => crate::Ultimate::Venom,
                _ => crate::Ultimate::Jaunt,
            };
            // The roster exhibit includes every class, independently of the four-seat combat cap.
            self.battle.spawn(
                ball.class.hero_kind(),
                250. + 82. * i as f32,
                6.,
                &self.modules,
            );
            let h = self.battle.units.last_mut().unwrap();
            h.star = 3;
            h.tier = 4;
            h.ultimate = ball.class;
            h.energy = if index == 2 { 100. } else { 50. };
            h.traits = affix;
        }
        if index == 2 {
            self.battle.spawn(Kind::Guard, 690., 500., &self.modules);
            for _ in 0..30 {
                self.battle.step(3, &mut self.rng);
            }
            self.frame = 30;
        }
    }

    fn spend_core(&mut self) {
        self.magazine.pop_front();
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
    fn reward(&mut self, ammo: Ammo, x: f32) {
        if self.magazine.len() < self.core_queue.len() + 2 {
            self.magazine.push_back(ammo);
            self.feedback.push((x, 0, ammo));
            self.metrics.earned += 1;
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
            if turns.is_multiple_of(2) {
                if let Some(b) = self.balls.iter_mut().find(|b| b.id == self.spin_owner) {
                    b.points = b.points.saturating_add(1);
                }
                if let Some(u) = self.unit(Kind::Vanguard, deployment_x(SPINNER.x)) {
                    u.fall = 30;
                    u.origin_y = screen_y(SPINNER.y);
                }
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
    fn regular_scale(&self, kind: Kind) -> f32 {
        UNIT_SCALE[self.multiplier as usize - 1] * if kind == Kind::Elite { 4.1 } else { 0.34 }
    }
    fn unit(&mut self, kind: Kind, x: f32) -> Option<&mut Unit> {
        if self.battle.regular_count() >= 10 {
            if let Some(target) = self.battle.merge_regular(kind, 0) {
                self.effect(Impact::Merge, vec2(field_x(x), GROUND), target);
            }
            return None;
        }
        self.battle
            .spawn(kind, x, self.regular_scale(kind), &self.modules);
        self.metrics.units += 1;
        self.battle.units.last_mut()
    }
    fn charge(&mut self, i: usize, bay: usize, add: bool) {
        let credit = self.balls[i].core.hit_credit();
        let b = &mut self.balls[i];
        if !b.support {
            self.selected_ball = b.id;
        }
        b.binding = self.modules.0[bay];
        b.class = b.binding.class();
        b.pips = (b.pips + credit * u8::from(add)).min(5);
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
        self.battle
            .orbital_strike(kind, x, self.orbital_multiplier());
        self.effect(kind, from, x);
        self.metrics.strikes += 1;
        if kind == Impact::Heavy {
            self.emit("Barrage", from, Some(x));
        }
    }
    fn handle(&mut self, ball: usize, h: Hit) {
        match h {
            Hit::Ice(kind) => self.hit_ice(ball, kind),
            Hit::Crystal(slot) => {
                if let Some(x) = self.battle.shatter(slot) {
                    self.toy_hit(ball, CRYSTALS[slot]);
                    self.metrics.crystals += 1;
                    self.charge(ball, 0, true);
                    self.strike(Impact::Heavy, CRYSTALS[slot]);
                    self.effect(Impact::Shatter, CRYSTALS[slot], x);
                }
            }
            Hit::SwivelFire => {
                self.emit("Cannon", SWIVEL, None);
                self.toy_hit(ball, SWIVEL);
                self.charge(ball, 1, true);
                self.strike(Impact::Heavy, SWIVEL);
            }
            Hit::Chevron(i) => {
                let lit = self.lit_lanes() & (1 << i) != 0;
                let b = &mut self.balls[ball];
                b.points = b.points.saturating_add(if lit { 2 } else { 1 });
                if lit {
                    self.toy_hit(ball, CHEVRONS[i]);
                    self.charge(ball, [1, 1, 0, 2, 2][i], true);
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
                        for b in self.balls.iter_mut().filter(|b| b.mode != Mode::Deployed) {
                            b.points = b.points.saturating_add(2);
                        }
                        self.metrics.surges += 1;
                        self.surge_age_left = 60;
                        self.strike(Impact::Heavy, CHEVRONS[i]);
                        self.battle.resonate();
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
                    for _ in 0..2 {
                        self.unit(Kind::Elite, CAMP + 12.);
                    }
                    self.battle.camp_hp = (self.battle.camp_hp + 10.).min(100.);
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
                self.arc_jump(ball, POPS[i]);
            }
            Hit::Ramp => {
                if self.balls[ball].mode == Mode::Ramp {
                    self.metrics.ramps += 1;
                }
                self.module_hit(ball, 1, RAMP, None);
            }
            Hit::Orbit => {
                self.toy_hit(ball, ORBIT);
                self.charge(ball, 2, true);
                self.metrics.orbits += 1;
                self.emit("Orbit", ORBIT, None);
            }
            Hit::Drop(i) => {
                if !self.drops[i] {
                    self.module_hit(ball, 2, DROPS[i], Some(i));
                }
            }
            Hit::Sling(at) => self.module_hit(ball, 3, at, None),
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
                self.battle.camp_hp = (self.battle.camp_hp + 5.).min(100.);
                self.kickback = true;
                self.balls[ball].points = self.balls[ball].points.saturating_add(3);
            }
            Hit::Meteor => {
                let old = self.balls[ball].clone();
                let x = deployment_x(old.p.x);
                self.hero(&old, x, DropKind::Super);
                self.balls[ball].mode = Mode::Deployed;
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
        let no_post = self.has(Daemon::NoSafetyOverdrive);
        let b = &mut self.balls[i];
        let delayed = b.hit_delay > 0 && target.is_none() && bay != 0;
        if bay == 0 {
            b.pop_chain = b.pop_chain.wrapping_add(1);
        }
        let add = bay != 0 || b.pop_chain.is_multiple_of(3);
        self.charge(i, bay, add);
        self.strike(
            if matches!(bay, 1 | 2) {
                Impact::Pulse
            } else {
                Impact::Mortar
            },
            at,
        );
        let x = deployment_x(at.x);
        self.emit(["Pop", "Ramp", "Drop", "Sling"][bay], at, Some(x));
        let b = &mut self.balls[i];
        if delayed {
            return;
        }
        b.hit_delay = 29;
        b.points = b.points.saturating_add(1);
        b.traits |= m.affix();
        self.flash[bay] = 14;
        self.contacts[bay] = at;
        self.post_hits += 1;
        if self.post_hits == 6 {
            self.post_timer = if no_post { 0 } else { POST_TICKS };
            self.post_hits = 0;
        }
        if b.ammo == Ammo::Flame {
            self.embers.push((at, 0));
        }
        self.toy_hit(i, at);
        if let Some(u) = self.unit(m.kind(), x) {
            u.fall = 30;
            u.origin_y = screen_y(at.y);
            u.traits = m.affix();
        }
        match m {
            Module::Bumper => self.metrics.bumpers += 1,
            Module::Furnace if self.balls[i].core != CoreType::BlackwallGhost => {
                self.balls[i].capture(at)
            }
            Module::Mortar => {
                self.effect(Impact::Mortar, at, x);
                self.battle.blast(x, 65., 24., 0);
            }
            Module::Frost => {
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
                self.metrics.banks += 1;
                self.effect(Impact::Jackpot, at, self.battle.frontline());
                self.shatter_split();
                self.strike(Impact::Heavy, at);
                if m == Module::Targets {
                    self.battle.blast(x, 76., 64., 0);
                    self.metrics.barrages += 1;
                }
                if m == Module::Ward {
                    self.battle.pulse();
                }
            }
        }
    }
    fn hero(&mut self, b: &Ball, x: f32, drop: DropKind) {
        let active = drop != DropKind::Drain;
        let critical = active && b.pips == 5;
        let boosted = active && (critical || self.has(Daemon::NoSafetyOverdrive));
        if critical {
            self.metrics.overclocks += 1;
            self.emit("Overclock", b.p, None);
            if self.has(Daemon::PsychoSurge) {
                self.frenzy_frames = self.frenzy_frames.saturating_add(360);
                self.refresh_stack();
            }
        }
        let tier = b.tier();
        let class = b.class;
        self.battle.spawn(
            class.hero_kind(),
            x,
            [1., 1.5, 2.2, 3.2][tier - 1]
                * match drop {
                    DropKind::Drain => 0.28,
                    DropKind::Super => 0.70,
                    DropKind::Tactical => 3.8,
                }
                * if b.ammo == Ammo::Gold { 1.2 } else { 1. },
            &self.modules,
        );
        let u = self.battle.units.last_mut().unwrap();
        if b.ammo == Ammo::Gold {
            u.quality = 1.2;
        }
        u.star = if boosted { 2 } else { 1 };
        if boosted {
            u.atk *= 1.5;
            u.max_hp *= 1.5;
        }
        u.critical_arrival = critical;
        if critical {
            u.energy = 100.;
        }
        u.heavy_landing = b.core == CoreType::GorillaHeavy;
        u.ultimate = class;
        let class = class as usize;
        u.period = [77, 27, 84, 58, 72, 70][class];
        u.max_hp *= [0.9, 1.0, 1.45, 0.9, 1.75, 1.0][class];
        u.hp = u.max_hp;
        u.atk *= [1.25, 0.40, 1.15, 1., 1., 0.95][class];
        u.tier = tier as u8;
        u.traits = b.traits;
        u.fall = 30;
        u.zone_drop = true;
        u.origin_y = match drop {
            DropKind::Drain => 664.,
            DropKind::Super => screen_y(POD.y),
            DropKind::Tactical => screen_y(b.p.y),
        };
        u.drop = drop;
        let arrival = self.battle.units.pop().unwrap();
        if self
            .battle
            .arrival_target(arrival.ultimate, critical)
            .is_some()
        {
            self.battle.arrivals.push(arrival);
            self.effect(Impact::DropFlight, b.p, x);
        } else {
            self.battle.units.push(arrival);
        }
        self.metrics.heroes += 1;
        self.metrics.tier_sum += tier as u32;
        match drop {
            DropKind::Super => {
                self.metrics.meteors += 1;
                self.emit("Meteor", POD, Some(x));
            }
            DropKind::Tactical => {
                self.metrics.manual_drops += 1;
                self.emit("Meteor", b.p, Some(x));
            }
            DropKind::Drain => {}
        }
    }
    fn drain(&mut self, mut b: Ball) {
        if b.support {
            return;
        }
        self.emit("Drain", b.p, None);
        let burnout = b.pips >= 4;
        if burnout {
            b.pips = 0;
            self.burnout_frames = 90;
        }
        if self.save > 0 && !burnout {
            b.p = FEED;
            b.launch(0.5);
            self.balls.push(b);
            return;
        }
        let x = deployment_x(b.p.x);
        if b.pips < 3 {
            let at_cap = self.battle.regular_count() >= 10;
            let kind = b.binding.kind();
            self.battle
                .spawn(kind, x, self.regular_scale(kind), &self.modules);
            let recruit = self.battle.units.last_mut().unwrap();
            recruit.fall = 30;
            recruit.origin_y = screen_y(b.p.y);
            recruit.zone_drop = true;
            recruit.heavy_landing = b.core == CoreType::GorillaHeavy;
            recruit.stun = if burnout { 90 } else { 0 };
            if at_cap {
                self.battle.arrivals.push(self.battle.units.pop().unwrap());
                self.effect(Impact::DropFlight, b.p, x);
            } else {
                self.metrics.units += 1;
            }
        } else {
            self.hero(&b, x, DropKind::Drain);
        }
        self.metrics.drains += 1;
        self.set_multiplier(1);
        self.combo = 0;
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
