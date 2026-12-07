use crate::game::{Module, Modules, Rng};
use Kind::*;
use serde::Serialize;

pub const CAMP: f32 = 464.;
pub const OUTPOST: f32 = 916.;
pub const GROUND: f32 = 344.;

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
            Vanguard => (16., 3.2, 52., 16., 43, 0.),
            Elite => (36., 7., 62., 18., 38, 0.1),
            Knight => (156., 21., 42., 22., 51, 0.53),
            Ranger => (42., 19., 51., 135., 44, 0.),
            Sapper => (20., 38., 108., 18., 1, 0.),
            Goblin => (32., 6., 49., 15., 49, 0.),
            Guard => (88., 12., 32., 21., 54, 0.70),
            Archer => (32., 7., 29., 170., 72, 0.),
            Berserker => (47., 11., 83., 18., 33, 0.08),
            Troll => (320., 28., 31., 29., 74, 0.35),
        };
        Stats {
            hp,
            atk,
            speed,
            range,
            period,
            armor,
        }
    }
    fn allied(self) -> bool {
        matches!(self, Vanguard | Elite | Knight | Ranger | Sapper)
    }
}
pub const WAVES: [&[Kind]; 5] = [
    &[
        Goblin, Goblin, Goblin, Goblin, Goblin, Goblin, Goblin, Goblin,
    ],
    &[Guard, Goblin, Goblin, Guard, Goblin, Guard, Goblin, Goblin],
    &[
        Guard, Archer, Goblin, Archer, Guard, Goblin, Archer, Guard, Archer,
    ],
    &[
        Guard, Berserker, Archer, Guard, Archer, Berserker, Berserker, Guard, Archer, Berserker,
    ],
    &[
        Troll, Archer, Berserker, Guard, Archer, Guard, Berserker, Archer, Guard, Berserker, Archer,
    ],
];
#[derive(Clone, Debug, Serialize)]
pub struct Unit {
    pub id: u32,
    pub kind: Kind,
    pub ally: bool,
    pub x: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub atk: f32,
    pub shield: u16,
    pub burn: u16,
    pub poison: Vec<u16>,
    pub cooldown: u16,
    speed: f32,
    period: u16,
    volley: u8,
    venom: u8,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Shot {
    pub from: f32,
    pub to: f32,
    pub ally: bool,
    pub ticks: u8,
    pub fan: u8,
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
    pub bursts: Vec<Burst>,
    pub units: Vec<Unit>,
    pub shots: Vec<Shot>,
    pub camp_hp: f32,
    pub outpost_hp: f32,
    pub max_hp: f32,
    pub remaining: usize,
    pub elapsed: u32,
    next_spawn: u32,
    spawned: usize,
    next_id: u32,
}
impl Battle {
    pub fn new(wave: usize, camp_hp: f32) -> Self {
        let hp = 45. + 10. * wave as f32;
        Self {
            bursts: vec![],
            units: vec![],
            shots: vec![],
            camp_hp,
            outpost_hp: hp,
            max_hp: hp,
            remaining: WAVES[wave - 1].len(),
            elapsed: 0,
            next_spawn: 0,
            spawned: 0,
            next_id: 0,
        }
    }
    pub fn spawn(&mut self, kind: Kind, x: f32, mult: f32, mods: &Modules) {
        let s = kind.stats();
        let rage = if matches!(kind, Vanguard | Elite) {
            1. + 0.35 * mods[Module::Rage] as f32
        } else {
            1.
        };
        let hp = s.hp * mult;
        self.units.push(Unit {
            id: self.next_id,
            kind,
            ally: kind.allied(),
            x,
            hp,
            max_hp: hp,
            atk: s.atk * mult,
            shield: 0,
            burn: 0,
            poison: vec![],
            cooldown: 0,
            speed: s.speed * rage,
            period: (s.period as f32 / rage) as u16,
            volley: if kind == Ranger {
                1 + 2 * mods[Module::Volley]
            } else {
                1
            },
            venom: if kind == Vanguard {
                mods[Module::Venom]
            } else {
                0
            },
        });
        self.next_id += 1;
    }
    pub fn frontline(&self) -> f32 {
        self.units
            .iter()
            .filter(|u| !u.ally && u.hp > 0.)
            .map(|u| u.x)
            .fold(OUTPOST - 25., f32::min)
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
        for u in &mut self.units {
            if !u.ally && (u.x - center).abs() <= radius {
                u.hp -= damage;
                u.burn = u.burn.max(burn);
            }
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
        let roster = WAVES[wave - 1];
        if self.elapsed >= self.next_spawn && self.spawned < roster.len() {
            let k = roster[self.spawned];
            self.spawn(k, OUTPOST - 12., 1., &Modules::default());
            self.spawned += 1;
            self.next_spawn += 68 + rng.below(24);
        }
        self.elapsed += 1;
        // A defended outpost fires a siege shell every eight seconds.
        if self.elapsed.is_multiple_of(480) && self.outpost_hp > 0. {
            self.camp_hp = (self.camp_hp - 3.).max(0.);
            self.shots.push(Shot {
                from: OUTPOST,
                to: CAMP,
                ally: false,
                ticks: 18,
                fan: 0,
            });
        }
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
        for i in 0..self.units.len() {
            if self.units[i].hp > 0. {
                self.act(i);
            }
        }
        self.units.retain(|u| u.hp > 0.);
        self.remaining =
            roster.len() - self.spawned + self.units.iter().filter(|u| !u.ally).count();
    }
    fn act(&mut self, i: usize) {
        let u = &self.units[i];
        let target = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, t)| t.ally != u.ally && t.hp > 0.)
            .min_by(|(_, a), (_, b)| (a.x - u.x).abs().total_cmp(&(b.x - u.x).abs()))
            .map(|(j, _)| j);
        let x = u.x;
        let k = u.kind;
        let ally = u.ally;
        let dest = target
            .map(|j| self.units[j].x)
            .unwrap_or(if ally { OUTPOST } else { CAMP });
        let range = k.stats().range;
        if (dest - x).abs() > range {
            // Archers hold the far ridge and lob arrows at camp from their backline.
            if !(k == Archer && x < OUTPOST - 115. && target.is_none()) {
                let speed = u.speed
                    * (if u.poison.is_empty() { 1. } else { 0.7 })
                    * (if u.shield > 0 { 1.4 } else { 1. })
                    / 60.;
                self.units[i].x += (dest - x).clamp(-speed, speed);
                if k == Archer {
                    self.units[i].x = self.units[i].x.max(OUTPOST - 116.);
                }
                return;
            }
        }
        if u.cooldown > 0 {
            return;
        }
        let (power, volley, venom, period) = (u.atk, u.volley, u.venom, u.period);
        self.units[i].cooldown = period;
        if matches!(k, Archer | Ranger) {
            self.shots.push(Shot {
                from: x,
                to: dest,
                ally,
                ticks: 12,
                fan: volley,
            });
        }
        if k == Sapper {
            self.blast(dest, 64., power, 0);
            self.units[i].hp = 0.;
        }
        if let Some(j) = target {
            let hit = |t: &mut Unit| {
                let armor = if k == Ranger {
                    0.
                } else {
                    t.kind.stats().armor
                };
                t.hp -= power * (1. - armor) * (if t.shield > 0 { 0.45 } else { 1. });
                t.poison.extend(std::iter::repeat_n(180, venom as usize));
                if k == Troll {
                    t.x = (t.x - if t.kind == Knight { 5. } else { 28. }).max(CAMP);
                }
            };
            if volley > 1 {
                hit(&mut self.units[j]);
                let mut extra = volley - 1;
                for n in 0..self.units.len() {
                    if extra > 0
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
            }
        } else if ally {
            self.outpost_hp = (self.outpost_hp - power).max(0.);
        } else {
            self.camp_hp = (self.camp_hp - power).max(0.);
        }
    }
}
