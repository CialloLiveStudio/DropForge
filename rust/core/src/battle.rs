use crate::{Rng, Vec2, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EnemyKind {
    Heavy,
    LaserDrone,
    Hound,
    Boss,
    LeftShoulderCannon,
    RightShoulderShieldCore,
}
impl EnemyKind {
    pub fn part(self) -> bool {
        matches!(
            self,
            Self::LeftShoulderCannon | Self::RightShoulderShieldCore
        )
    }
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub p: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub shield_hp: f32,
    pub shield_max_hp: f32,
    pub countdown: f32,
    pub period: f32,
    pub stun: f32,
    pub vulnerable: f32,
    pub attack_damage: f32,
    pub attack: Attack,
}
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Attack {
    Strike,
    Bomb,
    Well,
}
impl Enemy {
    pub fn red(&self) -> bool {
        self.hp > 0. && !self.kind.part() && self.countdown <= 2.5
    }
    pub fn alive(&self) -> bool {
        self.hp > 0.
    }
    pub fn damage(&mut self, amount: f32) {
        self.true_damage(if self.vulnerable > 0. {
            1.35 * amount
        } else {
            amount
        });
    }
    pub fn true_damage(&mut self, amount: f32) {
        self.hp = (self.hp - amount).max(0.);
    }
    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.alive() {
            return false;
        }
        self.p = self.p + self.vel * dt;
        self.p.x = self.p.x.clamp(57. + self.radius, 350. - self.radius);
        self.p.y = self.p.y.clamp(77. + self.radius, 306. - self.radius);
        self.vel = self.vel * (1. - 3. * dt);
        if self.kind == EnemyKind::Hound && self.stun <= 0. {
            self.vel.x += (self.countdown * 1.8).cos() * 80. * dt;
        }
        self.vulnerable = (self.vulnerable - dt).max(0.);
        if self.stun > 0. {
            self.stun = (self.stun - dt).max(0.);
            return false;
        }
        if self.kind.part() {
            return false;
        }
        self.countdown -= dt;
        if self.countdown <= 0. {
            self.countdown = self.period;
            true
        } else {
            false
        }
    }
}
pub fn formation(wave: usize, rng: &mut Rng) -> Vec<Enemy> {
    use EnemyKind::*;
    let kinds: &[_] = match wave {
        1 => &[Heavy, LaserDrone, Hound],
        2 => &[Heavy, Hound, LaserDrone, Hound],
        3 | 4 => &[Heavy, Hound, LaserDrone, Hound, LaserDrone],
        _ => &[Boss, LeftShoulderCannon, RightShoulderShieldCore],
    };
    kinds
        .iter()
        .enumerate()
        .map(|(i, &kind)| {
            let (hp, radius, p, attack) = match kind {
                Boss => (160., 25., vec2(196., 145.), Attack::Strike),
                LeftShoulderCannon => (45., 12., vec2(155., 126.), Attack::Strike),
                RightShoulderShieldCore => (45., 12., vec2(237., 126.), Attack::Strike),
                Heavy => (40., 15., vec2(189., 290.), Attack::Strike),
                LaserDrone => (
                    24.,
                    11.,
                    vec2(if i < 3 { 138. } else { 287. }, 105.),
                    Attack::Bomb,
                ),
                Hound => (
                    28.,
                    12.,
                    vec2(if i == 1 { 85. } else { 287. }, 280.),
                    if i == 1 { Attack::Well } else { Attack::Strike },
                ),
            };
            let shield = if matches!(kind, Boss | Heavy) {
                40.
            } else {
                0.
            };
            let period = 6. + rng.below(241) as f32 / 60.;
            Enemy {
                kind,
                p,
                vel: Vec2::default(),
                radius,
                hp,
                max_hp: hp,
                shield_hp: shield,
                shield_max_hp: shield,
                period,
                countdown: period,
                stun: 0.,
                vulnerable: 0.,
                attack_damage: if kind == Boss { 26. } else { 8. },
                attack,
            }
        })
        .collect()
}
