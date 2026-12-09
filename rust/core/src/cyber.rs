use crate::{CRYSTALS, RAMP, Vec2, vec2};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(u8)]
pub enum CoreType {
    Sandevistan,
    NanoSplit,
    BlackwallGhost,
    GorillaHeavy,
}

impl CoreType {
    pub const CYCLE: [Self; 4] = [
        Self::NanoSplit,
        Self::GorillaHeavy,
        Self::Sandevistan,
        Self::BlackwallGhost,
    ];
    pub fn speed(self) -> f32 {
        if self == Self::Sandevistan { 1.10 } else { 1. }
    }
    pub fn mass(self) -> f32 {
        if self == Self::GorillaHeavy { 1.6 } else { 1. }
    }
    pub fn restitution(self) -> f32 {
        if self == Self::GorillaHeavy { 0.65 } else { 1. }
    }
    pub fn hit_credit(self) -> u8 {
        if self == Self::Sandevistan { 2 } else { 1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(u8)]
pub enum Daemon {
    ArcJump,
    SandyResonance,
    NoSafetyOverdrive,
    ShieldCounter,
    IceFeedback,
    ShatterSplit,
    HighVoltageCombo,
    PsychoSurge,
}

impl Daemon {
    pub const ALL: [Self; 8] = [
        Self::ArcJump,
        Self::SandyResonance,
        Self::NoSafetyOverdrive,
        Self::ShieldCounter,
        Self::IceFeedback,
        Self::ShatterSplit,
        Self::HighVoltageCombo,
        Self::PsychoSurge,
    ];
    pub fn bit(self) -> u8 {
        1 << self as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Reward {
    Equip(Daemon),
    Expand(CoreType),
}

impl Reward {
    pub fn id(self) -> i32 {
        match self {
            Self::Equip(d) => d as i32,
            Self::Expand(c) => 8 + c as i32,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(u8)]
pub enum IceKind {
    LogicBomb,
    RampIceLock,
    EmGravityWell,
}
impl IceKind {
    pub const ALL: [Self; 3] = [Self::LogicBomb, Self::RampIceLock, Self::EmGravityWell];
    pub fn center(self) -> Vec2 {
        match self {
            Self::LogicBomb => CRYSTALS[0],
            Self::RampIceLock => RAMP + vec2(0., 9.),
            Self::EmGravityWell => CRYSTALS[1],
        }
    }
    pub fn radius(self) -> f32 {
        if self == Self::RampIceLock { 22. } else { 14. }
    }
    pub fn bit(self) -> u8 {
        1 << self as u8
    }
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct IceNode {
    pub kind: IceKind,
    pub hp: u8,
    pub frames_left: u16,
}
impl IceNode {
    pub fn new(kind: IceKind) -> Self {
        Self {
            kind,
            hp: if kind == IceKind::RampIceLock { 2 } else { 1 },
            frames_left: match kind {
                IceKind::LogicBomb => 300,
                IceKind::RampIceLock => 0,
                IceKind::EmGravityWell => 480,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub enum ArcKind {
    Blackwall,
    ArcJump,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct ToyArc {
    pub kind: ArcKind,
    pub ball: u32,
    pub from: Vec2,
    pub to: Vec2,
    pub age: u8,
}
