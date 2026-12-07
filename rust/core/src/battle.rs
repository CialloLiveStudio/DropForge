use serde::{Deserialize, Serialize};

use crate::{
    forge::{DT, Marble, TICKS_PER_SECOND, Traits},
    game::{Event, Rng},
};

pub const CAMP_X: f32 = 36.0;
pub const OUTPOST_X: f32 = 604.0;
const ARCHER_BACKLINE_X: f32 = 462.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Player,
    Enemy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnemyKind {
    Goblin,
    ShieldGuard,
    Archer,
    Rusher,
    SiegeTroll,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wave {
    pub enemies: &'static [EnemyKind],
    pub outpost_hp: f32,
    pub bonus_gold: u32,
    pub drop_interval_ticks: u32,
    pub enemy_interval_ticks: u32,
}

use EnemyKind::*;

pub const WAVES: [Wave; 5] = [
    Wave {
        enemies: &[Goblin, Goblin, Goblin, Goblin, Goblin, Goblin],
        outpost_hp: 80.0,
        bonus_gold: 24,
        drop_interval_ticks: 81,
        enemy_interval_ticks: 114,
    },
    Wave {
        enemies: &[
            Goblin,
            ShieldGuard,
            Goblin,
            ShieldGuard,
            Goblin,
            ShieldGuard,
            Goblin,
        ],
        outpost_hp: 110.0,
        bonus_gold: 36,
        drop_interval_ticks: 78,
        enemy_interval_ticks: 105,
    },
    Wave {
        enemies: &[
            Goblin,
            Archer,
            ShieldGuard,
            Archer,
            Goblin,
            Archer,
            ShieldGuard,
            Archer,
        ],
        outpost_hp: 135.0,
        bonus_gold: 48,
        drop_interval_ticks: 75,
        enemy_interval_ticks: 96,
    },
    Wave {
        enemies: &[
            ShieldGuard,
            Archer,
            Rusher,
            ShieldGuard,
            Archer,
            Rusher,
            Rusher,
            ShieldGuard,
            Archer,
            Rusher,
            ShieldGuard,
            Archer,
        ],
        outpost_hp: 160.0,
        bonus_gold: 60,
        drop_interval_ticks: 72,
        enemy_interval_ticks: 88,
    },
    Wave {
        enemies: &[
            SiegeTroll,
            Rusher,
            Archer,
            ShieldGuard,
            Archer,
            Rusher,
            ShieldGuard,
            Archer,
            Rusher,
            ShieldGuard,
            Archer,
            Rusher,
            ShieldGuard,
            Archer,
        ],
        outpost_hp: 200.0,
        bonus_gold: 84,
        drop_interval_ticks: 69,
        enemy_interval_ticks: 81,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitStats {
    pub max_hp: f32,
    pub attack: f32,
    pub attacks_per_second: f32,
    pub speed: f32,
    pub range: f32,
    pub reduction: f32,
    pub knockback_resist: f32,
    pub arrows: u16,
    pub knockback: f32,
}

impl UnitStats {
    pub fn forged(traits: Traits, multiplier: f32) -> Self {
        let anvil = f32::from(traits.anvil);
        let blade = f32::from(traits.blade);
        let bow = f32::from(traits.bow);
        Self {
            max_hp: (21.0 + 19.0 * anvil) * multiplier,
            attack: (5.0 + 4.5 * blade) * multiplier,
            attacks_per_second: (1.25 + 0.28 * blade) * multiplier,
            speed: 48.0 * multiplier,
            range: (if traits.bow == 0 {
                15.0
            } else {
                119.0 + 26.0 * (bow - 1.0)
            }) * multiplier,
            reduction: (0.14 * anvil * multiplier).min(0.72),
            knockback_resist: (0.20 * anvil * multiplier).min(0.85),
            arrows: traits.bow,
            knockback: 2.0 * multiplier,
        }
    }
}

impl EnemyKind {
    fn stats(self) -> UnitStats {
        let (
            max_hp,
            attack,
            attacks_per_second,
            speed,
            range,
            reduction,
            resist,
            arrows,
            knockback,
        ) = match self {
            Goblin => (25.0, 6.0, 1.05, 44.0, 15.0, 0.0, 0.0, 0, 3.0),
            ShieldGuard => (92.0, 11.0, 0.82, 35.0, 18.0, 0.42, 0.52, 0, 6.0),
            Archer => (30.0, 8.0, 1.05, 22.0, 146.0, 0.0, 0.0, 1, 0.0),
            Rusher => (39.0, 12.0, 1.15, 116.0, 15.0, 0.08, 0.0, 0, 4.0),
            SiegeTroll => (355.0, 27.0, 0.64, 32.0, 22.0, 0.27, 0.65, 0, 36.0),
        };
        UnitStats {
            max_hp,
            attack,
            attacks_per_second,
            speed,
            range,
            reduction,
            knockback_resist: resist,
            arrows,
            knockback,
        }
    }

    fn bounty(self) -> u32 {
        match self {
            Goblin => 5,
            ShieldGuard => 9,
            Archer => 8,
            Rusher => 7,
            SiegeTroll => 25,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Poison {
    ticks: u32,
    damage_per_second: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fighter {
    pub id: u64,
    pub x: f32,
    pub hp: f32,
    pub side: Side,
    pub enemy: Option<EnemyKind>,
    pub traits: Traits,
    pub stats: UnitStats,
    pub scale: f32,
    pub multiplier: f32,
    cooldown: u32,
    poison: Vec<Poison>,
}

impl Fighter {
    pub fn poison_stacks(&self) -> usize {
        self.poison.len()
    }

    fn tick_status(&mut self) {
        self.cooldown = self.cooldown.saturating_sub(1);
        for dose in &mut self.poison {
            self.hp -= dose.damage_per_second * DT;
            dose.ticks -= 1;
        }
        self.poison.retain(|dose| dose.ticks > 0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Target {
    Fighter(u64),
    Camp,
    Outpost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectileKind {
    Arrow,
    Boulder,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Projectile {
    pub kind: ProjectileKind,
    pub shooter: u64,
    pub x: f32,
    pub side: Side,
    pub target_id: Option<u64>,
    target: Target,
    damage: Damage,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Damage {
    amount: f32,
    knockback: f32,
    poison: u16,
    multiplier: f32,
    origin: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Battle {
    pub camp_hp: f32,
    pub outpost_hp: f32,
    pub fighters: Vec<Fighter>,
    pub projectiles: Vec<Projectile>,
    wave_ticks: u32,
    next_enemy: u32,
    spawned: usize,
}

impl Default for Battle {
    fn default() -> Self {
        Self {
            camp_hp: 100.0,
            outpost_hp: WAVES[0].outpost_hp,
            fighters: Vec::new(),
            projectiles: Vec::new(),
            wave_ticks: 0,
            next_enemy: 0,
            spawned: 0,
        }
    }
}

impl Battle {
    pub fn reset(&mut self, wave: Wave) {
        *self = Self {
            camp_hp: self.camp_hp,
            outpost_hp: wave.outpost_hp,
            ..Self::default()
        };
    }

    pub fn remaining(&self, wave: Wave) -> usize {
        wave.enemies.len() - self.spawned
            + self
                .fighters
                .iter()
                .filter(|f| f.side == Side::Enemy && f.hp > 0.0)
                .count()
    }

    pub fn spawn(&mut self, wave: Wave, rng: &mut Rng, next_id: &mut u64, events: &mut Vec<Event>) {
        if self.wave_ticks >= self.next_enemy && self.spawned < wave.enemies.len() {
            let kind = wave.enemies[self.spawned];
            let x = if kind == Archer {
                OUTPOST_X - 12.0
            } else {
                OUTPOST_X - 28.0
            };
            let stats = kind.stats();
            let id = *next_id;
            *next_id += 1;
            self.fighters.push(Fighter {
                id,
                x,
                hp: stats.max_hp,
                side: Side::Enemy,
                enemy: Some(kind),
                traits: Traits::default(),
                stats,
                scale: 1.0,
                multiplier: 1.0,
                cooldown: 0,
                poison: Vec::new(),
            });
            events.push(Event::EnemySpawned { id, kind, x });
            self.spawned += 1;
            self.next_enemy += wave.enemy_interval_ticks - 8 + rng.below(17);
        }
        self.wave_ticks += 1;
    }

    pub fn hatch(&mut self, marble: &Marble, events: &mut Vec<Event>) {
        let x = marble.at.x;
        let multiplier = marble.stat_multiplier();
        let anvil = marble.traits.anvil;
        let bomb = marble.traits.bomb;
        if anvil >= 2 {
            self.blast(
                Side::Player,
                36.0 + 9.0 * f32::from(anvil),
                Damage {
                    amount: 5.0 * f32::from(anvil) * multiplier,
                    knockback: 23.0 * f32::from(anvil) * multiplier,
                    poison: marble.traits.venom,
                    multiplier,
                    origin: x,
                },
            );
        }
        if bomb > 0 {
            self.bomb(Side::Player, x, marble.traits, multiplier, false, events);
        }
        let stats = marble.stats();
        self.fighters.push(Fighter {
            id: marble.id,
            x,
            hp: stats.max_hp,
            side: Side::Player,
            enemy: None,
            traits: marble.traits,
            stats,
            scale: marble.scale(),
            multiplier,
            cooldown: 0,
            poison: Vec::new(),
        });
        events.push(Event::Hatched {
            id: marble.id,
            x,
            traits: marble.traits,
        });
    }

    pub fn step(&mut self, wave: Wave, events: &mut Vec<Event>) -> u32 {
        for fighter in &mut self.fighters {
            fighter.tick_status();
        }
        let mut bounty = self.collect_dead(events);
        for index in 0..self.fighters.len() {
            if self.fighters[index].hp > 0.0 {
                self.act(index, wave, events);
            }
        }
        self.troll_bombardment(events);
        self.advance_projectiles();
        bounty += self.collect_dead(events);
        bounty
    }

    fn act(&mut self, index: usize, wave: Wave, events: &mut Vec<Event>) {
        let fighter = &self.fighters[index];
        let target = self
            .fighters
            .iter()
            .filter(|other| other.side != fighter.side && other.hp > 0.0)
            // Rushers charge the camp. Other enemies turn only for raids within attack range.
            .filter(|other| match fighter.enemy {
                Some(Rusher) => false,
                Some(_) => other.x <= fighter.x + fighter.stats.range,
                None => true,
            })
            .min_by(|a, b| (a.x - fighter.x).abs().total_cmp(&(b.x - fighter.x).abs()));
        // In a prolonged standoff, backline archers start lobbing shots at the camp.
        let archer_bombardment = fighter.enemy == Some(Archer)
            && self.wave_ticks >= 35 * TICKS_PER_SECOND
            && target.is_none_or(|other| (other.x - fighter.x).abs() > 70.0);
        let (target, target_x, hittable) = match target {
            _ if archer_bombardment => (Target::Camp, CAMP_X, true),
            Some(other) => (Target::Fighter(other.id), other.x, true),
            None if fighter.side == Side::Enemy => (Target::Camp, CAMP_X, true),
            None => (Target::Outpost, OUTPOST_X, self.remaining(wave) == 0),
        };
        let distance = target_x - fighter.x;
        if !archer_bombardment && distance.abs() > fighter.stats.range {
            let slow = if fighter.poison.is_empty() { 1.0 } else { 0.7 };
            let speed = fighter.stats.speed * slow * DT;
            let movement = distance.clamp(-speed, speed);
            if fighter.enemy == Some(Archer) && movement < 0.0 {
                self.fighters[index].x += movement.max((ARCHER_BACKLINE_X - fighter.x).min(0.0));
            } else {
                self.fighters[index].x += movement;
            }
            return;
        }
        if fighter.cooldown > 0 || !hittable {
            return;
        }
        let damage = Damage {
            amount: fighter.stats.attack,
            knockback: fighter.stats.knockback,
            poison: fighter.traits.venom,
            multiplier: fighter.multiplier,
            origin: fighter.x,
        };
        let id = fighter.id;
        let arrows = fighter.stats.arrows;
        let side = fighter.side;
        let cleave = match fighter.enemy {
            Some(ShieldGuard) => 17.0,
            Some(SiegeTroll) => 29.0,
            _ => 0.0,
        };
        if arrows > 0 {
            let target_id = match target {
                Target::Fighter(id) => Some(id),
                _ => None,
            };
            for _ in 0..arrows {
                self.projectiles.push(Projectile {
                    kind: ProjectileKind::Arrow,
                    shooter: id,
                    x: fighter.x,
                    side: fighter.side,
                    target_id,
                    target,
                    damage,
                });
            }
        } else if cleave > 0.0 && matches!(target, Target::Fighter(_)) {
            for enemy in &mut self.fighters {
                if enemy.side != side && enemy.hp > 0.0 && (enemy.x - target_x).abs() <= cleave {
                    Self::hurt(enemy, damage);
                }
            }
        } else {
            self.hit(target, damage);
        }
        self.fighters[index].cooldown =
            (TICKS_PER_SECOND as f32 / self.fighters[index].stats.attacks_per_second).ceil() as u32;
        events.push(Event::Attack {
            id,
            target: match target {
                Target::Fighter(id) => Some(id),
                _ => None,
            },
            x: target_x,
            arrows,
        });
    }

    fn troll_bombardment(&mut self, events: &mut Vec<Event>) {
        let first_throw = 4 * TICKS_PER_SECOND;
        let interval = 7 * TICKS_PER_SECOND;
        if self.wave_ticks < first_throw
            || !(self.wave_ticks - first_throw).is_multiple_of(interval)
        {
            return;
        }
        for troll in self
            .fighters
            .iter()
            .filter(|f| f.enemy == Some(SiegeTroll) && f.hp > 0.0)
        {
            self.projectiles.push(Projectile {
                kind: ProjectileKind::Boulder,
                shooter: troll.id,
                x: troll.x,
                side: Side::Enemy,
                target_id: None,
                target: Target::Camp,
                damage: Damage {
                    amount: 24.0,
                    knockback: 0.0,
                    poison: 0,
                    multiplier: 1.0,
                    origin: troll.x,
                },
            });
            events.push(Event::SiegeThrow {
                id: troll.id,
                x: CAMP_X,
            });
        }
    }

    fn advance_projectiles(&mut self) {
        for mut shot in std::mem::take(&mut self.projectiles) {
            let x = match shot.target {
                Target::Camp => CAMP_X,
                Target::Outpost => OUTPOST_X,
                Target::Fighter(id) => {
                    let Some(fighter) = self.fighters.iter().find(|f| f.id == id && f.hp > 0.0)
                    else {
                        continue;
                    };
                    fighter.x
                }
            };
            let travel = 330.0 * DT;
            if (x - shot.x).abs() <= travel {
                self.hit(shot.target, shot.damage);
            } else {
                shot.x += (x - shot.x).signum() * travel;
                self.projectiles.push(shot);
            }
        }
    }

    fn hit(&mut self, target: Target, damage: Damage) {
        match target {
            Target::Camp => self.camp_hp = (self.camp_hp - damage.amount).max(0.0),
            Target::Outpost => self.outpost_hp = (self.outpost_hp - damage.amount).max(0.0),
            Target::Fighter(id) => {
                if let Some(fighter) = self.fighters.iter_mut().find(|f| f.id == id) {
                    Self::hurt(fighter, damage);
                }
            }
        }
    }

    fn hurt(fighter: &mut Fighter, damage: Damage) {
        fighter.hp -= damage.amount * (1.0 - fighter.stats.reduction);
        let direction = if fighter.x >= damage.origin {
            1.0
        } else {
            -1.0
        };
        fighter.x = (fighter.x
            + direction * damage.knockback * (1.0 - fighter.stats.knockback_resist))
            .clamp(CAMP_X, OUTPOST_X);
        if damage.poison > 0 && fighter.hp > 0.0 {
            fighter.poison.push(Poison {
                ticks: 3 * TICKS_PER_SECOND,
                damage_per_second: 3.2 * f32::from(damage.poison) * damage.multiplier,
            });
        }
    }

    fn blast(&mut self, side: Side, radius: f32, damage: Damage) {
        for fighter in &mut self.fighters {
            if fighter.side != side
                && fighter.hp > 0.0
                && (fighter.x - damage.origin).abs() <= radius
            {
                Self::hurt(fighter, damage);
            }
        }
    }

    fn bomb(
        &mut self,
        side: Side,
        x: f32,
        traits: Traits,
        multiplier: f32,
        death: bool,
        events: &mut Vec<Event>,
    ) {
        let stacks = f32::from(traits.bomb);
        let radius = (55.0 + 16.0 * stacks) * multiplier;
        let damage = if death { 14.0 } else { 22.0 } * stacks * multiplier;
        self.blast(
            side,
            radius,
            Damage {
                amount: damage,
                knockback: 7.0,
                poison: traits.venom,
                multiplier,
                origin: x,
            },
        );
        events.push(Event::Explosion { x, radius, death });
    }

    pub fn collect_dead(&mut self, events: &mut Vec<Event>) -> u32 {
        let mut gold = 0;
        while let Some(index) = self.fighters.iter().position(|f| f.hp <= 0.0) {
            let fallen = self.fighters.remove(index);
            let bounty = fallen.enemy.map_or(0, EnemyKind::bounty);
            gold += bounty;
            events.push(Event::Fallen {
                id: fallen.id,
                bounty,
            });
            if fallen.traits.bomb > 0 {
                self.bomb(
                    fallen.side,
                    fallen.x,
                    fallen.traits,
                    fallen.multiplier,
                    true,
                    events,
                );
            }
        }
        gold
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DropPort, Point};

    fn encounter(enemies: &'static [EnemyKind]) -> (Battle, Wave, Vec<Event>) {
        let mut battle = Battle::default();
        let wave = Wave {
            enemies,
            ..WAVES[0]
        };
        let mut rng = Rng::new(9);
        let mut next_id = 100;
        let mut events = Vec::new();
        while battle.spawned < enemies.len() {
            battle.spawn(wave, &mut rng, &mut next_id, &mut events);
        }
        (battle, wave, events)
    }

    fn forged(id: u64, x: f32, traits: Traits) -> Marble {
        let mut marble = Marble::new(id, DropPort::Center);
        marble.at = Point::new(x, crate::GROUND_Y);
        marble.traits = traits;
        marble
    }

    #[test]
    fn bow_stands_at_range_and_fires_a_volley_at_the_nearest_enemy() {
        let (mut battle, wave, mut events) = encounter(&[Goblin, Goblin]);
        battle.fighters[0].x = 330.0;
        battle.fighters[1].x = 300.0;
        let bow = forged(
            1,
            200.0,
            Traits {
                bow: 2,
                venom: 1,
                ..Traits::default()
            },
        );
        battle.hatch(&bow, &mut events);
        battle.step(wave, &mut events);
        let archer = battle.fighters.iter().find(|f| f.id == 1).unwrap();
        assert_eq!(archer.x, 200.0);
        assert_eq!(battle.projectiles.len(), 2);
        assert!(
            battle
                .projectiles
                .iter()
                .all(|shot| shot.target_id == Some(101))
        );
        for _ in 0..30 {
            battle.step(wave, &mut events);
        }
        let nearest = battle.fighters.iter().find(|f| f.id == 101).unwrap();
        assert_eq!(nearest.poison_stacks(), 2);
        assert!(nearest.hp < Goblin.stats().max_hp - 2.0 * bow.stats().attack);
    }

    #[test]
    fn bomb_hits_backline_from_right_but_not_from_middle_and_explodes_on_death() {
        let (mut battle, _, mut events) = encounter(&[Archer]);
        let bomb = Traits {
            bomb: 2,
            venom: 2,
            ..Traits::default()
        };
        battle.hatch(&forged(1, 320.0, bomb), &mut events);
        assert_eq!(battle.fighters[0].hp, Archer.stats().max_hp);
        battle.hatch(&forged(2, 520.0, bomb), &mut events);
        assert_eq!(battle.collect_dead(&mut events), Archer.bounty());
        let (mut battle, _, mut events) = encounter(&[ShieldGuard]);
        battle.hatch(&forged(1, 520.0, bomb), &mut events);
        let hp_after_landing = battle.fighters[0].hp;
        assert_eq!(battle.fighters[0].poison_stacks(), 1);
        battle.fighters[1].hp = 0.0;
        battle.collect_dead(&mut events);
        assert!(battle.fighters[0].hp < hp_after_landing);
        assert_eq!(battle.fighters[0].poison_stacks(), 2);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::Explosion { death: true, .. }))
        );
    }

    #[test]
    fn two_anvils_slam_nearby_enemies_and_resist_incoming_knockback() {
        let (mut battle, _, mut events) = encounter(&[Goblin]);
        battle.fighters[0].x = 320.0;
        battle.hatch(
            &forged(
                1,
                310.0,
                Traits {
                    anvil: 1,
                    ..Traits::default()
                },
            ),
            &mut events,
        );
        assert_eq!(battle.fighters[0].x, 320.0);
        battle.hatch(
            &forged(
                2,
                310.0,
                Traits {
                    anvil: 2,
                    ..Traits::default()
                },
            ),
            &mut events,
        );
        assert!(battle.fighters[0].x > 320.0);
        let hit = Damage {
            amount: 10.0,
            knockback: 10.0,
            poison: 0,
            multiplier: 1.0,
            origin: 300.0,
        };
        battle.hit(Target::Fighter(2), hit);
        let plated = &battle.fighters[2];
        assert!(plated.x < 320.0);
        assert!(plated.hp > plated.stats.max_hp - 10.0);
    }
}
