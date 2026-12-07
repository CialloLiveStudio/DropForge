use serde::{Deserialize, Serialize};

use crate::battle::UnitStats;

pub const WIDTH: f32 = 640.0;
pub const HEIGHT: f32 = 360.0;
pub const BOARD_BOTTOM: f32 = 223.0;
pub const GROUND_Y: f32 = 324.0;
pub const TICKS_PER_SECOND: u32 = 60;
pub const DT: f32 = 1.0 / TICKS_PER_SECOND as f32;
pub(crate) const BOARD_LEFT: f32 = 48.0;
pub(crate) const BOARD_RIGHT: f32 = 592.0;
pub(crate) const PREVIEW_TICKS: u32 = 600;
const GRAVITY: f32 = 510.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub(crate) fn snapped(self) -> Option<Self> {
        let p = Self::new((self.x / 4.0).round() * 4.0, (self.y / 4.0).round() * 4.0);
        ((BOARD_LEFT..=BOARD_RIGHT).contains(&p.x) && (32.0..=212.0).contains(&p.y)).then_some(p)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DropPort {
    LeftCenter,
    #[default]
    Center,
    RightCenter,
}

impl DropPort {
    pub const fn x(self) -> f32 {
        match self {
            Self::LeftCenter => 200.0,
            Self::Center => 320.0,
            Self::RightCenter => 440.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DropZone {
    Left,
    Middle,
    Right,
}

impl DropZone {
    pub fn at(x: f32) -> Self {
        if x < 220.0 {
            Self::Left
        } else if x < 420.0 {
            Self::Middle
        } else {
            Self::Right
        }
    }

    pub(crate) fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trait {
    Anvil,
    Blade,
    Bow,
    Bomb,
    Venom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Traits {
    pub anvil: u16,
    pub blade: u16,
    pub bow: u16,
    pub bomb: u16,
    pub venom: u16,
}

impl Traits {
    pub fn add(&mut self, kind: Trait) {
        let stack = match kind {
            Trait::Anvil => &mut self.anvil,
            Trait::Blade => &mut self.blade,
            Trait::Bow => &mut self.bow,
            Trait::Bomb => &mut self.bomb,
            Trait::Venom => &mut self.venom,
        };
        *stack = stack.saturating_add(1);
    }

    pub fn total(self) -> u32 {
        [self.anvil, self.blade, self.bow, self.bomb, self.venom]
            .into_iter()
            .map(u32::from)
            .sum()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RampTilt {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PieceKind {
    Peg(Trait),
    Ramp(RampTilt),
    Spring,
    Splitter,
}

impl PieceKind {
    pub const SHOP_POOL: [Self; 8] = [
        Self::Peg(Trait::Anvil),
        Self::Peg(Trait::Blade),
        Self::Peg(Trait::Bow),
        Self::Peg(Trait::Bomb),
        Self::Peg(Trait::Venom),
        Self::Ramp(RampTilt::Right),
        Self::Spring,
        Self::Splitter,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub id: u64,
    pub at: Point,
    pub kind: PieceKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarbleStage {
    Board,
    Airdrop,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Marble {
    pub id: u64,
    pub parent: Option<u64>,
    pub at: Point,
    pub velocity: Point,
    pub traits: Traits,
    pub spring_hits: u8,
    pub split_depth: u8,
    pub stage: MarbleStage,
    board_ticks: u32,
    still_ticks: u32,
    escape_ticks: u8,
    contacts: Vec<u64>,
}

impl Marble {
    pub fn new(id: u64, port: DropPort) -> Self {
        Self {
            id,
            parent: None,
            at: Point::new(port.x(), 0.0),
            velocity: Point::new(0.0, 55.0),
            traits: Traits::default(),
            spring_hits: 0,
            split_depth: 0,
            stage: MarbleStage::Board,
            board_ticks: 0,
            still_ticks: 0,
            escape_ticks: 0,
            contacts: Vec::new(),
        }
    }

    pub fn scale(&self) -> f32 {
        1.2_f32.powi(i32::from(self.spring_hits))
            * (1.0 + 0.025 * self.traits.total().min(12) as f32)
    }

    pub fn stat_multiplier(&self) -> f32 {
        1.25_f32.powi(i32::from(self.spring_hits))
    }

    pub fn stats(&self) -> UnitStats {
        UnitStats::forged(self.traits, self.stat_multiplier())
    }

    pub fn aura_rgb(&self) -> [u8; 3] {
        let stacks = self.traits.total();
        if stacks == 0 {
            return [213, 219, 229];
        }
        let mut rgb = [0_u32; 3];
        for (count, color) in [
            (self.traits.anvil, [111, 160, 212]),
            (self.traits.blade, [239, 78, 112]),
            (self.traits.bow, [239, 198, 73]),
            (self.traits.bomb, [250, 133, 62]),
            (self.traits.venom, [104, 221, 125]),
        ] {
            for (channel, value) in rgb.iter_mut().zip(color) {
                *channel += u32::from(count) * value;
            }
        }
        rgb.map(|value| (value / stacks) as u8)
    }

    pub fn trail_strength(&self) -> f32 {
        (self.traits.total() as f32 * 0.15 + f32::from(self.spring_hits) * 0.2).min(1.0)
    }

    pub(crate) fn step(
        &mut self,
        pieces: &[Piece],
        mut changed: impl FnMut(ForgeChange),
    ) -> Motion {
        if self.stage == MarbleStage::Airdrop {
            self.velocity.y += GRAVITY * DT;
            self.at.y += self.velocity.y * DT;
            if self.at.y >= GROUND_Y {
                self.at.y = GROUND_Y;
                return Motion::Land;
            }
            return Motion::Move;
        }

        self.board_ticks += 1;
        let speed_sq = self.velocity.x * self.velocity.x + self.velocity.y * self.velocity.y;
        self.still_ticks = if speed_sq < 12.0 * 12.0 {
            self.still_ticks + 1
        } else {
            0
        };
        let unstick =
            self.board_ticks > 8 * TICKS_PER_SECOND || self.still_ticks > TICKS_PER_SECOND * 3 / 2;
        if unstick {
            self.board_ticks = 0;
            self.still_ticks = 0;
            self.escape_ticks = 18;
            self.velocity = Point::new(0.0, 320.0);
            changed(ForgeChange::Unstick);
        }

        let previous = self.at;
        self.velocity.y = (self.velocity.y + GRAVITY * DT).min(340.0);
        self.at.x += self.velocity.x * DT;
        self.at.y += self.velocity.y * DT;
        let radius = 6.0 * self.scale();
        let bounded_x = self.at.x.clamp(BOARD_LEFT + radius, BOARD_RIGHT - radius);
        if bounded_x != self.at.x {
            self.at.x = bounded_x;
            self.velocity.x *= -0.72;
        }
        if self.at.y < 0.0 {
            self.at.y = 0.0;
            self.velocity.y = self.velocity.y.abs() * 0.4;
        }
        if self.at.y >= BOARD_BOTTOM {
            let fraction = (BOARD_BOTTOM - previous.y) / (self.at.y - previous.y);
            self.at.x = previous.x + (self.at.x - previous.x) * fraction;
            self.at.y = BOARD_BOTTOM;
            self.stage = MarbleStage::Airdrop;
            self.velocity.x = 0.0;
            return Motion::Exit;
        }
        if self.escape_ticks > 0 {
            self.escape_ticks -= 1;
            return Motion::Move;
        }

        // Separate solid contacts from the downward crossing used by the ramp.
        let prior_contacts = std::mem::take(&mut self.contacts);
        for piece in pieces {
            let dx = self.at.x - piece.at.x;
            let dy = self.at.y - piece.at.y;
            if let PieceKind::Ramp(tilt) = piece.kind {
                let slope = if tilt == RampTilt::Right { 0.5 } else { -0.5 };
                let old_height = previous.y - piece.at.y - slope * (previous.x - piece.at.x);
                let height = dy - slope * dx;
                if dx.abs() <= 24.0 && old_height < -radius && height >= -radius {
                    self.at.y -= height + radius;
                    self.velocity = Point::new(slope.signum() * 225.0, 60.0);
                }
                continue;
            }

            let contact_radius = radius + 10.0;
            let distance_sq = dx * dx + dy * dy;
            if distance_sq > contact_radius * contact_radius {
                continue;
            }
            self.contacts.push(piece.id);
            if prior_contacts.contains(&piece.id) {
                continue;
            }
            match piece.kind {
                PieceKind::Peg(kind) => {
                    self.traits.add(kind);
                    // Offset hits bend the path. A centered hit forges without blocking a stack.
                    self.velocity.x = (self.velocity.x + dx * 1.8).clamp(-260.0, 260.0);
                    changed(ForgeChange::Trait(kind, self.traits));
                }
                PieceKind::Spring if self.spring_hits < 3 => {
                    self.spring_hits += 1;
                    self.at.y = piece.at.y - contact_radius;
                    let direction = if dx.abs() > 1.0 { dx } else { self.velocity.x };
                    self.velocity.x = if direction > 0.0 { 180.0 } else { -180.0 };
                    self.velocity.y = -205.0;
                    changed(ForgeChange::Spring(self.spring_hits));
                }
                PieceKind::Splitter if self.split_depth < 2 => return Motion::Split,
                _ => {}
            }
        }
        Motion::Move
    }

    pub(crate) fn split(&self, right_id: u64) -> [Self; 2] {
        let mut left = self.clone();
        let mut right = self.clone();
        right.id = right_id;
        right.parent = Some(self.id);
        for (child, direction) in [(&mut left, -1.0), (&mut right, 1.0)] {
            child.split_depth += 1;
            child.at.x = (child.at.x + direction * 8.0).clamp(BOARD_LEFT, BOARD_RIGHT);
            child.velocity = Point::new(direction * 155.0, 105.0);
        }
        [left, right]
    }
}

pub(crate) enum Motion {
    Move,
    Split,
    Exit,
    Land,
}

pub(crate) enum ForgeChange {
    Trait(Trait, Traits),
    Spring(u8),
    Unstick,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    pub id: u64,
    pub parent: Option<u64>,
    /// Where this trace branches from its parent, for joining the preview polylines.
    pub branch_at: Option<Point>,
    pub start_tick: u32,
    /// One sample per tick, starting at `start_tick`.
    pub points: Vec<Point>,
    pub changes: Vec<TraceTraits>,
    pub exit: Option<Point>,
    pub landing: Option<Point>,
    pub traits: Traits,
    pub spring_hits: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceTraits {
    pub tick: u32,
    pub traits: Traits,
    pub spring_hits: u8,
}

impl Trace {
    pub fn sample(&self, tick: u32) -> Option<(Point, TraceTraits)> {
        let point = *self
            .points
            .get(tick.checked_sub(self.start_tick)? as usize)?;
        let traits = self.changes.iter().rfind(|sample| sample.tick <= tick)?;
        Some((point, *traits))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Preview {
    pub traces: Vec<Trace>,
    pub completed: bool,
    pub ticks: u32,
}

impl Preview {
    pub(crate) fn run(port: DropPort, pieces: &[Piece]) -> Self {
        let mut preview = Self::default();
        let mut next_id = 2;
        let mut marbles = vec![Marble::new(1, port)];
        preview.add(&marbles[0], 0, None);
        for tick in 1..=PREVIEW_TICKS {
            preview.ticks = tick;
            let mut active = Vec::new();
            for mut marble in marbles {
                let motion = marble.step(pieces, |_| {});
                let trace = &mut preview.traces[(marble.id - 1) as usize];
                trace.points.push(marble.at);
                if trace.traits != marble.traits || trace.spring_hits != marble.spring_hits {
                    trace.traits = marble.traits;
                    trace.spring_hits = marble.spring_hits;
                    trace.changes.push(TraceTraits {
                        tick,
                        traits: marble.traits,
                        spring_hits: marble.spring_hits,
                    });
                }
                match motion {
                    Motion::Split => {
                        let [left, right] = marble.split(next_id);
                        next_id += 1;
                        *trace
                            .points
                            .last_mut()
                            .expect("split was sampled this tick") = left.at;
                        preview.add(&right, tick, Some(marble.at));
                        active.extend([left, right]);
                    }
                    Motion::Exit => {
                        trace.exit = Some(marble.at);
                        active.push(marble);
                    }
                    Motion::Land => trace.landing = Some(marble.at),
                    _ => active.push(marble),
                }
            }
            if active.is_empty() {
                preview.completed = true;
                break;
            }
            marbles = active;
        }
        preview
    }

    fn add(&mut self, marble: &Marble, tick: u32, branch_at: Option<Point>) {
        self.traces.push(Trace {
            id: marble.id,
            parent: marble.parent,
            branch_at,
            start_tick: tick,
            points: vec![marble.at],
            changes: vec![TraceTraits {
                tick,
                traits: marble.traits,
                spring_hits: marble.spring_hits,
            }],
            exit: None,
            landing: None,
            traits: marble.traits,
            spring_hits: marble.spring_hits,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn centered(kind: PieceKind) -> Piece {
        Piece {
            id: 100,
            at: Point::new(320.0, 100.0),
            kind,
        }
    }

    fn approach(marble: &mut Marble) {
        marble.at = Point::new(320.0, 85.0);
        marble.velocity = Point::new(0.0, 100.0);
        marble.contacts.clear();
    }

    #[test]
    fn every_peg_stacks_and_changes_the_next_hit_snapshot() {
        let mut marble = Marble::new(1, DropPort::Center);
        let blank = marble.stats();
        for kind in [
            Trait::Anvil,
            Trait::Blade,
            Trait::Bow,
            Trait::Bomb,
            Trait::Venom,
        ] {
            let peg = centered(PieceKind::Peg(kind));
            for _ in 0..2 {
                let mut expected = marble.traits;
                expected.add(kind);
                approach(&mut marble);
                let mut hit = None;
                marble.step(&[peg], |change| {
                    if let ForgeChange::Trait(kind, traits) = change {
                        hit = Some((kind, traits));
                    }
                });
                assert_eq!(hit, Some((kind, expected)));
                marble.step(&[peg], |_| panic!("overlapping contact forged again"));
            }
        }
        assert_eq!(
            marble.traits,
            Traits {
                anvil: 2,
                blade: 2,
                bow: 2,
                bomb: 2,
                venom: 2
            }
        );
        let stats = marble.stats();
        assert!(
            stats.max_hp > blank.max_hp && stats.reduction > 0.0 && stats.knockback_resist > 0.0
        );
        assert!(stats.attack > blank.attack && stats.attacks_per_second > blank.attacks_per_second);
        assert!(stats.range > blank.range && stats.arrows == 2);
        assert!(marble.scale() > 1.0 && marble.trail_strength() > 0.0);
        assert_ne!(
            marble.aura_rgb(),
            Marble::new(2, DropPort::Center).aura_rgb()
        );
    }

    #[test]
    fn splitter_caps_two_generations_and_preserves_the_entire_forge() {
        let gate = centered(PieceKind::Splitter);
        let mut root = Marble::new(1, DropPort::Center);
        root.traits = Traits {
            anvil: 2,
            blade: 3,
            bow: 1,
            bomb: 4,
            venom: 5,
        };
        root.spring_hits = 2;
        approach(&mut root);
        assert!(matches!(root.step(&[gate], |_| {}), Motion::Split));
        let [mut left, mut right] = root.split(2);
        assert!(left.velocity.x < 0.0 && right.velocity.x > 0.0);
        assert!(left.velocity.y > 0.0 && right.velocity.y > 0.0);
        let mut leaves = Vec::new();
        for (branch, id) in [(&mut left, 3), (&mut right, 4)] {
            approach(branch);
            assert!(matches!(branch.step(&[gate], |_| {}), Motion::Split));
            leaves.extend(branch.split(id));
        }
        assert_eq!(leaves.len(), 4);
        for (leaf, id) in leaves.iter_mut().zip([1, 3, 2, 4]) {
            assert_eq!(leaf.id, id);
            assert_eq!(leaf.traits, root.traits);
            assert_eq!(leaf.stats(), root.stats());
            assert_eq!(leaf.spring_hits, root.spring_hits);
            approach(leaf);
            assert!(matches!(leaf.step(&[gate], |_| {}), Motion::Move));
        }
    }

    #[test]
    fn preview_synchronizes_split_branches_and_their_inherited_traits() {
        let preview = Preview::run(
            DropPort::Center,
            &[
                Piece {
                    id: 10,
                    at: Point::new(320.0, 32.0),
                    kind: PieceKind::Peg(Trait::Blade),
                },
                Piece {
                    id: 11,
                    at: Point::new(320.0, 64.0),
                    kind: PieceKind::Splitter,
                },
            ],
        );
        assert!(preview.completed);
        let [left, right] = preview.traces.as_slice() else {
            panic!("expected a pair of traces");
        };
        assert_eq!(right.parent, Some(left.id));
        let start = right.start_tick;
        assert!(right.sample(start - 1).is_none());
        let (left_point, left_traits) = left.sample(start).unwrap();
        let (right_point, right_traits) = right.sample(start).unwrap();
        let split = right.branch_at.unwrap();
        assert!(left_point.x < split.x && split.x < right_point.x);
        assert_eq!(left.sample(0).unwrap().1.traits, Traits::default());
        assert_eq!(left_traits.traits, right_traits.traits);
        assert_eq!(right_traits.traits.blade, 1);
        for trace in [left, right] {
            let last_tick = trace.start_tick + trace.points.len() as u32 - 1;
            assert_eq!(trace.sample(last_tick).unwrap().0, trace.landing.unwrap());
        }
    }

    #[test]
    fn spring_increases_size_and_stats_only_three_times() {
        let spring = centered(PieceKind::Spring);
        let mut marble = Marble::new(1, DropPort::Center);
        let blank = marble.stats();
        for hits in 1..=4 {
            approach(&mut marble);
            marble.step(&[spring], |_| {});
            assert_eq!(marble.spring_hits, hits.min(3));
            assert_eq!(marble.velocity.y < 0.0, hits <= 3);
        }
        assert!((marble.scale() - 1.728).abs() < 1e-6);
        assert!((marble.stats().max_hp - blank.max_hp * 1.953125).abs() < 1e-6);
    }

    #[test]
    fn watchdog_unsticks_only_after_each_strict_time_limit() {
        for low_speed in [false, true] {
            let mut marble = Marble::new(1, DropPort::Center);
            let limit = if low_speed { 90 } else { 480 };
            let mut unstuck = false;
            for tick in 0..=limit {
                marble.at.y = 100.0;
                marble.velocity = Point::new(0.0, if low_speed { 5.0 } else { 30.0 });
                marble.step(&[], |change| {
                    unstuck |= matches!(change, ForgeChange::Unstick)
                });
                assert_eq!(unstuck, tick == limit);
            }
            assert!(marble.velocity.y >= 320.0);
        }
    }

    #[test]
    fn dropping_through_the_open_board_freezes_the_interpolated_exit_x() {
        let mut marble = Marble::new(1, DropPort::Center);
        marble.at = Point::new(416.0, BOARD_BOTTOM - 1.0);
        marble.velocity = Point::new(150.0, 180.0);
        assert!(matches!(marble.step(&[], |_| {}), Motion::Exit));
        let x = marble.at.x;
        assert!(x > 416.0 && x < 418.5);
        assert_eq!(marble.velocity.x, 0.0);
        loop {
            let motion = marble.step(&[], |_| {});
            assert_eq!(marble.at.x.to_bits(), x.to_bits());
            if matches!(motion, Motion::Land) {
                break;
            }
        }
        assert_eq!(marble.at.y, GROUND_Y);
        assert_eq!(DropZone::at(219.99), DropZone::Left);
        assert_eq!(DropZone::at(220.0), DropZone::Middle);
        assert_eq!(DropZone::at(420.0), DropZone::Right);
    }
}
