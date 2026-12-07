use crate::game::{Modules, Rng};
use Kind::*;
use serde::Serialize;

pub const CAMP: f32 = 225.;
pub const OUTPOST: f32 = 735.;
pub const GROUND: f32 = 494.;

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
            Elite => (36., 7., 62., 18., 38, 0.1),
            Golem | Paladin | Warden | Knight => (156., 21., 42., 22., 51, 0.53),
            Mage | Bombardier | Ranger => (42., 19., 51., 135., 44, 0.),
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
        !matches!(self, Goblin | Guard | Archer | Berserker | Troll)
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
    pub tier: u8,
    pub traits: u16,
    pub fall: u8,
    pub origin_y: f32,
    pub meteor: bool,
    pub stun: u16,
    pub chill: u16,
    pub aura: u16,
    pub cabinet_kill: bool,
    pub frenzy: u16,
    pub quality: f32,
    pub speed: f32,
    pub period: u16,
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
    pub deaths: Vec<(Kind, f32, bool)>,
    pub bursts: Vec<Burst>,
    pub units: Vec<Unit>,
    pub shots: Vec<Shot>,
    pub camp_hp: f32,
    pub outpost_hp: f32,
    pub max_hp: f32,
    pub remaining: usize,
    pub elapsed: u32,
    pub intercept: u8,
    next_spawn: u32,
    spawned: usize,
    next_id: u32,
}
impl Battle {
    pub fn new(wave: usize, camp_hp: f32) -> Self {
        let hp = 45. + 10. * wave as f32;
        Self {
            bursts: vec![],
            deaths: vec![],
            units: vec![],
            shots: vec![],
            camp_hp,
            outpost_hp: hp,
            max_hp: hp,
            remaining: WAVES[wave - 1].len(),
            elapsed: 0,
            intercept: 0,
            next_spawn: 0,
            spawned: 0,
            next_id: 0,
        }
    }
    pub fn spawn(&mut self, kind: Kind, x: f32, mult: f32, _mods: &Modules) {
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
            shield: 0,
            burn: 0,
            poison: vec![],
            cooldown: 0,
            tier: 0,
            traits: 0,
            fall: 0,
            origin_y: GROUND,
            meteor: false,
            stun: 0,
            chill: 0,
            aura: 0,
            cabinet_kill: false,
            frenzy: 0,
            quality: 1.,
            speed: s.speed,
            period: s.period,
            volley: 1,
            venom: 0,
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
        for u in &mut self.units {
            u.cabinet_kill = u.hp <= 0.;
        }
        let roster = WAVES[wave - 1];
        if self.elapsed >= self.next_spawn && self.spawned < roster.len() {
            let k = roster[self.spawned];
            self.spawn(k, OUTPOST - 12., 1.55, &Modules::default());
            self.spawned += 1;
            self.next_spawn += 68 + rng.below(24);
        }
        self.elapsed += 1;
        // A defended outpost fires a siege shell every eight seconds.
        if self.elapsed.is_multiple_of(480) && self.outpost_hp > 0. {
            self.camp_hp = (self.camp_hp - (23. - 5.5 * self.intercept as f32)).max(0.);
            self.intercept = 0;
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
        for i in 0..self.units.len() {
            let u = &mut self.units[i];
            if u.fall > 0 {
                u.fall -= 1;
                if u.fall == 0 {
                    let (x, meteor, tier) = (u.x, u.meteor, u.tier);
                    if meteor {
                        u.frenzy = 300;
                        self.blast(x, 82., 38. * tier as f32, 0);
                        for enemy in &mut self.units {
                            if !enemy.ally && (enemy.x - x).abs() <= 82. {
                                enemy.stun = 90;
                            }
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
                continue;
            }
            if u.stun > 0 {
                u.stun -= 1;
                continue;
            }
            u.chill = u.chill.saturating_sub(1);
            if u.hp > 0. {
                self.act(i);
                self.units[i].frenzy = self.units[i].frenzy.saturating_sub(1);
            }
        }
        self.deaths.clear();
        self.units.retain(|u| {
            if !u.ally && u.hp <= 0. {
                self.deaths.push((u.kind, u.x, !u.cabinet_kill));
            }
            u.hp > 0.
        });
        self.remaining =
            roster.len() - self.spawned + self.units.iter().filter(|u| !u.ally).count();
    }
    fn act(&mut self, i: usize) {
        let u = &self.units[i];
        let target = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, t)| t.ally != u.ally && t.hp > 0. && t.fall == 0)
            .min_by(|(_, a), (_, b)| (a.x - u.x).abs().total_cmp(&(b.x - u.x).abs()))
            .map(|(j, _)| j);
        let x = u.x;
        let k = u.kind;
        let ally = u.ally;
        let dest = target
            .map(|j| self.units[j].x)
            .unwrap_or(if ally { OUTPOST } else { CAMP });
        let affix = u.traits | u.aura;
        let strength = if u.tier >= 4 {
            3.
        } else if u.tier >= 3 {
            2.
        } else {
            1.
        };
        let range = if affix & 16 != 0 {
            135.
        } else {
            k.stats().range
        } * u.quality;
        if (dest - x).abs() > range {
            // Archers hold the far ridge and lob arrows at camp from their backline.
            if !(k == Archer && x < OUTPOST - 115. && target.is_none()) {
                let speed = u.speed
                    * u.quality
                    * (if u.frenzy > 0 || affix & 2048 != 0 {
                        1.4
                    } else {
                        1.
                    })
                    * (if affix & 512 != 0 { 1.4 } else { 1. })
                    * (if u.poison.is_empty() && u.chill == 0 {
                        1.
                    } else {
                        0.7
                    })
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
        let (power, volley, venom, period) = (
            u.atk
                * (if affix & 257 != 0 {
                    1. + 0.25 * strength
                } else {
                    1.
                }),
            u.volley + u8::from(affix & 128 != 0) * strength as u8,
            u.venom + u8::from(affix & 4 != 0) * strength as u8,
            (u.period as f32
                / u.quality
                / if u.frenzy > 0 || affix & 2048 != 0 {
                    1.4
                } else {
                    1.
                })
            .round() as u16,
        );
        if affix & 64 != 0 {
            self.units[i].hp = (self.units[i].hp + strength).min(self.units[i].max_hp);
        }
        if affix & 8 != 0 && k != Sapper {
            self.blast(dest, 35., power * 0.4, 0);
        }
        self.units[i].cooldown = period;
        if range > 80. {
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
                let armor = if affix & 16 != 0 || k == Ranger {
                    0.
                } else {
                    t.kind.stats().armor * t.quality
                };
                if affix & 32 != 0 {
                    t.chill = 90;
                }
                t.hp -= (if (t.traits | t.aura) & 2 != 0 {
                    0.75
                } else {
                    1.
                }) * power
                    * (1. - armor)
                    * (if t.shield > 0 { 0.45 } else { 1. });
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
