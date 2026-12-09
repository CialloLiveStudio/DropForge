use super::*;

/// Cabinet-space X uses the same pixels as the rendered pinball table.
pub fn column(x: f32) -> usize {
    if x < 240. {
        0
    } else if x > 480. {
        2
    } else {
        1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize)]
pub enum BattlePhase {
    #[default]
    BulletTime,
    Resolution,
}

#[derive(Clone, Debug, Serialize)]
pub struct Round {
    pub phase: BattlePhase,
    pub active_frames: u32,
    pub resolution_frame: u16,
    pub target_col: usize,
    pub target_x: f32,
    pub charges: [u16; 4],
    pub team_shield: f32,
    pub trauma_hits: u8,
    pub bombs: u16,
    pub(super) bumpers: u32,
    pub(super) skill_shot: bool,
    pub(super) heavy: bool,
    pub(super) multiplier: f32,
    slash_power: f32,
    pub afterimages: [Vec2; 3],
    pub afterimage_count: usize,
    resonance: bool,
    impacts: [u32; 3],
    bridge_clock: f32,
    locked: Option<usize>,
}
impl Default for Round {
    fn default() -> Self {
        Self {
            phase: BattlePhase::BulletTime,
            active_frames: 0,
            resolution_frame: 0,
            target_col: 1,
            target_x: 360.,
            charges: [0; 4],
            team_shield: 0.,
            trauma_hits: 0,
            bombs: 0,
            bumpers: 0,
            skill_shot: false,
            heavy: false,
            multiplier: 1.,
            slash_power: 0.,
            afterimages: [Vec2::default(); 3],
            afterimage_count: 0,
            resonance: false,
            impacts: [0; 3],
            bridge_clock: 0.,
            locked: None,
        }
    }
}
impl Round {
    pub fn spine_load(&self) -> f32 {
        (self.active_frames as f32 / 840.).min(1.)
    }
    pub fn time_scale(&self) -> f32 {
        if self.phase == BattlePhase::Resolution {
            return 1.;
        }
        0.08 + 0.47 * (self.active_frames.saturating_sub(840) as f32 / 240.).min(1.)
    }
    pub fn tier(&self, slot: usize) -> u8 {
        match self.charges[slot] {
            0 => 0,
            1..=2 => 1,
            3..=4 => 2,
            _ => 3,
        }
    }
    pub(super) fn impact(&mut self, x: f32) {
        let col = column(x);
        self.impacts[col] += 1;
        if self.impacts[col] >= self.impacts[self.target_col] {
            self.target_x = x;
            self.target_col = col;
        }
    }
}

impl Game {
    pub(super) fn encounter(&mut self) {
        self.battle.units.retain(|u| u.ally);
        if self.battle.units.is_empty() {
            for (i, kind) in [
                Kind::HeroPaladin,
                Kind::HeroBerserker,
                Kind::HeroFrost,
                Kind::HeroDemolisher,
            ]
            .into_iter()
            .enumerate()
            {
                self.add_actor(
                    kind,
                    [335., 168., 520., 80.][i],
                    [1, 2, 0, 1][i],
                    [120., 85., 75., 90.][i],
                );
            }
        }
        let roster: &[(Kind, f32, u8)] = match self.wave {
            1 => &[(Kind::EnemyGrunt, 198., 1), (Kind::EnemyArcher, 510., 0)],
            2 => &[
                (Kind::EnemyHound, 150., 2),
                (Kind::EnemyHeavy, 438., 1),
                (Kind::EnemyGrunt, 565., 0),
            ],
            3 => &[
                (Kind::EnemyHeavy, 175., 0),
                (Kind::EnemyArcher, 405., 2),
                (Kind::EnemyHound, 622., 1),
            ],
            4 => &[
                (Kind::EnemyGrunt, 140., 2),
                (Kind::EnemyHeavy, 322., 1),
                (Kind::EnemyArcher, 457., 0),
                (Kind::EnemyHound, 600., 1),
            ],
            _ => &[
                (Kind::ShoulderDrone, 150., 0),
                (Kind::EnemyBoss, 370., 1),
                (Kind::ShieldDrone, 589., 2),
            ],
        };
        for &(kind, x, lane) in roster {
            let hp = if kind == Kind::EnemyBoss {
                600.
            } else {
                120. + self.wave as f32 * 15.
            };
            self.add_actor(kind, x, lane, hp);
        }
        self.battle.quota = roster.len();
        self.battle.remaining = roster.len();
        self.battle.elapsed = 0;
        self.prepare_round();
    }
    fn add_actor(&mut self, kind: Kind, x: f32, lane: u8, hp: f32) {
        let x = CAMP + (x - 24.) / BRIDGE_SCALE;
        self.battle.spawn(kind, x, lane, hp);
    }
    fn prepare_round(&mut self) {
        self.round = Round::default();
        self.drops = [false; 3];
        self.round.trauma_hits = if self.battle.units[..4].iter().any(|u| u.hp <= 0.) {
            2
        } else {
            0
        };
        for u in &mut self.battle.units {
            u.stun = 0;
            u.anim = 0;
            u.vulnerable = false;
            u.armor_break = 0;
            if !u.ally {
                u.intent_interruptible = u.kind == Kind::EnemyBoss || self.rng.below(4) == 0;
                u.intent_kind = if u.intent_interruptible {
                    Intent::Ultimate
                } else if matches!(
                    u.kind,
                    Kind::EnemyArcher | Kind::ShoulderDrone | Kind::ShieldDrone
                ) {
                    Intent::Ranged
                } else {
                    Intent::Melee
                };
                u.intent_dmg =
                    (45. + self.wave as f32 * 6.) * if u.intent_interruptible { 1.65 } else { 1. };
                u.intent_col = self.rng.below(3) as usize;
            }
        }
        if self.wave >= 2 {
            let i = (self.wave - 2 + self.metrics.rounds as usize) % 3;
            self.ice[i] = Some(IceNode::new(IceKind::ALL[i]));
        }
    }
    pub(super) fn bind(&mut self, i: usize, slot: usize, points: u16, at: Vec2) {
        if self.battle.units[slot].hp > 0. {
            let charge = &mut self.round.charges[slot];
            *charge = charge.saturating_add(points * u16::from(self.balls[i].core.hit_credit()));
            self.balls[i].pips = (*charge).min(5) as u8;
            self.balls[i].class = self.battle.units[slot].ultimate;
        }
        self.toy_hit(i, at);
    }
    pub(super) fn revive_hit(&mut self, i: usize) {
        if self.round.trauma_hits == 0 {
            return;
        }
        self.round.trauma_hits = self.round.trauma_hits.saturating_sub(
            if self.balls[i].core == CoreType::GorillaHeavy {
                2
            } else {
                1
            },
        );
        if self.round.trauma_hits == 0 {
            for h in &mut self.battle.units[..4] {
                if h.hp <= 0. {
                    h.hp = h.max_hp * 0.55;
                    self.metrics.revives += 1;
                }
            }
            self.emit("Revive", TRAUMA, None);
        }
    }
    pub(super) fn enemy_target(&self, x: f32) -> Option<usize> {
        self.battle
            .units
            .iter()
            .enumerate()
            .skip(4)
            .filter(|(_, u)| u.hp > 0.)
            .min_by_key(|(_, u)| {
                let px = field_x(u.x);
                (column(px) != column(x), (px - x).abs() as u32)
            })
            .map(|(i, _)| i)
    }
    pub(super) fn bridge_motion(&mut self, dt: f32) {
        self.round.bridge_clock += dt;
        let t = self.round.bridge_clock / 60.;
        let dash = self.round.locked.map(|i| self.battle.units[i].x);
        // Ranged mechs retreat locally from a close hero, then return to their lane anchor.
        let squad: [Option<f32>; 4] = std::array::from_fn(|i| {
            let hero = &self.battle.units[i];
            (hero.hp > 0.).then_some(hero.x)
        });
        for (i, u) in self.battle.units.iter_mut().enumerate() {
            if u.hp <= 0. || u.stun > 0 {
                continue;
            }
            let lunging = i == 1 && (72..111).contains(&self.round.resolution_frame);
            let home = if lunging {
                dash.unwrap_or(u.home)
            } else {
                u.home
            };
            let mut offset = (t * 1.6 + i as f32).sin() * 9.;
            if matches!(
                u.kind,
                Kind::EnemyArcher | Kind::ShieldDrone | Kind::ShoulderDrone
            ) && let Some(distance) = squad
                .iter()
                .flatten()
                .map(|x| u.x - x)
                .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            {
                offset += distance.signum() * (48. - distance.abs()).clamp(0., 22.);
            }
            u.x += (home + offset - u.x) * (if lunging { 0.26 } else { 0.09 }) * dt;
            u.y = GROUND - 40. * f32::from(u.lane);
            if i == 1 && (111..129).contains(&self.round.resolution_frame) {
                u.y -= 12.
                    * ((self.round.resolution_frame - 111) as f32 * std::f32::consts::PI / 18.)
                        .sin();
            }
        }
        let units = &mut self.battle.units;
        for i in 1..units.len() {
            let (before, after) = units.split_at_mut(i);
            let b = &mut after[0];
            for a in before.iter_mut().filter(|a| a.ally == b.ally) {
                let dy = (a.y - b.y).abs();
                if dy >= 34. {
                    continue;
                }
                let dx = (b.x - a.x) * BRIDGE_SCALE;
                let gap = (34.1_f32.powi(2) - dy * dy).sqrt() - dx.abs();
                if gap > 0. {
                    let push = gap * 0.5 / BRIDGE_SCALE * if dx < 0. { -1. } else { 1. };
                    a.x -= push;
                    b.x += push;
                }
            }
        }
    }

    fn power_for(&mut self, slot: usize) -> f32 {
        if self.battle.units[slot].hp <= 0. {
            return 0.;
        }
        let c = self.round.charges[slot];
        let tier = self.round.tier(slot);
        self.battle.units[slot].anim = 1 + slot as u8;
        if tier == 3 {
            self.metrics.overclocks += 1;
            self.emit("Overclock", POD, None);
            if self.has(Daemon::SandyResonance) {
                self.round.resonance = true;
            }
            if self.has(Daemon::PsychoSurge) {
                self.frenzy_frames = self.frenzy_frames.max(720);
            }
        }
        [0.30, 1., 1.8, 3.][tier as usize]
            * (1. + 0.15 * f32::from(c.saturating_sub(5)))
            * self.round.multiplier
            * if self.round.skill_shot { 3.8 } else { 1. }
            * if self.has(Daemon::NoSafetyOverdrive) {
                1.2
            } else {
                1.
            }
    }
    pub fn intent_damage(&self, u: &Unit) -> f32 {
        let pressure = 1. + (self.round.active_frames.saturating_sub(840) as f32 / 3600.).min(1.);
        // The shoulder cannon strengthens the boss volley while it is operational.
        let cannon = u.kind == Kind::EnemyBoss
            && self.battle.units[4..]
                .iter()
                .any(|d| d.kind == Kind::ShoulderDrone && d.hp > 0. && d.stun == 0);
        u.intent_dmg * pressure * if cannon { 1.15 } else { 1. }
    }
    fn hit_team(&mut self, col: usize, damage: f32) {
        let blocked = damage.min(self.round.team_shield);
        self.round.team_shield -= blocked;
        if blocked > 0.
            && self.has(Daemon::ShieldCounter)
            && let Some(i) = self.enemy_target(self.round.target_x)
        {
            self.battle.units[i].hp -= blocked * 0.5;
        }
        if let Some(h) = self.battle.units[..4]
            .iter_mut()
            .filter(|u| u.hp > 0.)
            .min_by_key(|u| (column(field_x(u.x)) != col, u.kind != Kind::HeroPaladin))
        {
            h.hp = (h.hp - damage + blocked).max(0.);
        }
    }
    pub(super) fn resolve_frame(&mut self) {
        self.round.resolution_frame += 1;
        self.bridge_motion(1.);
        let x = self.round.target_x;
        match self.round.resolution_frame {
            1 => {
                let p = self.power_for(0);
                self.round.team_shield += 14. * p;
                if self.round.heavy {
                    for u in &mut self.battle.units[4..] {
                        if column(field_x(u.x)) == self.round.target_col {
                            u.armor_break = 1;
                            u.hp -= 8.;
                            u.x += 12.;
                        }
                    }
                }
                if p > 0.
                    && let Some(i) = self.enemy_target(x)
                {
                    self.battle.units[i].x += 16.;
                }
            }
            24 => {
                let p = self.power_for(2);
                let shielded = self.battle.units[4..]
                    .iter()
                    .any(|d| d.kind == Kind::ShieldDrone && d.hp > 0. && d.stun == 0);
                for u in &mut self.battle.units[4..] {
                    if p == 0. || u.hp <= 0. {
                        continue;
                    }
                    u.hp -= 6.
                        * p
                        * if shielded && u.kind == Kind::EnemyBoss && u.armor_break == 0 {
                            0.6
                        } else {
                            1.
                        };
                    u.vulnerable = true;
                    if self.round.charges[2] > 0 && u.intent_interruptible {
                        u.stun = 1;
                        self.metrics.interrupts += 1;
                    }
                }
            }
            49 => {
                let p = self.power_for(3);
                if let Some(i) = self.enemy_target(x) {
                    let col = column(field_x(self.battle.units[i].x));
                    for u in &mut self.battle.units[4..] {
                        if p > 0. && column(field_x(u.x)) == col {
                            u.hp -= 18. * p * if u.vulnerable { 1.25 } else { 1. };
                            u.armor_break = 1;
                            u.x += 12.;
                        }
                    }
                }
            }
            72 => {
                let p = self.power_for(1);
                self.round.slash_power = p;
                if p > 0. {
                    self.round.locked = self.enemy_target(x);
                }
                if self.round.tier(1) == 3
                    && let Some(i) = self.round.locked
                {
                    let target = self.battle.units[i].x;
                    self.emit("UltImpact", POD, Some(target));
                    self.effect(Impact::Ultimate, POD, target);
                }
            }
            78 | 90 | 102 => {
                if self.battle.units[1].hp > 0.
                    && let Some(i) = self.round.locked
                {
                    let hero = &self.battle.units[1];
                    self.round.afterimages[self.round.afterimage_count] =
                        vec2(field_x(hero.x), hero.y);
                    self.round.afterimage_count += 1;
                    let u = &mut self.battle.units[i];
                    u.hp -= 7. * self.round.slash_power * if u.armor_break > 0 { 1.4 } else { 1. };
                }
            }
            111 if self.round.slash_power > 0. => self.battle.units[1].anim = 5,
            129 => self.round.afterimage_count = 0,
            133 => self.hit_team(1, 18. * f32::from(self.round.bombs)),
            beat @ (136 | 152 | 168 | 184) => {
                let i = 4 + usize::from((beat - 136) / 16);
                if let Some(u) = self.battle.units.get(i)
                    && u.hp > 0.
                    && u.stun == 0
                {
                    let damage = self.intent_damage(u);
                    let col = u.intent_col;
                    self.battle.units[i].anim = 6;
                    self.hit_team(col, damage);
                }
            }
            _ => {}
        }
        self.battle.remaining = self.battle.units[4..].iter().filter(|u| u.hp > 0.).count();
        if self.battle.units[..4].iter().all(|u| u.hp <= 0.) {
            self.phase = Phase::Defeat;
            return;
        }
        let clear = self.battle.remaining == 0;
        if self.round.resolution_frame >= 210 {
            let resonance = self.round.resonance;
            if clear {
                self.round = Round::default();
            } else {
                self.prepare_round();
            }
            if resonance {
                self.spawn_support(
                    CoreType::Sandevistan,
                    vec2(190., 78.),
                    vec2(220., 320.),
                    1560,
                );
            }
            if clear && self.wave == 5 {
                self.phase = Phase::Victory;
            } else if clear {
                self.phase = Phase::Upgrade;
                self.roll_rewards();
            } else {
                self.chamber();
            }
        }
    }
}
