use crate::game::{Modules, Rng};
use crate::ultimate::*;
use Kind::*;
use serde::Serialize;

pub const CAMP: f32 = 225.;
pub const BASE_MELEE_CONTACT_X: f32 = CAMP + 8.;
pub const OUTPOST: f32 = 780.;
pub const CRATES: [f32; 2] = [453., 605.];
pub const GROUND: f32 = 946.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Kind {
    Vanguard,
    Elite,
    Knight,
    Ranger,
    Sapper,
    Goblin,
    Guard,
    Archer,
    Berserker,
    Troll,
    Slime,
    Golem,
    Bombardier,
    Mage,
    Paladin,
    Raider,
    Runner,
    Warden,
    Hexer,
    HeroSniper,
    HeroBerserker,
    HeroDemolisher,
    HeroFrost,
    HeroPaladin,
    HeroAlchemist,
}
#[derive(Clone, Copy)]
struct Stats {
    hp: f32,
    atk: f32,
    speed: f32,
    range: f32,
    period: u16,
    armor: f32,
}
impl Kind {
    fn stats(self) -> Stats {
        let (hp, atk, speed, range, period, armor) = match self {
            Slime | Runner | Raider | Vanguard => (16., 3.2, 52., 16., 43, 0.),
            Elite | HeroSniper | HeroBerserker | HeroDemolisher | HeroFrost | HeroPaladin
            | HeroAlchemist => (36., 7., 62., 18., 38, 0.1),
            Golem | Paladin | Warden | Knight => (156., 21., 42., 22., 51, 0.53),
            Ranger => (40., 11., 51., 195., 27, 0.),
            Mage | Bombardier => (42., 19., 51., 135., 44, 0.),
            Sapper => (20., 38., 108., 18., 1, 0.),
            Goblin => (32., 6., 49., 15., 49, 0.),
            Guard => (88., 12., 32., 21., 54, 0.70),
            Archer | Hexer => (32., 7., 29., 170., 72, 0.),
            Berserker => (47., 11., 83., 18., 33, 0.08),
            Troll => (320., 28., 31., 29., 74, 0.35),
        };
        Stats {
            hp,
            atk: atk / 0.65,
            speed: speed * 0.65,
            range,
            period: (period as f32 / 0.65).round() as u16,
            armor,
        }
    }
    fn allied(self) -> bool {
        !matches!(self, Goblin | Guard | Archer | Hexer | Berserker | Troll)
    }
}
pub const WAVES: [&[Kind]; 5] = [
    &[
        Goblin, Goblin, Goblin, Goblin, Goblin, Goblin, Goblin, Goblin,
    ],
    &[Guard, Goblin, Goblin, Guard, Goblin, Guard, Goblin, Goblin],
    &[
        Guard, Archer, Goblin, Hexer, Guard, Goblin, Archer, Guard, Hexer,
    ],
    &[
        Guard, Berserker, Archer, Guard, Archer, Berserker, Berserker, Guard, Hexer, Berserker,
    ],
    &[
        Guard, Archer, Berserker, Guard, Archer, Guard, Berserker, Hexer, Guard, Berserker, Archer,
    ],
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum DropKind {
    Drain,
    Super,
    Tactical,
}

#[derive(Clone, Debug, Serialize)]
pub struct Unit {
    pub armor_break: u16,
    pub heavy_landing: bool,
    pub critical_arrival: bool,
    pub veteran_rank: u8,
    pub zone_drop: bool,
    pub moving: bool,
    pub crystal: Option<usize>,
    pub id: u32,
    pub kind: Kind,
    pub ally: bool,
    pub x: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub atk: f32,
    pub rally: bool,
    pub siege: bool,
    siege_windup: u16,
    pub shield: u16,
    pub burn: u16,
    pub poison: Vec<u16>,
    pub cooldown: u16,
    pub tier: u8,
    pub traits: u16,
    pub fall: u8,
    pub origin_y: f32,
    pub drop: DropKind,
    pub stun: u16,
    pub chill: u16,
    pub aura: u16,
    pub cabinet_kill: bool,
    pub hit_flash: u8,
    pub slash: u8,
    pub frenzy: u16,
    pub quality: f32,
    pub star: u8,
    pub ultimate: Ultimate,
    pub energy: f32,
    pub charge: u8,
    pub aim: f32,
    pub ascension: u8,
    pub frozen: u16,
    pub etched: u8,
    pub overcharged: bool,
    pub speed: f32,
    pub period: u16,
    volley: u8,
    venom: u8,
}
// The discriminants are the flat snapshot IDs, in sprite manifest order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Archetype {
    Shield,
    Lancer,
    Striker,
    PrismArcher,
    FrostMage,
    Mortar,
    Cleric,
    Storm,
    Sniper,
    DualBlade,
    Demolisher,
    FrostHero,
    TowerKnight,
    Alchemist,
    Grunt,
    ArmoredGuard,
    BowEnemy,
    AxeEnemy,
    SiegeTroll,
    PrismEnemy,
}

impl Unit {
    pub fn archetype(&self) -> Archetype {
        use Archetype::*;
        if self.star > 0 && self.kind == Elite {
            return match self.ultimate {
                Ultimate::Beam => Sniper,
                Ultimate::Jaunt => DualBlade,
                Ultimate::Slam => Demolisher,
                Ultimate::Frost => FrostHero,
                Ultimate::Dome => TowerKnight,
                Ultimate::Venom => Alchemist,
            };
        }
        match self.kind {
            HeroSniper => Sniper,
            HeroBerserker => DualBlade,
            HeroDemolisher => Demolisher,
            HeroFrost => FrostHero,
            HeroPaladin => TowerKnight,
            HeroAlchemist => Alchemist,
            Knight | Warden | Golem => Shield,
            Runner => Lancer,
            Vanguard | Elite | Slime | Sapper => Striker,
            Ranger => PrismArcher,
            Mage => FrostMage,
            Bombardier => Mortar,
            Paladin => Cleric,
            Raider => Storm,
            Goblin => Grunt,
            Guard => ArmoredGuard,
            Archer => BowEnemy,
            Hexer => PrismEnemy,
            Berserker => AxeEnemy,
            Troll => SiegeTroll,
        }
    }
    // Combat roles are independent of hero quality and inherited aura buffs.
    fn formation(&self) -> (f32, f32) {
        if self.star > 0 {
            return [
                (276., 220.),
                (435., 40.),
                (461., 34.),
                (352., 130.),
                (475., 25.),
                (322., 155.),
            ][self.ultimate as usize];
        }
        match self.kind {
            Bombardier => (282., 213.),
            Paladin | Raider => (348., 125.),
            Archer | Ranger => (290., 195.),
            Mage | Hexer => (355., 115.),
            Guard | Troll | Knight | Golem | Warden => (464., 25.),
            Elite if self.traits & 16 != 0 => (290., 195.),
            Elite if self.traits & (2 | 256) != 0 => (464., 25.),
            Elite if self.traits & (4 | 32 | 64) != 0 => (355., 115.),
            _ => (417., 45.),
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Shot {
    pub from: f32,
    pub to: f32,
    pub ally: bool,
    pub ticks: u8,
    pub fan: u8,
    pub style: u8,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Burst {
    pub x: f32,
    pub radius: f32,
    pub ticks: u8,
    pub fire: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct Battle {
    pub meteor_impact: bool,
    pub merges: Vec<(f32, f32)>,
    pub deaths: Vec<(Kind, f32, bool, u8, bool)>,
    pub bursts: Vec<Burst>,
    pub units: Vec<Unit>,
    pub shots: Vec<Shot>,
    pub camp_hp: f32,
    pub quota: usize,
    pub banner: u8,
    pub fuses: u8,
    pub shock: u8,
    pub invulnerable: u8,
    pub danger: bool,
    pub crates: [f32; 2],
    pub remaining: usize,
    pub elapsed: u32,

    pub zones: Vec<Zone>,
    pub arrivals: Vec<Unit>,
    pub star_ups: u32,
    pub casts: u32,
    next_spawn: u32,
    spawned: usize,
    next_id: u32,
}
impl Battle {
    pub fn new(wave: usize, camp_hp: f32) -> Self {
        let quota = Self::quota(wave);
        Self {
            bursts: vec![],
            meteor_impact: false,
            deaths: vec![],
            merges: vec![],
            units: vec![],
            shots: vec![],
            camp_hp,
            quota,
            banner: 0,
            fuses: 2,
            shock: 0,
            invulnerable: 0,
            danger: false,
            crates: [12.; 2],
            remaining: quota,
            elapsed: 0,
            zones: vec![],
            arrivals: vec![],
            star_ups: 0,
            casts: 0,
            next_spawn: 0,
            spawned: 0,
            next_id: 0,
        }
    }
    pub(crate) fn reserve_showcase_roster(&mut self, n: usize) {
        self.spawned = n;
        self.next_spawn = 360;
    }
    fn quota(wave: usize) -> usize {
        [7, 10, 12, 16, 25][wave - 1]
    }
    pub fn next_flag(&mut self, wave: usize) {
        self.elapsed = 0;
        self.spawned = 0;
        self.next_spawn = 0;
        self.quota = Self::quota(wave);
        self.remaining = self.quota;
        self.crates = [12.; 2];
        for u in &mut self.units {
            u.rally = u.ally;
            u.hp = (u.hp + u.max_hp * 0.25).min(u.max_hp);
        }
    }
    pub fn clash(&self) -> f32 {
        let enemy = self.frontline();
        let nearest = self
            .units
            .iter()
            .filter(|u| u.ally && u.fall == 0)
            .min_by(|a, b| (a.x - enemy).abs().total_cmp(&(b.x - enemy).abs()));
        (nearest.map_or(CAMP, |u| u.x) + enemy) * 0.5
    }
    pub fn spawn(&mut self, kind: Kind, x: f32, mult: f32, _mods: &Modules) {
        let crystal = if matches!(kind, Kind::Guard | Kind::Troll) {
            Some(self.free_crystal_slot())
        } else {
            None
        };
        let s = kind.stats();
        let hp = s.hp * mult;
        self.units.push(Unit {
            id: self.next_id,
            kind,
            ally: kind.allied(),
            x,
            hp,
            max_hp: hp,
            atk: s.atk * mult,
            rally: false,
            siege: false,
            siege_windup: 0,
            veteran_rank: 0,
            zone_drop: false,
            moving: false,
            armor_break: 0,
            heavy_landing: false,
            critical_arrival: false,
            crystal,
            shield: 0,
            burn: 0,
            poison: vec![],
            cooldown: 0,
            tier: 0,
            traits: 0,
            fall: 0,
            origin_y: GROUND,
            drop: DropKind::Drain,
            stun: 0,
            chill: 0,
            aura: 0,
            cabinet_kill: false,
            hit_flash: 0,
            slash: 0,
            frenzy: 0,
            quality: 1.,
            star: 0,
            ultimate: Ultimate::Slam,
            energy: 0.,
            charge: 0,
            aim: x,
            ascension: 0,
            frozen: 0,
            etched: 0,
            overcharged: false,
            speed: s.speed,
            period: s.period,
            volley: 1,
            venom: 0,
        });
        self.next_id += 1;
    }
    pub(crate) fn regular_count(&self) -> usize {
        self.units
            .iter()
            .filter(|u| u.ally && u.star == 0 && u.hp > 0.)
            .count()
    }
    pub(crate) fn merge_regular(&mut self, kind: Kind, shield: u16) -> Option<f32> {
        let recipient = self
            .units
            .iter_mut()
            .filter(|u| u.kind == kind && u.star == 0 && u.hp > 0.)
            .min_by_key(|u| (u.veteran_rank, u.id));
        if let Some(u) = recipient {
            if u.veteran_rank == 0 {
                u.hp *= 1.3;
                u.max_hp *= 1.3;
                u.atk *= 1.3;
            } else {
                self.banner = (self.banner + 1).min(20);
            }
            u.veteran_rank = u.veteran_rank.saturating_add(1);
            u.shield = u.shield.max(shield);
            Some(u.x)
        } else {
            self.banner = (self.banner + 1).min(20);
            None
        }
    }
    pub fn frontline(&self) -> f32 {
        self.units
            .iter()
            .filter(|u| !u.ally && u.hp > 0.)
            .map(|u| u.x)
            .fold(OUTPOST - 25., f32::min)
    }
    pub fn densest(&self) -> f32 {
        self.units
            .iter()
            .filter(|u| !u.ally && u.hp > 0.)
            .min_by_key(|a| {
                let count = self
                    .units
                    .iter()
                    .filter(|u| !u.ally && u.hp > 0. && (u.x - a.x).abs() <= 65.)
                    .count();
                (std::cmp::Reverse(count), a.x as i32)
            })
            .map_or(OUTPOST - 30., |u| u.x)
    }
    pub fn blast(&mut self, center: f32, radius: f32, damage: f32, burn: u16) {
        if radius < OUTPOST - CAMP {
            self.bursts.push(Burst {
                x: center,
                radius,
                ticks: 22,
                fire: burn > 0,
            });
        }
        for (hp, x) in self.crates.iter_mut().zip(CRATES) {
            if (x - center).abs() <= radius {
                *hp -= damage;
            }
        }
        for u in &mut self.units {
            if !u.ally && (u.x - center).abs() <= radius {
                u.hit_flash = 3;
                u.hp -= damage
                    * if u.crystal.is_some() && u.armor_break == 0 {
                        0.4
                    } else {
                        1.
                    };
                u.burn = u.burn.max(burn);
            }
        }
    }
    fn free_crystal_slot(&self) -> usize {
        // At most two prisms on the table. Additional heavies share a socket.
        (0..2)
            .find(|slot| self.crystal_mask() & (1 << slot) == 0)
            .unwrap_or(self.next_id as usize % 2)
    }
    pub fn crystal_mask(&self) -> u8 {
        self.units
            .iter()
            .filter(|u| u.hp > 0.)
            .filter_map(|u| u.crystal)
            .fold(0, |mask, i| mask | (1 << i))
    }
    pub fn shatter(&mut self, slot: usize) -> Option<f32> {
        let mut impact: Option<f32> = None;
        for u in self
            .units
            .iter_mut()
            .filter(|u| u.crystal == Some(slot) && u.hp > 0.)
        {
            u.crystal = None;
            u.hp -= u.max_hp * 0.35;
            u.stun = 120;
            u.hit_flash = 5;
            impact = Some(impact.map_or(u.x, |x| x.min(u.x)));
        }
        impact
    }
    pub(crate) fn detonate_logic_bomb(&mut self) {
        let front = self
            .units
            .iter()
            .filter(|u| u.ally && u.hp > 0. && u.fall == 0)
            .map(|u| u.x)
            .reduce(f32::max);
        self.zones.retain(|z| z.kind != crate::Ultimate::Dome);
        for u in self.units.iter_mut().filter(|u| u.ally) {
            u.shield = 0;
            if u.fall == 0 && front.is_some_and(|x| x - u.x <= 85.) {
                u.hp *= 0.55;
                u.stun = u.stun.max(90);
                u.hit_flash = 5;
            }
        }
    }
    pub(crate) fn orbital_strike(&mut self, kind: Impact, front: f32, multiplier: f32) {
        let (damage, knockback, radius) = match kind {
            Impact::Mortar => (3., 2., 44.),
            Impact::Pulse => (14., 0., 30.),
            Impact::Heavy => (72., 9., 76.),
            _ => unreachable!("expected an orbital support impact"),
        };
        for u in &mut self.units {
            if u.ally {
                if kind == Impact::Pulse && u.star > 0 {
                    u.energy = (u.energy + 15.).min(100.);
                }
            } else if (u.x - front).abs() < radius {
                // Heavy ordnance chips siege plating even on a shielded troll.
                if kind == Impact::Heavy && u.kind == Troll {
                    u.hp -= u.max_hp * 0.018 * multiplier;
                }
                u.hp -= damage
                    * multiplier
                    * if u.crystal.is_some() && u.armor_break == 0 {
                        0.4
                    } else {
                        1.
                    };
                u.hit_flash = 4;
                u.x = (u.x + knockback).min(OUTPOST);
            }
        }
    }
    pub fn resonate(&mut self) {
        for unit in self.units.iter_mut().filter(|u| u.ally && u.hp > 0.) {
            unit.hp = (unit.hp + 0.2 * unit.max_hp).min(unit.max_hp);
            unit.frenzy = unit.frenzy.max(240);
        }
    }
    pub fn pulse(&mut self) {
        for u in &mut self.units {
            if u.ally {
                u.shield = 240
            }
        }
    }
    pub fn step(&mut self, wave: usize, rng: &mut Rng) {
        for u in &mut self.units {
            u.moving = false;
            u.hit_flash = u.hit_flash.saturating_sub(1);
            u.etched = u.etched.saturating_sub(1);
            u.armor_break = u.armor_break.saturating_sub(1);
            u.slash = u.slash.saturating_sub(1);
            u.cabinet_kill = u.hp <= 0.;
        }
        self.meteor_impact = false;
        let roster = WAVES[wave - 1];
        let old_hp = self.camp_hp;
        self.shock = self.shock.saturating_sub(1);
        self.invulnerable = self.invulnerable.saturating_sub(1);
        if self.elapsed >= self.next_spawn && self.spawned < self.quota {
            let k = if wave == 5 && self.spawned + 1 == self.quota {
                Troll
            } else {
                roster[self.spawned % roster.len()]
            };
            let scale = if k == Troll {
                152.
            } else {
                (1.55 + 0.24 * wave as f32) * 6.0
            };
            self.spawn(k, OUTPOST, scale, &Modules::default());
            // Siege crews engage defenders and expend their ram at the gate.
            let (crew_interval, first_crew) = if wave <= 4 { (8, 5) } else { (10, 7) };
            if self.spawned % crew_interval == first_crew {
                let socket = self.free_crystal_slot();
                let ram = self.units.last_mut().unwrap();
                ram.crystal = Some(ram.crystal.unwrap_or(socket));
                ram.kind = Guard;
                ram.siege = true;
                ram.max_hp = 2250. + 510. * wave as f32;
                ram.hp = ram.max_hp;
                ram.speed = 145. * 0.65;
                ram.atk = 75.;
                ram.period = 54;
            }
            if wave <= 4 {
                let enemy = self.units.last_mut().unwrap();
                enemy.atk *= 2.0;
                enemy.max_hp *= 2.12;
                enemy.hp = enemy.max_hp;
            }
            self.spawned += 1;
            let interval = if self.spawned < self.quota * 3 / 4 {
                2070
            } else {
                690
            };
            let interval = if wave == 5 {
                interval * 3 / 4
            } else {
                interval
            };
            let interval = if wave == 1 {
                interval * 2 / 3
            } else {
                interval
            };
            self.next_spawn += interval / self.quota as u32 + rng.below(6);
        }
        self.elapsed += 1;
        self.bursts.retain_mut(|b| {
            b.ticks -= 1;
            b.ticks > 0
        });
        self.shots.retain_mut(|s| {
            s.ticks = s.ticks.saturating_sub(1);
            s.ticks > 0
        });
        for u in &mut self.units {
            u.shield = u.shield.saturating_sub(1);
            u.cooldown = u.cooldown.saturating_sub(1);
            if u.burn > 0 {
                u.hp -= 0.10;
                u.burn -= 1;
            }
            u.hp -= 0.035 * u.poison.len() as f32;
            u.poison.retain_mut(|n| {
                *n -= 1;
                *n > 0
            });
        }
        for u in &mut self.units {
            u.aura = 0;
        }
        for i in 0..self.units.len() {
            let h = &self.units[i];
            if h.fall == 0 && h.hp > 0. && h.traits & 1024 != 0 && self.elapsed.is_multiple_of(30) {
                let x = h.x;
                self.blast(x, 56., 7., 30);
            }
            let h = &self.units[i];
            if (h.tier >= 3 || h.frenzy > 0) && h.fall == 0 && h.hp > 0. {
                let (x, affix, radius) = (
                    h.x,
                    (if h.tier >= 3 { h.traits } else { 0 })
                        | (if h.frenzy > 0 { 2048 } else { 0 }),
                    if h.tier == 4 { 110. } else { 75. },
                );
                for friend in &mut self.units {
                    if friend.ally && (friend.x - x).abs() < radius {
                        friend.aura |= affix;
                    }
                }
            }
        }
        self.step_zones();
        for i in 0..self.units.len() {
            if self.hero_step(i) {
                continue;
            }
            let u = &mut self.units[i];
            if u.fall > 0 {
                continue;
            }
            if u.stun > 0 {
                u.siege_windup = 0;
                u.stun -= 1;
                continue;
            }
            u.chill = u.chill.saturating_sub(1);
            if u.hp > 0. {
                if u.kind == Troll && wave == 5 {
                    // The siege troll can lob stones over a blocking front. A meteor
                    // interrupts the windup, buying the army time to finish it.
                    u.siege_windup += 1;
                    if u.siege_windup == 150 {
                        u.siege_windup = 0;
                        let Some(target) = self
                            .units
                            .iter()
                            .enumerate()
                            .filter(|(_, t)| t.ally && t.hp > 0. && t.fall == 0)
                            .max_by(|(_, a), (_, b)| a.x.total_cmp(&b.x))
                            .map(|(j, _)| j)
                        else {
                            self.act(i);
                            continue;
                        };
                        let target_x = self.units[target].x;
                        // Stones break up clustered formations at the defender's impact point.
                        for defender in &mut self.units {
                            if defender.ally && (defender.x - target_x).abs() < 72. {
                                defender.hp -= 140.0;
                                defender.hit_flash = 4;
                            }
                        }
                        self.shots.push(Shot {
                            from: self.units[i].x,
                            to: target_x,
                            ally: false,
                            ticks: 12,
                            fan: 1,
                            style: 18,
                        });
                    }
                }
                self.act(i);
            }
        }
        // Resolve simultaneous landings after movement. Enemies receive the same
        // full stun duration regardless of their order in the unit array.
        for i in 0..self.units.len() {
            let u = &mut self.units[i];
            u.frenzy = u.frenzy.saturating_sub(1);
            if u.fall > 0 {
                u.fall -= 1;
                if u.fall == 0 {
                    let (x, drop, tier) = (u.x, u.drop, u.tier);
                    if u.zone_drop {
                        if crate::field_x(x) < 240. {
                            u.shield = 120;
                        }
                        if drop == DropKind::Super {
                            u.frenzy = 300;
                        }
                        let heavy = u.heavy_landing;
                        let critical = u.critical_arrival;
                        u.critical_arrival = false;
                        self.meteor_landing(x, tier, heavy);
                        if critical {
                            self.cast_on_landing(i);
                        }
                    } else {
                        self.bursts.push(Burst {
                            x,
                            radius: 12.,
                            ticks: 12,
                            fire: false,
                        });
                    }
                }
            }
        }
        self.merges.clear();
        self.resolve_arrivals();
        let lethal = self.camp_hp <= 0. && self.fuses == 1;
        if lethal || (self.camp_hp < 50. && self.fuses == 2) {
            if lethal {
                self.camp_hp = 15.;
                self.invulnerable = 90;
                self.fuses = 0;
            } else {
                self.camp_hp = self.camp_hp.max(1.);
                self.fuses = 1;
            }
            self.shock = 36;
            for u in &mut self.units {
                if !u.ally && u.x <= 506. {
                    u.x = 510. + (u.x - CAMP).max(0.) * 0.35;
                    u.hp -= 84.;
                    u.stun = 150;
                }
            }
        }
        self.danger = self.camp_hp <= 35.
            || self.camp_hp < old_hp
            || self.shock > 0
            || self
                .units
                .iter()
                .any(|u| !u.ally && u.hp > 0. && u.x <= 365.);
        self.deaths.clear();
        self.units.retain(|u| {
            if u.hp <= 0. {
                self.deaths
                    .push((u.kind, u.x, !u.cabinet_kill, u.archetype() as u8, u.ally));
            }
            u.hp > 0.
        });
        self.remaining = self.quota - self.spawned + self.units.iter().filter(|u| !u.ally).count();
    }
    fn act(&mut self, i: usize) {
        // Survivors re-form at their role's staging line between flags. A nearby
        // opponent immediately interrupts the rally, including on the first tick.
        let rally = self.units[i].rally && self.elapsed <= 300;
        let u = &self.units[i];
        if u.ally && u.cooldown == 0 {
            for (hp, x) in self.crates.iter_mut().zip(CRATES) {
                if *hp > 0. && (x - u.x).abs() <= u.formation().1 {
                    *hp -= u.atk;
                    self.units[i].cooldown = u.period;
                    return;
                }
            }
        }
        let (stage, reach) = u.formation();
        let separation = self
            .units
            .iter()
            .filter(|t| {
                t.id != u.id
                    && t.ally == u.ally
                    && t.hp > 0.
                    && t.fall == 0
                    && (t.x - u.x).abs() < 17.
                    && t.formation().0 == stage
            })
            .map(|t| {
                let gap = if t.tier > 0 || u.tier > 0 { 17. } else { 12. };
                let sign = if (u.x, u.id) < (t.x, t.id) { -1. } else { 1. };
                sign * (gap - (t.x - u.x).abs()).max(0.) * 0.09
            })
            .sum::<f32>()
            .clamp(-1., 1.);
        let mut target = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.ally != u.ally
                    && t.hp > 0.
                    && t.fall == 0
                    && (u.ally || t.x <= u.x + 22. || t.formation().1 <= 80.)
                    && (!rally || (t.x - u.x).abs() <= reach + 22.)
            })
            .min_by(|(_, a), (_, b)| (a.x - u.x).abs().total_cmp(&(b.x - u.x).abs()))
            .map(|(j, _)| j);
        use Archetype::*;
        let role = u.archetype();
        if role == Mortar && target.is_some() {
            target = self
                .units
                .iter()
                .enumerate()
                .filter(|(_, t)| !t.ally && t.hp > 0. && (t.x - u.x).abs() <= reach)
                .max_by(|(_, a), (_, b)| a.x.total_cmp(&b.x))
                .map(|(j, _)| j)
                .or(target);
        }
        if role == Cleric
            && u.cooldown == 0
            && let Some(j) = self
                .units
                .iter()
                .enumerate()
                .filter(|(_, t)| {
                    t.ally && t.hp > 0. && t.hp < t.max_hp && (t.x - u.x).abs() <= reach
                })
                .max_by(|(_, a), (_, b)| a.x.total_cmp(&b.x))
                .map(|(j, _)| j)
        {
            let power = u.atk * 0.6;
            self.units[i].cooldown = u.period;
            self.units[j].hp = (self.units[j].hp + power).min(self.units[j].max_hp);
            return;
        }
        let x = u.x;
        let k = u.kind;
        let ally = u.ally;
        let dest = target
            .map(|j| self.units[j].x)
            .unwrap_or(if ally { stage } else { CAMP });
        let affix = u.traits | u.aura;
        let strength = if u.tier >= 4 {
            3.
        } else if u.tier >= 3 {
            2.
        } else {
            1.
        };
        let range = if ally {
            reach
        } else {
            k.stats().range.max(22.)
        };
        let banner = if ally {
            1. + self.banner as f32 * 0.03
        } else {
            1.
        };

        let goal = if ally {
            target
                .map_or(stage, |_| {
                    if dest >= x {
                        dest - range + 1.
                    } else {
                        dest + range - 1.
                    }
                })
                .clamp(CAMP, OUTPOST)
        } else if target.is_some() {
            dest + (x - dest).signum() * (range - 1.)
        } else {
            CAMP
        };
        let engaged = target.is_some() && (dest - x).abs() <= range;
        if !engaged && (goal - x).abs() > 0.5 || ally && engaged && dest >= x && x > goal + 1. {
            let speed = u.speed
                * u.quality
                * (if u.frenzy > 0 || affix & 2048 != 0 {
                    1.4
                } else {
                    1.
                })
                * (if affix & 512 != 0 { 1.4 } else { 1. })
                * (if u.etched > 0 {
                    0.45
                } else if u.poison.is_empty() && u.chill == 0 {
                    1.
                } else {
                    0.7
                })
                * (if u.shield > 0 { 1.4 } else { 1. })
                / 60.;
            let movement = if ally && target.is_none() {
                ((goal - x) * 0.018).clamp(-speed, speed)
            } else {
                (goal - x).clamp(-speed, speed)
            };
            self.units[i].moving = movement.abs() > 0.02;
            let proposed = x + movement + separation;
            self.units[i].x = if !ally && target.is_some() && dest <= x {
                proposed.max(dest + range - 1.)
            } else {
                proposed
            }
            .clamp(CAMP, OUTPOST);
            if !engaged {
                return;
            }
        } else if ally && separation != 0. {
            self.units[i].x = (x + separation).clamp(CAMP, OUTPOST);
        }
        self.units[i].rally = rally && target.is_none() && (stage - x).abs() > 2.;
        let u = &self.units[i];
        if ally && !engaged {
            return;
        }
        if u.cooldown > 0 {
            return;
        }
        let (power, volley, venom, period) = (
            u.atk
                * banner
                * (if affix & 257 != 0 {
                    1. + 0.25 * strength
                } else {
                    1.
                }),
            u.volley + u8::from(affix & 128 != 0) * strength as u8,
            u.venom + u8::from(affix & 4 != 0) * strength as u8,
            (u.period as f32
                / banner
                / u.quality
                / if u.frenzy > 0 || affix & 2048 != 0 {
                    1.4
                } else {
                    1.
                })
            .round() as u16,
        );
        if !ally && target.is_none() {
            let damage = if u.siege {
                power * u.hp / u.max_hp
            } else {
                power
            };
            self.units[i].cooldown = period;
            self.apply_base_damage(i, damage);
            return;
        }
        if affix & 64 != 0 {
            self.units[i].hp = (self.units[i].hp + strength).min(self.units[i].max_hp);
        }
        if affix & 8 != 0 && k != Sapper {
            self.blast(dest, 35., power * 0.4, 0);
        }
        self.units[i].energy = (self.units[i].energy + 6.).min(100.);
        self.units[i].cooldown = period;
        self.units[i].slash = 12;
        if range > 80. && target.is_some() {
            self.shots.push(Shot {
                from: x,
                to: dest,
                ally,
                ticks: 12,
                fan: volley,
                style: role as u8,
            });
        }
        if k == Sapper {
            self.blast(dest, 64., power, 0);
            self.units[i].hp = 0.;
        }
        if let Some(j) = target {
            if role == Mortar || role == Alchemist || role == Demolisher {
                let radius = if role == Demolisher { 34. } else { 46. };
                self.blast(dest, radius, power * 0.55, 0);
                for t in self
                    .units
                    .iter_mut()
                    .filter(|t| !t.ally && t.hp > 0. && (t.x - dest).abs() <= radius)
                {
                    match role {
                        Alchemist => t.poison.push(150),
                        Demolisher => t.x = (t.x + 7.).min(OUTPOST),
                        _ => {}
                    }
                }
            }
            if role == TowerKnight {
                self.units[i].shield = 25;
            }

            let mut hit = |t: &mut Unit| {
                let armor = if affix & 16 != 0 || k == Ranger || t.armor_break > 0 {
                    0.
                } else {
                    t.kind.stats().armor * t.quality
                };
                if affix & 32 != 0 || matches!(role, FrostMage | FrostHero) {
                    t.chill = 90;
                }
                t.hit_flash = 3;
                let damage = (if (t.traits | t.aura) & 2 != 0 {
                    0.75
                } else {
                    1.
                }) * power
                    * (1. - armor)
                    * (if t.shield > 0 { 0.45 } else { 1. });
                let mut damage = damage.max(0.);
                if t.ally {
                    for z in &mut self.zones {
                        if z.kind == Ultimate::Dome && (t.x - z.x).abs() <= z.radius {
                            let blocked = damage.min(z.absorb);
                            z.absorb -= blocked;
                            damage -= blocked;
                        }
                    }
                }
                t.hp -= damage
                    * if t.crystal.is_some() && t.armor_break == 0 {
                        0.4
                    } else {
                        1.
                    };
                if damage > 0. {
                    t.energy = (t.energy + 3.).min(100.);
                }
                if range <= 80. {
                    t.x = (t.x + (dest - x).signum() * 1.8).clamp(CAMP, OUTPOST);
                }
                t.poison.extend(std::iter::repeat_n(180, venom as usize));

                if k == Troll {
                    t.x = (t.x - if t.kind == Knight { 5. } else { 28. }).max(CAMP);
                }
            };
            if matches!(role, Lancer | Storm | Sniper) {
                hit(&mut self.units[j]);
                let mut seen = [j; 3];
                let mut last = dest;
                for bounce in 1..if role == Storm { 3 } else { 2 } {
                    let Some((n, next)) = self
                        .units
                        .iter()
                        .enumerate()
                        .filter(|(n, t)| {
                            !seen[..bounce].contains(n)
                                && !t.ally
                                && t.hp > 0.
                                && t.fall == 0
                                && (t.x - last).abs() <= if role == Lancer { 40. } else { 100. }
                        })
                        .min_by(|(_, a), (_, b)| (a.x - last).abs().total_cmp(&(b.x - last).abs()))
                        .map(|(n, t)| (n, t.x))
                    else {
                        break;
                    };
                    seen[bounce] = n;
                    if role != Lancer {
                        self.shots.push(Shot {
                            from: last,
                            to: next,
                            ally: true,
                            ticks: 12,
                            fan: 1,
                            style: role as u8,
                        });
                    }
                    last = next;
                    hit(&mut self.units[n]);
                }
            } else if volley > 1 {
                hit(&mut self.units[j]);
                let mut extra = volley - 1;
                for n in 0..self.units.len() {
                    if extra > 0
                        && self.units[n].hp > 0.
                        && self.units[n].fall == 0
                        && n != j
                        && self.units[n].ally != ally
                        && (self.units[n].x - dest).abs() < 100.
                    {
                        hit(&mut self.units[n]);
                        extra -= 1;
                    }
                }
                for _ in 0..extra {
                    hit(&mut self.units[j]);
                }
            } else if k != Sapper {
                hit(&mut self.units[j]);
                if role == DualBlade {
                    hit(&mut self.units[j]);
                }
            }
        }
    }

    fn apply_base_damage(&mut self, i: usize, amount: f32) {
        let attacker = &self.units[i];
        if attacker.ally
            || attacker.hp <= 0.
            || attacker.frozen > 0
            || attacker.stun > 0
            || attacker.x > BASE_MELEE_CONTACT_X
            || self.invulnerable > 0
            || self
                .units
                .iter()
                .any(|t| t.ally && t.hp > 0. && t.fall == 0 && t.formation().1 <= 80.)
        {
            return;
        }
        self.camp_hp = (self.camp_hp - amount).max(0.);
        if attacker.siege {
            self.units[i].hp = 0.;
            self.units[i].cabinet_kill = true;
        }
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
