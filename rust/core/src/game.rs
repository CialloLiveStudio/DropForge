use crate::*;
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

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Cue {
    Plunge,
    Clack,
    Pop,
    Ramp,
    Orbit,
    Drain,
    Drop,
    Backstab,
    ShieldBreak,
    Interrupt,
    Barrier,
    Monowire,
    Crosshair,
    Barrage,
    Slash,
    Chain,
    Shatter,
    Dash,
    BallSave,
    Attack,
    Domino,
    Cannon,
    SkillShot,
}
#[derive(Clone, Debug)]
pub struct Event {
    pub frame: u32,
    pub kind: Cue,
    pub from: Vec2,
    pub to: Vec2,
    pub lifetime: f32,
}
#[derive(Default, Debug)]
pub struct Metrics {
    pub spins: u32,
    pub drains: u32,
    pub dashes: u32,
    pub interrupts: u32,
    pub skills: u32,
    pub ice_cleared: u32,
}
pub struct Game {
    pub phase: Phase,
    pub wave: usize,
    pub frame: u32,
    pub enemies: Vec<Enemy>,
    pub balls: Vec<Ball>,
    pub hp: f32,
    pub shield: f32,
    pub core_queue: [CoreType; 4],
    pub daemons: u8,
    pub rewards: Vec<Reward>,
    pub ice: [Option<IceNode>; ICE_PORTS.len()],
    pub frenzy: f32,
    pub save: f32,
    pub barrier: f32,
    pub bounces: u8,
    pub dash_charge: f32,
    pub dash_aiming: bool,
    pub dash_aim_angle: f32,
    pub dash_active_timer: f32,
    aim_frames: u8,
    pub pips: [u8; 4],
    pub barrage: Option<(Vec2, f32)>,
    pub hitstop: f32,
    pub events: Vec<Event>,
    pub metrics: Metrics,
    pub power: f32,
    pub lift: [f32; 3],
    pub drops: [bool; 3],
    pub flashing: usize,
    pub lanes: [bool; 3],
    pub nudge: u16,
    pub kickback: bool,
    pub spinner_angle: f32,
    pub spinner_speed: f32,
    spin_owner: u32,
    spin_travel: f32,
    next_ball: u32,
    last: Input,
    rng: Rng,
    substep_credit: f32,
    ice_clock: f32,
}
impl Game {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let enemies = formation(1, &mut rng);
        let mut core_queue = CoreType::CYCLE;
        core_queue.rotate_left((seed % 4) as usize);
        let mut main = Ball::new(1);
        main.core = core_queue[0];
        Self {
            phase: Phase::Battle,
            wave: 1,
            frame: 0,
            enemies,
            balls: vec![main],
            hp: 50.,
            shield: 0.,
            core_queue,
            daemons: 0,
            rewards: vec![],
            ice: [None; ICE_PORTS.len()],
            frenzy: 0.,
            save: 6.,
            barrier: 0.,
            bounces: 0,
            dash_charge: 0.,
            dash_aiming: false,
            dash_aim_angle: 0.,
            dash_active_timer: 0.,
            aim_frames: 0,
            pips: [0; 4],
            barrage: None,
            hitstop: 0.,
            events: vec![],
            metrics: Metrics::default(),
            power: 0.,
            lift: [0.; 3],
            drops: [false; 3],
            flashing: rng.below(3) as usize,
            lanes: [false; 3],
            nudge: 0,
            kickback: true,
            spinner_angle: 0.,
            spinner_speed: 0.,
            spin_owner: 0,
            spin_travel: 0.,
            next_ball: 2,
            last: Input::default(),
            rng,
            substep_credit: 0.,
            ice_clock: 0.,
        }
    }
    pub fn choose(&mut self, slot: usize) -> bool {
        if self.phase != Phase::Upgrade {
            return false;
        }
        let Some(&Reward::Equip(d)) = self.rewards.get(slot) else {
            return false;
        };
        if self.daemons.count_ones() >= 5 {
            return false;
        }
        self.daemons |= d.bit();
        self.wave += 1;
        self.enemies = formation(self.wave, &mut self.rng);
        self.rewards.clear();
        self.ice = [None; ICE_PORTS.len()];
        self.phase = Phase::Battle;
        self.save = 6.;
        for b in &mut self.balls {
            b.enemy_contacts = 0
        }
        true
    }
    pub fn set_pull(&mut self, power: f32) {
        if self.balls[0].mode == Mode::Ready {
            self.power = power.clamp(0., 1.);
            self.last.plunge = true
        }
    }
    fn fx(&mut self, kind: Cue, from: Vec2, to: Vec2) {
        self.events.push(Event {
            frame: self.frame,
            kind,
            from,
            to,
            lifetime: 0.45,
        })
    }
    fn hurt(&mut self, d: f32) {
        let absorbed = self.shield.min(d);
        self.shield -= absorbed;
        self.hp = (self.hp - d + absorbed).max(0.);
        if self.hp == 0. {
            self.phase = Phase::Defeat
        }
    }
    fn aim_target(&self) -> Option<Vec2> {
        let p = self.balls[0].p;
        self.enemies
            .iter()
            .filter(|e| e.alive())
            .map(|e| {
                (
                    if e.red() {
                        0
                    } else if e.kind.part() {
                        2
                    } else {
                        3
                    },
                    e.p,
                )
            })
            .chain(
                self.ice
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.is_some_and(|n| n.kind == IceKind::LogicBomb))
                    .map(|(slot, _)| (1, ICE_PORTS[slot].1)),
            )
            .min_by(|(a, x), (b, y)| {
                a.cmp(b)
                    .then_with(|| (*x - p).len().total_cmp(&(*y - p).len()))
            })
            .map(|(_, p)| p)
    }
    fn control(&mut self, input: Input) {
        let mode = self.balls[0].mode;
        if mode == Mode::Ready {
            if input.plunge {
                self.power = input.drag.unwrap_or(self.power + 1. / 48.).clamp(0., 1.)
            } else if self.last.plunge {
                self.balls[0].launch(self.power);
                self.power = 0.;
                self.fx(Cue::Plunge, FEED, FEED)
            }
            return;
        }
        if mode == Mode::Swivel && self.dash_charge < 1. && input.plunge && !self.last.plunge {
            self.balls[0].fire_swivel();
            self.hit(0, Hit::SwivelFire);
            return;
        }
        if (input.plunge || input.aim)
            && !(self.last.plunge || self.last.aim)
            && !self.balls[0].in_plunger_lane()
            && self.dash_charge >= 1.
        {
            self.dash_aiming = true;
            self.aim_frames = 0;
            let delta = self.aim_target().unwrap_or(LANES[1]) - self.balls[0].p;
            self.dash_aim_angle = delta.y.atan2(delta.x)
        }
        if self.dash_aiming {
            self.aim_frames += 1;
            self.dash_aim_angle += ((input.right as i8 - input.left as i8) as f32 + input.aim_axis)
                .clamp(-1., 1.)
                * 0.042;
            if !(input.plunge || input.aim) || self.aim_frames >= 27 {
                self.dash_charge -= 1.;
                self.dash_aiming = false;
                self.dash_active_timer = 0.35;
                self.metrics.dashes += 1;
                let dir = vec2(self.dash_aim_angle.cos(), self.dash_aim_angle.sin());
                let p = self.balls[0].p;
                self.balls[0].free(p, dir * 1700.);
                self.fx(Cue::Dash, p, p + dir * 70.)
            }
        }
    }
    pub fn step(&mut self, input: Input) -> &[Event] {
        if self.phase != Phase::Battle {
            return &[];
        }
        self.frame += 1;
        self.events.retain_mut(|e| {
            e.lifetime -= 1. / 60.;
            e.lifetime > 0.
        });
        let first_event = self.events.len();
        self.control(input);
        self.nudge = self.nudge.saturating_sub(1);
        if input.nudge && !self.last.nudge && self.nudge == 0 {
            self.nudge = 150;
            for b in &mut self.balls {
                if b.mode == Mode::Free {
                    b.vel = b.vel + vec2(if b.p.x < 190. { 76. } else { -76. }, -124.)
                }
            }
        }
        for (i, (down, was_down)) in [(input.left, self.last.left), (input.right, self.last.right)]
            .into_iter()
            .enumerate()
        {
            if down && !was_down {
                self.fx(Cue::Clack, PIVOTS[i], PIVOTS[i]);
            }
        }
        self.last = input;
        let paused = self.hitstop.min(1. / 60.);
        self.hitstop -= paused;
        self.substep_credit += (1. - 60. * paused) * if self.dash_aiming { 0.48 } else { 4. };
        while self.substep_credit >= 1. && self.phase == Phase::Battle {
            self.substep_credit -= 1.;
            self.tick(input);
            if self.hitstop > 0. || self.phase != Phase::Battle {
                self.substep_credit = self.substep_credit.fract();
                break;
            }
        }
        &self.events[first_event..]
    }
    fn tick(&mut self, input: Input) {
        self.spin();
        let old = self.lift;
        self.lift = lift_flippers(old, input.left, input.right);
        let mut hits = Vec::new();
        for i in 0..self.balls.len() {
            let b = &mut self.balls[i];
            let prev = b.p;
            let free = b.mode == Mode::Free;
            b.dashing = i == 0 && self.dash_active_timer > 0.;
            b.kicker = self.kickback;
            b.ice_mask = self
                .ice
                .iter()
                .enumerate()
                .fold(0, |bits, (slot, n)| bits | ((n.is_some() as u8) << slot));
            b.step(old, self.lift, false, self.drops, 0, &mut hits);
            for h in hits.drain(..) {
                self.hit(i, h)
            }
            if free && self.balls[i].mode == Mode::Free {
                self.contact(i, prev)
            }
            if self.bounces > 0
                && self.barrier > 0.
                && self.balls[i].vel.y > 0.
                && prev.y <= 488.
                && self.balls[i].p.y >= 488.
                && (159. ..221.).contains(&self.balls[i].p.x)
            {
                self.balls[i].vel.y = -610.;
                if i != 0 {
                    continue;
                }
                if self.has(Daemon::BarrierOverdrive) {
                    self.dash_charge = (self.dash_charge + 0.5).min(2.)
                }
                self.bounces -= 1;
                if self.bounces == 0 {
                    self.barrier = 0.
                }
            }
        }
        for b in self.balls.iter_mut().skip(1) {
            b.shadow = b.shadow.saturating_sub(1)
        }
        self.balls
            .retain(|b| !b.support || b.shadow > 0 && b.p.y < 508.);
        if self.balls[0].p.y >= 508. && (DRAIN_LEFT..=DRAIN_RIGHT).contains(&self.balls[0].p.x) {
            self.metrics.drains += 1;
            let p = self.balls[0].p;
            if self.save <= 0. {
                self.hurt(14.);
                self.core_queue.rotate_left(1);
                self.fx(Cue::Drain, p, p)
            } else {
                self.fx(Cue::BallSave, p, p)
            }
            let mut b = Ball::new(self.next_ball);
            self.next_ball += 1;
            b.core = self.core_queue[0];
            self.balls[0] = b;
            self.dash_aiming = false;
            self.dash_active_timer = 0.;
            self.power = 0.;
        }
        self.dash_active_timer = (self.dash_active_timer - DT).max(0.);
        self.barrier = (self.barrier - DT).max(0.);
        if self.barrier == 0. {
            self.bounces = 0
        }
        self.frenzy = (self.frenzy - DT).max(0.);
        self.save = (self.save - DT).max(0.);
        if let Some((p, t)) = self.barrage {
            self.barrage = if t <= DT {
                self.blast(p, 80., 40.);
                for (slot, (kind, at)) in ICE_PORTS.into_iter().enumerate() {
                    if kind == IceKind::LogicBomb && (at - p).len() <= 80. + ICE_RADIUS {
                        self.shatter(slot)
                    }
                }
                self.fx(Cue::Barrage, p, p);
                None
            } else {
                Some((p, t - DT))
            }
        }
        self.domino_contacts();
        self.update_parts();
        for i in 0..self.enemies.len() {
            if self.enemies[i].tick(DT) {
                let e = &self.enemies[i];
                let p = e.p;
                match e.attack {
                    Attack::Strike => {
                        let damage = e.attack_damage;
                        if e.kind == EnemyKind::Boss {
                            self.enemies[i].shield_hp = self.enemies[i].shield_max_hp
                        }
                        self.hurt(damage)
                    }
                    attack => {
                        let k = if attack == Attack::Bomb {
                            IceKind::LogicBomb
                        } else {
                            IceKind::EmGravityWell
                        };
                        if let Some(slot) = ICE_PORTS
                            .iter()
                            .enumerate()
                            .position(|(slot, (kind, _))| *kind == k && self.ice[slot].is_none())
                        {
                            self.ice[slot] = Some(IceNode::new(k));
                        }
                    }
                }
                self.fx(Cue::Attack, p, p)
            }
        }
        self.ice_clock += DT;
        if self.ice_clock >= 1. / 60. {
            self.ice_clock -= 1. / 60.;
            for i in 0..self.ice.len() {
                if let Some(n) = &mut self.ice[i] {
                    n.frames_left -= 1;
                    if n.frames_left == 0 {
                        let bomb = n.kind == IceKind::LogicBomb;
                        self.ice[i] = None;
                        if bomb {
                            self.hurt(12.)
                        }
                    }
                }
            }
        }
        if self.phase == Phase::Battle && self.enemies.iter().all(|e| !e.alive() || e.kind.part()) {
            if self.wave == 5 {
                self.phase = Phase::Victory
            } else {
                self.phase = Phase::Upgrade;
                self.offer()
            }
        }
    }
    // A fast body transfers its impulse once on entry. Positional separation prevents
    // overlapping targets from dealing damage again on every 240 Hz substep.
    fn domino_contacts(&mut self) {
        let multiplier = if self.has(Daemon::DominoCrash) {
            2.
        } else {
            1.
        };
        for i in 0..self.enemies.len() {
            let (left, right) = self.enemies.split_at_mut(i + 1);
            let a = &mut left[i];
            if !a.alive() {
                continue;
            }
            for b in right.iter_mut().filter(|b| b.alive()) {
                let delta = b.p - a.p;
                let distance = delta.len();
                let reach = a.radius + b.radius;
                if distance >= reach {
                    continue;
                }
                let normal = if distance > 0.0001 {
                    delta.unit()
                } else {
                    vec2(1., 0.)
                };
                let closing = (a.vel - b.vel).dot(normal);
                let correction = normal * ((reach - distance + 0.01) * 0.5);
                a.p = a.p - correction;
                b.p = b.p + correction;
                if closing > 0. {
                    a.vel = a.vel - normal * (0.8 * closing);
                    b.vel = b.vel + normal * (0.8 * closing)
                }
                if closing > 85. {
                    a.damage(6. * multiplier);
                    b.damage(14. * multiplier);
                    self.events.push(Event {
                        frame: self.frame,
                        kind: Cue::Domino,
                        from: a.p,
                        to: b.p,
                        lifetime: 0.45,
                    });
                }
            }
        }
    }
    fn update_parts(&mut self) {
        if self.wave != 5 {
            return;
        }
        let boss = self.enemies[0].p;
        self.enemies[1].p = boss + vec2(-41., -19.);
        self.enemies[2].p = boss + vec2(41., -19.);
        if !self.enemies[1].alive() {
            self.enemies[0].attack_damage = 8.;
        }
        if !self.enemies[2].alive() {
            self.enemies[0].shield_hp = 0.;
            self.enemies[0].shield_max_hp = 0.;
        }
    }
    fn interrupt(&mut self, j: usize) {
        if self.enemies[j].red() {
            let e = &mut self.enemies[j];
            e.countdown = e.period;
            e.true_damage(14.);
            let p = e.p;
            self.metrics.interrupts += 1;
            self.fx(Cue::Interrupt, p, p);
            if self.has(Daemon::DashReset) {
                self.dash_charge = (self.dash_charge + 1.).min(2.)
            }
        }
    }
    fn contact(&mut self, i: usize, prev: Vec2) {
        let mut mask = 0;
        for j in 0..self.enemies.len() {
            let e = &self.enemies[j];
            if !e.alive() {
                continue;
            }
            let b = &self.balls[i];
            let reach = e.radius + b.radius();
            if distance_to_segment(e.p, prev, b.p).len() > reach {
                continue;
            }
            mask |= 1 << j;
            if b.enemy_contacts & (1 << j) != 0 {
                continue;
            }
            let normal = (prev - e.p).unit();
            let front = e.shield_hp > 0. && normal.y >= 0.5;
            let flank = e.shield_hp > 0. && !front;
            let core = b.core;
            let ghost = core == CoreType::BlackwallGhost;
            let dash = i == 0 && self.dash_active_timer > 0.;
            let breaking = front && (core == CoreType::GorillaHeavy || dash);
            let mut damage = if b.support { 7. } else { 16. };
            if dash {
                damage *= 2.2
            }
            if self.has(Daemon::PsychoOverload) && self.hp < 40. {
                damage *= 1.6
            }
            let execute = self.has(Daemon::VulnExecution);
            let e = &mut self.enemies[j];
            let p = e.p;
            if breaking {
                e.shield_hp = 0.;
                e.stun = 2.;
                e.vulnerable = e.vulnerable.max(2.);
            } else if front && !ghost {
                e.shield_hp = (e.shield_hp - damage).max(0.);
                damage *= 0.25
            }
            if flank {
                damage *= 1.8
            }
            if execute && e.vulnerable > 0. {
                damage *= 1.85 / 1.35
            }
            if dash || breaking {
                self.interrupt(j)
            }
            self.enemies[j].damage(damage);
            if breaking {
                self.fx(Cue::ShieldBreak, p, p)
            } else if flank {
                self.fx(Cue::Backstab, p, p)
            }
            self.enemies[j].vel = self.enemies[j].vel
                - normal
                    * if core == CoreType::GorillaHeavy {
                        280.
                    } else {
                        38.
                    };
            if ghost {
                self.fx(Cue::Chain, prev, p);
                self.chain(j, 9.)
            } else {
                let b = &mut self.balls[i];
                let inward = b.vel.dot(normal).min(0.);
                b.p = p + normal * (reach + 0.05);
                b.vel = b.vel - normal * (1.9 * inward);
            }
            self.credit(i);
            self.update_parts();
            if !ghost {
                break;
            }
        }
        self.balls[i].enemy_contacts = mask;
    }
    fn chain(&mut self, j: usize, damage: f32) {
        let p = self.enemies[j].p;
        if let Some(e) = self
            .enemies
            .iter_mut()
            .enumerate()
            .filter(|(i, e)| *i != j && e.alive())
            .min_by(|(_, a), (_, b)| (a.p - p).len().total_cmp(&(b.p - p).len()))
            .map(|(_, e)| e)
        {
            e.damage(damage);
            let to = e.p;
            self.fx(Cue::Chain, p, to);
        }
    }
    fn blast(&mut self, p: Vec2, r: f32, damage: f32) {
        for e in &mut self.enemies {
            let d = e.p - p;
            if e.alive() && d.len() < r + e.radius {
                e.damage(damage);
                e.vel = e.vel + d.unit() * 180.
            }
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

            if turns.is_multiple_of(2)
                && let Some(b) = self.balls.iter_mut().find(|b| b.id == self.spin_owner)
            {
                b.points = b.points.saturating_add(1);
            }
        }
    }
    fn hit(&mut self, i: usize, h: Hit) {
        let cue = match h {
            Hit::Pop(j) => Some((Cue::Pop, POPS[j])),
            Hit::Drop(j) => Some((Cue::Drop, DROPS[j])),
            Hit::Orbit => Some((Cue::Orbit, ORBIT)),
            Hit::Ramp => Some((Cue::Ramp, RAMP)),
            Hit::SwivelFire => Some((Cue::Cannon, SWIVEL)),
            _ => None,
        };
        if let Some((kind, p)) = cue {
            self.fx(kind, p, p)
        }
        let skill = match h {
            Hit::Drop(j) => {
                if self.drops[j] {
                    return;
                }
                self.drops[j] = true;
                if self.drops == [true; 3] {
                    self.pips[0] = 2;
                    self.drops = [false; 3]
                }
                Some(0)
            }
            Hit::Spinner(speed) => {
                self.spinner_speed = (speed * 0.18).min(155.);
                self.spin_travel = 0.;
                self.spin_owner = self.balls[i].id;
                Some(1)
            }
            Hit::Boost => Some(1),
            Hit::Pop(_) => Some(2),
            Hit::Ramp | Hit::SwivelFire => Some(3),
            Hit::Ice(k) => {
                self.shatter(k);
                None
            }
            Hit::Lane(j, launch) => {
                self.lanes[j] = true;
                if launch && j == self.flashing && self.balls[i].accurate_launch() {
                    self.dash_charge = (self.dash_charge + 0.5).min(2.);
                    self.fx(Cue::SkillShot, LANES[j], LANES[j]);
                }
                if launch {
                    self.flashing = self.rng.below(3) as usize
                }
                return;
            }
            Hit::SaucerReward => {
                self.kickback = true;
                self.balls[i].points = self.balls[i].points.saturating_add(3);
                None
            }
            Hit::Kickback => {
                self.kickback = false;
                return;
            }
            Hit::Eject => {
                self.balls[i].free(LOCK, vec2(140., 120.));
                return;
            }
            Hit::Flip(_) | Hit::FlipperTouch | Hit::PostSave => return,
            _ => None,
        };
        self.credit(i);
        if let Hit::Pop(j) = h
            && self.has(Daemon::ArcBumper)
        {
            self.blast(POPS[j], 82., 8.)
        }
        if let Some(k) = skill {
            self.pips[k] += 1;
            if self.pips[k] >= 3 {
                self.pips[k] = 0;
                self.skill(k)
            }
        }
    }
    fn skill(&mut self, k: usize) {
        self.metrics.skills += 1;
        match k {
            0 => {
                self.shield += 25.;
                self.bounces = 2;
                self.barrier = 10.;
                self.fx(Cue::Barrier, vec2(159., 488.), vec2(221., 488.))
            }
            1 => {
                for j in 0..self.enemies.len() {
                    if self.enemies[j].alive() {
                        self.interrupt(j);
                        self.enemies[j].damage(18.);
                        self.enemies[j].vulnerable = 4.;
                    }
                }
                self.fx(Cue::Monowire, vec2(27., 190.), vec2(357., 190.));
                if self.has(Daemon::MonowireRelay) {
                    self.pips[2] = (self.pips[2] + 1).min(2)
                }
            }
            2 => {
                if let Some(e) = self.enemies.iter().filter(|e| e.alive()).max_by_key(|e| {
                    self.enemies
                        .iter()
                        .filter(|other| other.alive() && (e.p - other.p).len() < 80.)
                        .count()
                }) {
                    let p = e.p;
                    self.barrage = Some((p, 0.18));
                    self.fx(Cue::Crosshair, p, p)
                }
            }
            _ => {
                if let Some(e) = self
                    .enemies
                    .iter_mut()
                    .filter(|e| e.alive())
                    .max_by(|a, b| a.hp.total_cmp(&b.hp))
                {
                    let p = e.p;
                    e.damage(58.);
                    self.fx(Cue::Slash, p - vec2(35., 35.), p + vec2(35., 35.));
                    self.hitstop = 0.045;
                    self.dash_charge = (self.dash_charge + 0.55).min(2.)
                }
            }
        }
    }
}
#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cyber_tests.rs"]
mod cyber_tests;
