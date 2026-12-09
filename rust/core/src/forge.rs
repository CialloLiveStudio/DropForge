use crate::{CoreType, ICE_PORTS, ICE_RADIUS, IceKind};
use serde::Serialize;
use std::ops::{Add, Mul, Sub};

pub const DT: f32 = 1.0 / 240.0;
const GRAVITY: f32 = 487.5;
pub const RADIUS: f32 = 5.45;
const SKIN: f32 = 0.008;

#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}
pub const fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}
impl Add for Vec2 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        vec2(self.x + b.x, self.y + b.y)
    }
}
impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        vec2(self.x - b.x, self.y - b.y)
    }
}
impl Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        vec2(self.x * k, self.y * k)
    }
}
impl Vec2 {
    pub fn dot(self, b: Self) -> f32 {
        self.x * b.x + self.y * b.y
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    fn perp(self) -> Self {
        vec2(-self.y, self.x)
    }
    pub fn unit(self) -> Self {
        self * (1.0 / self.len().max(1e-8))
    }
}

/// Width, height, arena top/bottom, enemy zone top/bottom and control zone top.
pub const LAYOUT: [f32; 7] = [720., 1040., 76., 976., 130., 620., 620.];
/// The arched roof uses the top 130 pixels. Table hardware and the lower cabinet
/// share one isotropic scale so circles, bat angles and drain widths match the solver.
pub fn screen_y_scale(y: f32) -> f32 {
    if y < 80. { 4.05 } else { 1.8 }
}
pub fn screen(p: Vec2) -> Vec2 {
    vec2(
        (p.x - 11.) * 1.8,
        if p.y < 80. {
            LAYOUT[2] + (p.y - 48.) * screen_y_scale(p.y)
        } else {
            LAYOUT[3] + (p.y - 508.) * 1.8
        },
    )
}

/// Endpoints of the apron opening. Rail thickness leaves 2.5 ball diameters clear.
pub const DRAIN_LEFT: f32 = 174.875;
pub const DRAIN_RIGHT: f32 = 205.125;
pub const WALLS: &[(Vec2, Vec2)] = &[
    (vec2(17., 508.), vec2(17., 286.)),
    (vec2(17., 286.), vec2(29., 252.)),
    (vec2(29., 252.), vec2(25., 168.)),
    (vec2(405., 124.), vec2(405., 508.)),
    (vec2(25., 168.), vec2(43., 86.)),
    (vec2(43., 86.), vec2(104., 48.)),
    (vec2(104., 48.), vec2(294., 48.)),
    (vec2(294., 48.), vec2(349., 48.)),
    (vec2(349., 48.), vec2(370., 56.)),
    (vec2(370., 56.), vec2(392., 76.)),
    (vec2(392., 76.), vec2(405., 105.)),
    (vec2(405., 105.), vec2(405., 124.)),
    (vec2(370., 135.), vec2(370., 508.)),
    (vec2(370., 489.), vec2(405., 489.)),
    // Sloped apron feeds both missed inlanes into the one physical drain.
    (vec2(17., 484.), vec2(DRAIN_LEFT, 506.)),
    (vec2(DRAIN_RIGHT, 506.), vec2(370., 484.)),
];
pub const INLANE_GUIDES: &[(Vec2, Vec2)] = &[
    (vec2(36., 414.), vec2(103., 449.)),
    (vec2(352., 410.), vec2(275., 449.)),
];
pub const SPLITTER: &[(Vec2, Vec2)] = &[
    (vec2(189., 400.), vec2(201., 412.)),
    (vec2(201., 412.), vec2(191., 419.)),
    (vec2(191., 419.), vec2(179., 412.)),
    (vec2(179., 412.), vec2(189., 400.)),
];
pub const SLINGS: [[Vec2; 3]; 2] = [
    [vec2(46., 346.), vec2(62., 390.), vec2(92., 405.)],
    [vec2(338., 346.), vec2(325., 390.), vec2(293., 405.)],
];
pub const POPS: [Vec2; 3] = [vec2(153., 122.), vec2(211., 122.), vec2(182., 172.)];
pub const LANES: [Vec2; 3] = [vec2(139., 100.), vec2(193., 100.), vec2(247., 100.)];
pub const DROPS: [Vec2; 3] = [vec2(239., 270.), vec2(261., 257.), vec2(283., 244.)];
pub const SWIVEL: Vec2 = vec2(94., 188.);
pub const CRYSTALS: [Vec2; 2] = [vec2(136., 132.), vec2(236., 207.)];
pub fn swivel_angle(ticks: u16) -> f32 {
    -0.20 + 0.86 * (ticks as f32 * std::f32::consts::TAU / 512.).sin()
}
pub const SPINNER: Vec2 = vec2(44., 254.);
pub const SAUCER: Vec2 = vec2(276., 213.);
pub const POST: Vec2 = vec2(190., 490.);
pub const HINGE: Vec2 = vec2(357., 161.);
pub const GATE_ARM: [f32; 3] = [20., 0.45, 1.48];
pub fn gate_tip(open: f32) -> Vec2 {
    let angle = GATE_ARM[1] + open * GATE_ARM[2];
    HINGE + vec2(-angle.cos(), angle.sin()) * GATE_ARM[0]
}
pub const POD: Vec2 = vec2(85., 123.);
pub const POD_MOUTH: f32 = 20.;
pub const TRAUMA: Vec2 = vec2(190., 123.);
pub const POST_TICKS: u16 = 330;
pub const LOCK: Vec2 = vec2(340., 138.);
pub const RAMP: Vec2 = vec2(65., 241.);
pub const WIRE_MOUTH: [Vec2; 2] = [
    vec2(RAMP.x - 14., RAMP.y + 3.),
    vec2(RAMP.x + 14., RAMP.y - 3.),
];
pub const WIRE: [Vec2; 6] = [
    RAMP,
    vec2(54., 186.),
    vec2(47., 117.),
    vec2(32., 164.),
    vec2(40., 374.),
    vec2(98., 433.),
];
pub fn launch_nodes(start: Vec2, lane: usize, compression: f32) -> [Vec2; 6] {
    let mouth = LANES[lane];
    [
        start,
        vec2(392., 300. - 90. * compression),
        vec2(390., 111.),
        vec2(351., 62.),
        vec2(mouth.x + 32., 62.),
        mouth,
    ]
}
pub const ORBIT: Vec2 = vec2(323., 202.);
pub const GATE: [Vec2; 2] = [vec2(370., 135.), vec2(405., 124.)];
// Upfield crossings of the five inlaid lane arrows, in table pixels.
pub const CHEVRONS: [Vec2; 5] = [
    vec2(42., 290.),
    vec2(85., 281.),
    vec2(193., 307.),
    vec2(271., 178.),
    vec2(323., 238.),
];
pub const CHEVRON_HALF_WIDTH: f32 = 17.;
pub const FEED: Vec2 = vec2(392., 458.);
pub const PIVOTS: [Vec2; 3] = [vec2(103., 449.), vec2(275., 449.), vec2(367., 301.)];
const LENGTH: [f32; 3] = [72.9, 72.9, 54.];
pub const FLIP_RADIUS: f32 = 5.5;
pub fn lift_flippers(old: [f32; 3], left: bool, right: bool) -> [f32; 3] {
    std::array::from_fn(|i| {
        (old[i]
            + if [left, right, right][i] {
                0.052
            } else {
                -0.067
            })
        .clamp(0., 1.)
    })
}
pub fn tip(index: usize, lift: f32) -> Vec2 {
    let angle = 0.41 - 1.02 * lift;
    let dir = if index == 0 { 1. } else { -1. };
    PIVOTS[index] + vec2(angle.cos() * dir, angle.sin()) * LENGTH[index]
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Mode {
    Ready,
    Launch,
    Free,
    Ramp,
    Orbit,
    Lock,
    Furnace,
    Saucer,
    LeftOrbit,
    Divert,
    BoostEjector = 11,
    Swivel,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum Ammo {
    #[default]
    Standard,
    Gold,
    Flame,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Lane(usize, bool),
    Pop(usize),
    Drop(usize),
    Ramp,
    Orbit,
    Lock,
    Sling(Vec2),
    Flip(usize),
    Chevron(usize),
    Spinner(f32),
    SaucerReward,
    PostSave,
    Kickback,
    Boost,
    Trauma,
    Eject,
    SwivelFire,
    Ice(usize),
    FlipperTouch,
}
#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub plunge: bool,
    pub manual_drop: bool,
    pub aim: bool,
    pub aim_axis: f32,
    pub nudge: bool,
    pub drag: Option<f32>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Ball {
    pub core: CoreType,
    /// Free timed balls operate toys but cannot be spent as launch ammunition.
    pub support: bool,
    pub dashing: bool,
    pub enemy_contacts: u8,
    pub toy_hits: u8,
    pub streak: u8,
    eject_cooldown: u16,
    pub trauma_active: bool,
    pub ice_mask: u8,
    overlap: u16,
    pub return_contact: bool,
    pub id: u32,
    pub points: u16,
    pub traits: u16,
    pub class: crate::Ultimate,
    pub pips: u8,
    pub swivel_clock: u16,
    nest_left: u8,
    nest_armed: bool,
    pub hardware: [u8; 4],
    pub hit_delay: u8,
    pub shadow: u16,
    pub p: Vec2,
    pub vel: Vec2,
    pub mode: Mode,
    pub timer: u16,
    pub field_ticks: u16,
    pub ammo: Ammo,
    approaching_gate: bool,
    pub post: bool,
    pub kicker: bool,
    pub gate_angle: f32,
    launch_lane: usize,
    compression: f32,
    start: Vec2,
    slow: u16,
    debounce: u8,
    sling_delay: u8,
}
impl Ball {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            core: CoreType::NanoSplit,
            support: false,
            dashing: false,
            enemy_contacts: 0,
            toy_hits: 0,
            streak: 0,
            eject_cooldown: 0,
            trauma_active: false,
            ice_mask: 0,
            overlap: 0,
            return_contact: false,
            hardware: [0; 4],
            points: 0,
            traits: 0,
            class: crate::Ultimate::Jaunt,
            pips: 0,
            swivel_clock: 0,
            nest_left: 0,
            nest_armed: false,
            hit_delay: 0,
            shadow: 0,
            p: FEED,
            vel: Vec2::default(),
            mode: Mode::Ready,
            timer: 0,
            field_ticks: 0,
            ammo: Ammo::Standard,
            approaching_gate: false,
            post: false,
            kicker: false,
            gate_angle: 0.,
            launch_lane: 0,
            compression: 0.,
            start: FEED,
            slow: 0,
            debounce: 0,
            sling_delay: 0,
        }
    }
    pub fn tier(&self) -> usize {
        match self.points {
            0..=3 => 1,
            4..=8 => 2,
            9..=15 => 3,
            _ => 4,
        }
    }
    pub fn in_plunger_lane(&self) -> bool {
        let [left, right] = GATE;
        let across = (self.p.x - left.x) / (right.x - left.x);
        across >= 0. && self.p.y >= left.y + across * (right.y - left.y)
    }
    pub fn radius(&self) -> f32 {
        if self.support { RADIUS * 0.72 } else { RADIUS }
    }
    /// Opacity falls from one to zero during the last second.
    pub fn micro_fade(&self) -> f32 {
        if self.support {
            (f32::from(self.shadow) / 240.).min(1.)
        } else {
            1.
        }
    }
    pub fn gravity(&self) -> f32 {
        [1., 1.08, 1.16, 1.26][self.tier() - 1]
    }
    pub fn capture(&mut self, at: Vec2) {
        self.p = at;
        self.vel = Vec2::default();
        self.track(Mode::Furnace);
    }
    pub fn accurate_launch(&self) -> bool {
        (self.compression - [0.96, 0.55, 0.75][self.launch_lane]).abs() <= 0.09
    }
    pub fn launch(&mut self, power: f32) {
        self.field_ticks = 0;
        self.compression = power.clamp(0., 1.);
        self.launch_lane = if (0.65..0.88).contains(&power) || power < 0.39 {
            2
        } else if power < 0.65 {
            1
        } else {
            0
        };
        self.track(Mode::Launch);
    }
    fn track(&mut self, mode: Mode) {
        self.approaching_gate = false;
        self.mode = mode;
        self.timer = 0;
        self.start = self.p;
        self.slow = 0;
    }
    pub fn free(&mut self, p: Vec2, vel: Vec2) {
        self.p = p;
        self.vel = vel;
        self.track(Mode::Free);
    }
    pub fn fire_swivel(&mut self) {
        let a = swivel_angle(self.swivel_clock);
        let direction = vec2(a.cos(), a.sin());
        self.free(
            SWIVEL + direction * 24.,
            direction * (1160. * self.core.speed() / self.core.mass()),
        );
    }
    fn clamp_speed(&mut self) {
        let speed = self.vel.len();
        let limit = 1850. * self.core.speed();
        if speed > limit {
            self.vel = self.vel * (limit / speed);
        }
    }
    fn guided(&mut self, hits: &mut Vec<Hit>) {
        if self.mode == Mode::Ready {
            return;
        }
        self.timer += 1;
        if self.mode == Mode::Swivel {
            if self.timer >= 624 {
                self.fire_swivel();
                hits.push(Hit::SwivelFire);
            }
            return;
        }
        if self.mode == Mode::BoostEjector {
            if self.timer >= 60 {
                let sweep = f32::from(self.swivel_clock % 379) / 379.;
                self.free(
                    POD + vec2(18., 22.),
                    vec2(120. + 180. * sweep, 760. - 100. * sweep) * self.core.speed(),
                );
                self.eject_cooldown = 360;
            }
            return;
        }
        if self.mode == Mode::Furnace {
            if self.timer >= 132 {
                self.free(self.p + vec2(0., 29.), vec2(124., 384.));
            }
            return;
        }
        if self.mode == Mode::Saucer {
            if self.timer >= 192 {
                // A sweeping ejector avoids a closed saucer/bumper orbit on slow heavy cores.
                let phase = f32::from(self.swivel_clock % 311) / 311.;
                self.free(
                    SAUCER + vec2(-19., -9.),
                    vec2(-260. - 120. * phase, -70. - 220. * phase),
                );
                hits.push(Hit::SaucerReward);
            }
            return;
        }
        if self.mode == Mode::Lock {
            if self.timer == 84 {
                hits.push(Hit::Eject)
            }
            return;
        }
        let (nodes, ticks) = match self.mode {
            Mode::Launch => (
                launch_nodes(self.start, self.launch_lane, self.compression),
                ((186. - 54. * self.compression * self.compression) / self.core.speed()) as u16,
            ),
            Mode::Ramp => {
                let mut path = WIRE;
                path[0] = self.start;
                (path, 260)
            }
            Mode::LeftOrbit => (
                [
                    self.start,
                    vec2(32., 185.),
                    vec2(42., 100.),
                    vec2(96., 66.),
                    vec2(142., 66.),
                    LANES[0],
                ],
                155,
            ),
            Mode::Divert => (
                [
                    self.start,
                    HINGE + vec2(-16., 14.),
                    HINGE + vec2(-15., 0.),
                    vec2(336., 163.),
                    vec2(338., 151.),
                    LOCK,
                ],
                50,
            ),
            Mode::Orbit => (
                [
                    self.start,
                    vec2(346., 137.),
                    vec2(303., 80.),
                    vec2(162., 68.),
                    vec2(71., 104.),
                    vec2(54., 209.),
                ],
                182,
            ),
            _ => unreachable!(),
        };
        let prev = self.p;
        self.p = spline(&nodes, self.timer as f32 / ticks as f32);
        self.vel = (self.p - prev) * (1. / DT);
        if self.timer >= ticks {
            if self.mode == Mode::Divert {
                self.track(Mode::Lock);
                self.vel = Vec2::default();
                return;
            }
            if self.mode == Mode::LeftOrbit {
                hits.push(Hit::Lane(0, false));
            }
            if self.mode == Mode::Launch {
                hits.push(Hit::Lane(self.launch_lane, true));
                let phase = (self.id.wrapping_mul(37) % 19) as f32 - 9.;
                self.vel = vec2(
                    [22., -42., -24.][self.launch_lane] + phase,
                    95. + 85. * self.compression,
                ) * self.core.speed();
            }
            self.free(self.p, self.vel);
        }
    }
    pub fn step(
        &mut self,
        old: [f32; 3],
        new: [f32; 3],
        lock_lit: bool,
        dropped: [bool; 3],
        heavy: u8,
        hits: &mut Vec<Hit>,
    ) {
        self.eject_cooldown = self.eject_cooldown.saturating_sub(1);
        self.swivel_clock = self.swivel_clock.wrapping_add(1);
        if self.mode != Mode::Ready && !self.in_plunger_lane() {
            self.field_ticks = self.field_ticks.saturating_add(1);
        }
        self.hit_delay = self.hit_delay.saturating_sub(1);
        if self.mode != Mode::Free {
            self.guided(hits);
            self.clamp_speed();
            return;
        }
        self.debounce = self.debounce.saturating_sub(1);
        self.sling_delay = self.sling_delay.saturating_sub(1);
        self.vel.y += GRAVITY * self.gravity() * DT;
        let ball_radius = self.radius();
        let ghost = self.core == CoreType::BlackwallGhost;
        for (slot, (kind, p)) in ICE_PORTS.into_iter().enumerate() {
            if kind != IceKind::EmGravityWell || self.ice_mask & (1 << slot) == 0 {
                continue;
            }
            let pull = p - self.p;
            let distance = pull.len();
            if distance < 102. {
                let pulse = 1. + 0.3 * (f32::from(self.swivel_clock) * 0.04).sin();
                self.vel = self.vel + pull.unit() * (720. * pulse * (1. - distance / 102.) * DT);
            }
        }
        let mut time = 0.;
        // Consume only certified clear flight. In a contact jam discard leftover time.
        for _ in 0..10 {
            let rem = DT - time;
            if rem <= 1e-7 {
                break;
            }
            let motion = self.vel * rem;
            let mut best = Contact::default();
            if self.vel.y > 0. && self.p.x > 370. {
                best.segment(
                    self.p,
                    motion,
                    GATE[0],
                    GATE[1],
                    ball_radius + 1.,
                    Surface::Wall,
                );
            }
            best.segment(
                self.p,
                motion,
                HINGE,
                gate_tip(self.gate_angle),
                ball_radius + 2.,
                Surface::Diverter,
            );
            if self.post {
                best.segment(self.p, motion, POST, POST, ball_radius + 8., Surface::Post);
            }
            for (segments, surface) in [
                (WALLS, Surface::Wall),
                (INLANE_GUIDES, Surface::Guide),
                (SPLITTER, Surface::Wall),
            ] {
                for &(a, b) in segments {
                    best.segment(self.p, motion, a, b, ball_radius + 1.5, surface);
                }
            }
            for mut tri in SLINGS {
                tri[1].y -= [0., 6., 12.][self.hardware[3] as usize];
                for edge in 0..3 {
                    best.segment(
                        self.p,
                        motion,
                        tri[edge],
                        tri[(edge + 1) % 3],
                        ball_radius + 1.,
                        Surface::Sling,
                    );
                }
            }
            if !ghost {
                for (node, (_, p)) in ICE_PORTS.into_iter().enumerate() {
                    if (self.p - p).len() > ICE_RADIUS + 1. {
                        self.overlap &= !(64 << node as u8);
                    }
                    if self.ice_mask & (1 << node) != 0 {
                        best.segment(self.p, motion, p, p, ICE_RADIUS, Surface::Ice(node));
                    }
                }
                for (i, &p) in POPS.iter().enumerate() {
                    best.segment(
                        self.p,
                        motion,
                        p,
                        p,
                        ball_radius + [15., 13., 17.][self.hardware[0] as usize],
                        Surface::Pop(i),
                    );
                }
                for (i, &p) in DROPS.iter().enumerate() {
                    if !dropped[i] {
                        best.segment(
                            self.p,
                            motion,
                            p - vec2(5. + self.hardware[2] as f32, 4.),
                            p + vec2(5. + self.hardware[2] as f32, 4.),
                            ball_radius + 2.,
                            Surface::Drop(i),
                        );
                    }
                }
            }
            for i in 0..3 {
                let lift = old[i] + (new[i] - old[i]) * time / DT;
                if let Some(c) = flipper_contact(i, self.p, motion, lift, new[i], ball_radius) {
                    best.take(c);
                }
            }
            let prev = self.p;
            self.p = self.p + motion * best.t.min(1.);
            if ghost {
                let mut entered = |bit: u16, at: Vec2, reach: f32, hit: Hit| {
                    if self.overlap & bit == 0
                        && distance_to_segment(at, prev, self.p).len() <= reach
                    {
                        hits.push(hit);
                    }
                    if (self.p - at).len() <= reach {
                        self.overlap |= bit;
                    } else {
                        self.overlap &= !bit;
                    }
                };
                for (i, at) in POPS.into_iter().enumerate() {
                    entered(
                        1 << i,
                        at,
                        ball_radius + [15., 13., 17.][self.hardware[0] as usize],
                        Hit::Pop(i),
                    );
                }
                for (i, at) in DROPS.into_iter().enumerate() {
                    if !dropped[i] {
                        entered(8 << i, at, ball_radius + 7., Hit::Drop(i));
                    }
                }
                for (node, (_, p)) in ICE_PORTS.into_iter().enumerate() {
                    if self.ice_mask & (1 << node) != 0 {
                        entered(64 << node as u8, p, ICE_RADIUS, Hit::Ice(node));
                    }
                }
            }
            // Direction-sensitive mouths; detect crossings along each clear flight segment.
            if self.p.y < prev.y {
                for (i, &arrow) in CHEVRONS.iter().enumerate() {
                    if crosses(prev, self.p, arrow, CHEVRON_HALF_WIDTH, true) {
                        hits.push(Hit::Chevron(i));
                    }
                }
            }
            for (i, lane) in LANES.iter().enumerate() {
                if crosses(prev, self.p, *lane, 16., false) {
                    hits.push(Hit::Lane(i, false));
                }
            }
            if !self.dashing && distance_to_segment(SWIVEL, prev, self.p).len() <= 13. {
                self.p = SWIVEL;
                self.vel = Vec2::default();
                self.track(Mode::Swivel);
                break;
            }
            if self.trauma_active
                && self.overlap & 1024 == 0
                && distance_to_segment(TRAUMA, prev, self.p).len() <= ball_radius + 10.
            {
                self.overlap |= 1024;
                hits.push(Hit::Trauma);
            } else if (self.p - TRAUMA).len() > ball_radius + 11. {
                self.overlap &= !1024;
            }
            if !self.dashing
                && self.eject_cooldown == 0
                && distance_to_segment(POD, prev, self.p).len() <= POD_MOUTH
            {
                self.p = POD;
                self.vel = Vec2::default();
                self.track(Mode::BoostEjector);
                hits.push(Hit::Boost);
                break;
            }
            if !self.dashing && distance_to_segment(SAUCER, prev, self.p).len() < 13. {
                self.p = SAUCER;
                self.vel = Vec2::default();
                self.track(Mode::Saucer);
                break;
            }
            if self.kicker && self.p.x < 49. && crosses(prev, self.p, vec2(32., 465.), 24., false) {
                self.vel = vec2(145., -720.);
                hits.push(Hit::Kickback);
                break;
            }
            if crosses(prev, self.p, SPINNER, 21., true) && self.vel.y < -180. {
                hits.push(Hit::Spinner(self.vel.len()));
                if !self.dashing {
                    self.track(Mode::LeftOrbit);
                }
                break;
            }
            // The rail lip is pitched toward an early left shot. Cross its front face.
            let lip_y = |p: Vec2| vec2(p.x, p.y + (p.x - RAMP.x) * 3. / 14.);
            if crosses(lip_y(prev), lip_y(self.p), RAMP, 14., true)
                && self.vel.y < -250.
                && self.vel.x <= -0.18 * self.vel.y
            {
                if !self.dashing {
                    self.track(Mode::Ramp);
                }
                hits.push(Hit::Ramp);
                break;
            }
            if self.hardware[1] != 0
                && self.vel.y >= -480.
                && self.hit_delay == 0
                && distance_to_segment(RAMP, prev, self.p).len() < 18.
            {
                self.vel = if self.hardware[1] == 1 {
                    vec2(235., -460.)
                } else {
                    vec2(320., -240.)
                };
                hits.push(Hit::Ramp);
                break;
            }
            if crosses(prev, self.p, ORBIT, 42., true) && self.vel.y < -110. {
                self.approaching_gate = true;
                let midpoint = (HINGE + gate_tip(self.gate_angle)) * 0.5;
                self.vel = (midpoint - self.p).unit() * self.vel.len().max(320.);
                break;
            }
            if best.t > 1. {
                break;
            }
            time += rem * best.t;
            self.p = self.p + best.normal * (SKIN + best.depth);
            let mut surface_v = Vec2::default();
            let mut restitution = 0.63;
            match best.surface {
                Surface::Flip(i) => {
                    hits.push(Hit::FlipperTouch);
                    self.return_contact |= i < 2;
                    let omega = (new[i] - old[i]) * (if i == 0 { -1.02 } else { 1.02 }) / DT;
                    surface_v = (self.p - best.normal * ball_radius - PIVOTS[i]).perp() * omega;
                    // The rubber near a fully raised pivot beds a slow ball into the cradle.
                    // A falling bat or a nudge immediately releases the catch.
                    if old[i] == 1.
                        && new[i] == 1.
                        && best.normal.y < -0.5
                        && (self.p - PIVOTS[i]).len() < 27.
                        && self.vel.len() < 96.
                    {
                        self.vel = Vec2::default();
                        self.slow = 0;
                        break;
                    }
                    if old[i] == 1. && new[i] == 1. {
                        let tangent = best.normal.perp();
                        self.vel = self.vel - tangent * (self.vel.dot(tangent) * 0.72);
                        restitution = 0.18;
                    } else {
                        restitution = if omega.abs() < 0.1 { 0.14 } else { 0.83 };
                    }
                    if new[i] > old[i] && surface_v.len() > 85. {
                        self.nest_armed = true;
                        hits.push(Hit::Flip(i));
                        if best.normal.y < -0.4 {
                            let radius =
                                (self.p - best.normal * (ball_radius + FLIP_RADIUS) - PIVOTS[i])
                                    .len();
                            let ratio = (radius / LENGTH[i]).clamp(0., 1.);
                            let side = if i == 0 { 1. } else { -1. };
                            let clearance = if i == 1 {
                                ((ratio - 0.54).abs() * 50.).min(8.)
                            } else {
                                0.
                            };
                            let angle = ((ratio - 0.22) * 106. - 12. - clearance
                                + new[i] * 4.
                                + if i == 1 {
                                    (ratio - 0.70).max(0.) * 26.
                                } else {
                                    (ratio - 0.70).max(0.) * 30.
                                })
                            .to_radians()
                                * side;
                            // The short lever near the pivot transfers less rubber velocity.
                            // The right return bat has a shorter dead zone for its cross-table shot.
                            let inner = if i == 1 { 0.22 } else { 0.27 };
                            let leverage = (ratio / inner).min(1.);
                            let speed = (160. + 1740. * ratio).min(1500.)
                                * leverage
                                * leverage
                                * if i == 1 {
                                    1. + (ratio - 0.72).max(0.) * 1.65
                                } else {
                                    1.
                                };
                            self.vel = vec2(angle.sin(), -angle.cos())
                                * (speed * self.core.speed() / self.core.mass());
                            continue;
                        }
                    }
                }
                Surface::Sling => {
                    if self.sling_delay == 0 {
                        surface_v = best.normal * 100.;
                        hits.push(Hit::Sling(self.p - best.normal * ball_radius));
                        self.sling_delay = 36;
                    }
                }
                Surface::Pop(i) => {
                    if self.debounce == 0 {
                        surface_v = best.normal * (119. + 30. * heavy as f32);
                        self.debounce = 29;
                        hits.push(Hit::Pop(i));
                        // Inner bumpers pass the ball around the triangle with real
                        // free flight between rubber contacts. The final kick exits downfield.
                        let center = (POPS[0] + POPS[1] + POPS[2]) * (1. / 3.);
                        if self.nest_left > 0
                            || self.nest_armed && best.normal.dot((center - POPS[i]).unit()) > 0.72
                        {
                            self.nest_armed = false;
                            self.debounce = 4;
                            if self.nest_left == 0 {
                                self.nest_left =
                                    4 + (self.id.wrapping_add(self.field_ticks as u32) % 5) as u8;
                            }
                            self.nest_left -= 1;
                            if self.nest_left > 0 {
                                let next = if (POPS[(i + 1) % 3] - self.p).dot(best.normal) > 0. {
                                    (i + 1) % 3
                                } else {
                                    (i + 2) % 3
                                };
                                self.vel = (POPS[next] - self.p).unit()
                                    * (560. * self.core.speed() / self.core.mass());
                            } else {
                                self.vel = (center - self.p).unit()
                                    * (650. * self.core.speed() / self.core.mass());
                            }
                            continue;
                        }
                    }
                    restitution = 0.92;
                }
                Surface::Ice(node) => {
                    let bit = 64 << node as u8;
                    if self.overlap & bit == 0 {
                        hits.push(Hit::Ice(node));
                        self.overlap |= bit;
                    }
                }
                Surface::Drop(i) => hits.push(Hit::Drop(i)),
                Surface::Post => {
                    if self.vel.dot(best.normal) < 0. {
                        hits.push(Hit::PostSave);
                        surface_v = best.normal * 105.;
                    }
                }
                Surface::Diverter if !self.dashing && self.approaching_gate => {
                    if lock_lit {
                        self.track(Mode::Divert);
                        hits.push(Hit::Lock);
                    } else {
                        self.track(Mode::Orbit);
                        hits.push(Hit::Orbit);
                    }
                    break;
                }
                Surface::Guide => self.return_contact = true,
                Surface::Diverter | Surface::Wall => {}
            }
            let inward = (self.vel - surface_v * (self.core.speed() / self.core.mass()))
                .dot(best.normal)
                .min(0.);
            self.vel =
                self.vel - best.normal * ((1. + restitution * self.core.restitution()) * inward);
            self.clamp_speed();
        }
        // A contact jam may exhaust the solver budget while a bat is still rotating.
        // Resolve its final pose before handing the ball to the next substep.
        for (i, &lift) in new.iter().enumerate() {
            if lift != old[i] {
                let offset = distance_to_segment(self.p, PIVOTS[i], tip(i, lift));
                let penetration = ball_radius + FLIP_RADIUS - offset.len();
                if penetration > 0. {
                    self.p = self.p + offset.unit() * (penetration + SKIN);
                }
            }
        }
        self.clamp_speed();
        self.slow = if self.vel.len() < 40. {
            self.slow + 1
        } else {
            0
        };
        if self.slow >= 480 {
            self.vel = self.vel + vec2(if self.p.x < 193. { 65. } else { -65. }, -110.);
            self.slow = 0;
        }
    }
}
fn spline(p: &[Vec2; 6], u: f32) -> Vec2 {
    let t = u.clamp(0., 1.) * 5.;
    let i = (t as usize).min(4);
    let f = t - i as f32;
    let (a, b, c, d) = (p[i.saturating_sub(1)], p[i], p[i + 1], p[(i + 2).min(5)]);
    b + ((c - a) * f
        + (a * 2. - b * 5. + c * 4. - d) * (f * f)
        + (b * 3. - c * 3. + d - a) * (f * f * f))
        * 0.5
}
fn crosses(a: Vec2, b: Vec2, center: Vec2, width: f32, up: bool) -> bool {
    let crossed = if up {
        a.y >= center.y && b.y < center.y
    } else {
        a.y < center.y && b.y >= center.y
    };
    crossed && (a.x + (b.x - a.x) * (center.y - a.y) / (b.y - a.y) - center.x).abs() < width
}
pub fn distance_to_segment(p: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let d = b - a;
    p - (a + d * ((p - a).dot(d) / d.dot(d).max(1e-12)).clamp(0., 1.))
}
#[derive(Clone, Copy)]
enum Surface {
    Ice(usize),
    Guide,
    Post,
    Diverter,
    Wall,
    Pop(usize),
    Flip(usize),
    Drop(usize),
    Sling,
}
#[derive(Clone, Copy)]
struct Contact {
    t: f32,
    normal: Vec2,
    depth: f32,
    surface: Surface,
}
impl Default for Contact {
    fn default() -> Self {
        Self {
            t: 2.,
            normal: vec2(0., -1.),
            depth: 0.,
            surface: Surface::Wall,
        }
    }
}
impl Contact {
    fn take(&mut self, c: Self) {
        if c.t < self.t {
            *self = c;
        }
    }
    // Ray against a capsule: two parallel offset faces and the two circular end caps.
    fn segment(&mut self, p: Vec2, d: Vec2, a: Vec2, b: Vec2, r: f32, surface: Surface) {
        if p.x.min(p.x + d.x) > a.x.max(b.x) + r
            || p.x.max(p.x + d.x) < a.x.min(b.x) - r
            || p.y.min(p.y + d.y) > a.y.max(b.y) + r
            || p.y.max(p.y + d.y) < a.y.min(b.y) - r
        {
            return;
        }
        let delta = distance_to_segment(p, a, b);
        let depth = r - delta.len();
        if depth > 0. {
            let normal = if delta.len() > 1e-6 {
                delta.unit()
            } else {
                (d * -1.).unit()
            };
            self.take(Self {
                t: 0.,
                normal,
                depth,
                surface,
            });
            return;
        }
        let axis = (b - a).unit();
        let n = axis.perp();
        for normal in [n, n * -1.] {
            let speed = d.dot(normal);
            if speed >= -1e-8 {
                continue;
            }
            let t = (r - (p - a).dot(normal)) / speed;
            if (0. ..=1.).contains(&t) && (0. ..=(b - a).len()).contains(&(p + d * t - a).dot(axis))
            {
                self.take(Self {
                    t,
                    normal,
                    depth: 0.,
                    surface,
                });
            }
        }
        for c in [a, b] {
            let q = p - c;
            let k = q.dot(d);
            let disc = k * k - d.dot(d) * (q.dot(q) - r * r);
            if k < 0. && disc >= 0. {
                let t = (q.dot(q) - r * r) / (-k + disc.sqrt());
                if (0. ..=1.).contains(&t) {
                    self.take(Self {
                        t,
                        normal: (q + d * t).unit(),
                        depth: 0.,
                        surface,
                    });
                }
            }
        }
    }
}
// Conservative advancement against the actual rotating capsule. The distance
// function is Lipschitz with bound |ball travel| + tip arc length over the interval.
fn flipper_contact(
    i: usize,
    p: Vec2,
    d: Vec2,
    start: f32,
    end: f32,
    ball_radius: f32,
) -> Option<Contact> {
    let pivot = PIVOTS[i];
    let radius = ball_radius + FLIP_RADIUS;
    if distance_to_segment(pivot, p, p + d).len() > LENGTH[i] + radius + SKIN {
        return None;
    }
    let bound = d.len() + LENGTH[i] * 1.02 * (end - start).abs();
    let mut t = 0.;
    for _ in 0..96 {
        let delta = distance_to_segment(p + d * t, pivot, tip(i, start + (end - start) * t));
        let gap = delta.len() - radius;
        if gap < 0.0005 {
            return Some(Contact {
                t,
                normal: delta.unit(),
                depth: (-gap).max(0.),
                surface: Surface::Flip(i),
            });
        }
        if gap > bound * (1. - t) || bound == 0. {
            return None;
        }
        t += gap / bound;
    }
    // Unresolved grazing contact: stop on the last certified safe position.
    let delta = distance_to_segment(p + d * t, pivot, tip(i, start + (end - start) * t));
    Some(Contact {
        t,
        normal: delta.unit(),
        depth: 0.,
        surface: Surface::Flip(i),
    })
}

#[cfg(test)]
#[path = "physics_tests.rs"]
mod tests;
