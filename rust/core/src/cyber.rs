use crate::{CRYSTALS, Vec2, vec2};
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
        if self == Self::Sandevistan { 1.08 } else { 1. }
    }
    pub fn mass(self) -> f32 {
        if self == Self::GorillaHeavy { 1.5 } else { 1. }
    }
    pub fn restitution(self) -> f32 {
        if self == Self::GorillaHeavy { 0.65 } else { 1. }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(u8)]
pub enum Daemon {
    ArcBumper,
    DashReset,
    DominoCrash,
    BarrierOverdrive,
    MonowireRelay,
    ShatterSplit,
    VulnExecution,
    PsychoOverload,
}

impl Daemon {
    pub const ALL: [Self; 8] = [
        Self::ArcBumper,
        Self::DashReset,
        Self::DominoCrash,
        Self::BarrierOverdrive,
        Self::MonowireRelay,
        Self::ShatterSplit,
        Self::VulnExecution,
        Self::PsychoOverload,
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
    EmGravityWell,
}
// Two drones may finish charging together, and a well can outlive its caster's cooldown.
pub const ICE_PORTS: [(IceKind, Vec2); 4] = [
    (IceKind::LogicBomb, CRYSTALS[0]),
    (IceKind::EmGravityWell, CRYSTALS[1]),
    (IceKind::LogicBomb, vec2(253., 146.)),
    (IceKind::EmGravityWell, vec2(116., 255.)),
];
pub const ICE_RADIUS: f32 = 14.;
#[derive(Clone, Copy, Debug, Serialize)]
pub struct IceNode {
    pub kind: IceKind,
    pub frames_left: u16,
}
impl IceNode {
    pub fn new(kind: IceKind) -> Self {
        Self {
            kind,
            frames_left: match kind {
                IceKind::LogicBomb => 330,
                IceKind::EmGravityWell => 420,
            },
        }
    }
}
