use crate::ultimate::*;
use Kind::*;
use serde::Serialize;

pub const CAMP: f32 = 225.;
pub const OUTPOST: f32 = 780.;
pub const GROUND: f32 = 946.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
// Stable sprite IDs shared by the cabinet and round snapshots.
#[repr(u8)]
pub enum Kind {
    HeroBerserker = 9,
    HeroDemolisher = 10,
    HeroFrost = 11,
    HeroPaladin = 12,
    EnemyGrunt = 14,
    EnemyHeavy = 15,
    EnemyArcher = 16,
    EnemyHound = 17,
    EnemyBoss = 18,
    ShoulderDrone = 19,
    ShieldDrone = 20,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Intent {
    Melee,
    Ranged,
    Ultimate,
}

#[derive(Clone, Debug, Serialize)]
pub struct Unit {
    pub id: u32,
    pub kind: Kind,
    pub ally: bool,
    pub x: f32,
    pub y: f32,
    pub lane: u8,
    pub home: f32,
    pub anim: u8,
    pub hp: f32,
    pub max_hp: f32,
    pub intent_kind: Intent,
    pub intent_col: usize,
    pub intent_dmg: f32,
    pub intent_interruptible: bool,
    pub stun: u16,
    pub armor_break: u16,
    pub vulnerable: bool,
    pub ultimate: Ultimate,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Battle {
    pub units: Vec<Unit>,
    pub remaining: usize,
    pub quota: usize,
    pub elapsed: u32,
    next_id: u32,
}
impl Battle {
    pub(super) fn spawn(&mut self, kind: Kind, x: f32, lane: u8, hp: f32) {
        let ally = matches!(
            kind,
            HeroPaladin | HeroBerserker | HeroDemolisher | HeroFrost
        );
        self.units.push(Unit {
            id: self.next_id,
            kind,
            ally,
            x,
            home: x,
            lane,
            y: GROUND - 40. * f32::from(lane),
            hp,
            max_hp: hp,
            anim: 0,
            intent_kind: Intent::Melee,
            intent_dmg: 0.,
            intent_col: 0,
            intent_interruptible: false,
            stun: 0,
            armor_break: 0,
            vulnerable: false,
            ultimate: match kind {
                HeroPaladin => Ultimate::Dome,
                HeroBerserker => Ultimate::Jaunt,
                HeroFrost => Ultimate::Frost,
                _ => Ultimate::Slam,
            },
        });
        self.next_id += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(u8)]
pub enum Impact {
    Mortar,
    Pulse,
    Heavy,
    Death,
    Ultimate,
    Shatter,
    Jackpot,
    Merge,
    DropFlight,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct CabinetEffect {
    pub kind: Impact,
    pub from: crate::Vec2,
    pub x: f32,
    pub age: u8,
}
