use serde::{Deserialize, Serialize};

use crate::{
    battle::{Battle, EnemyKind, Fighter, Projectile, WAVES},
    forge::{
        DropPort, DropZone, ForgeChange, Marble, Motion, Piece, PieceKind, Point, Preview,
        RampTilt, Trait, Traits,
    },
};

pub const STARTING_GOLD: u32 = 144;
pub const ITEM_PRICE: u32 = 12;
pub const REROLL_PRICE: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Build,
    Battle,
    Victory,
    Defeat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speed {
    #[default]
    Normal,
    Double,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildError {
    WrongPhase,
    InvalidPosition,
    Occupied,
    MissingPiece,
    NotARamp,
    EmptySlot,
    InsufficientGold,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    MarbleDropped {
        id: u64,
        at: Point,
    },
    Forged {
        id: u64,
        kind: Trait,
        traits: Traits,
    },
    Sprung {
        id: u64,
        hits: u8,
    },
    Split {
        id: u64,
        child: u64,
        at: Point,
    },
    Unstuck {
        id: u64,
    },
    Airdrop {
        id: u64,
        x: f32,
        zone: DropZone,
    },
    Impact {
        id: u64,
        x: f32,
        zone: DropZone,
        slam: bool,
    },
    Explosion {
        x: f32,
        radius: f32,
        death: bool,
    },
    Hatched {
        id: u64,
        x: f32,
        traits: Traits,
    },
    EnemySpawned {
        id: u64,
        kind: EnemyKind,
        x: f32,
    },
    Attack {
        id: u64,
        target: Option<u64>,
        x: f32,
        arrows: u16,
    },
    SiegeThrow {
        id: u64,
        x: f32,
    },
    Fallen {
        id: u64,
        bounty: u32,
    },
    WaveCleared {
        wave: usize,
        bonus: u32,
    },
    CampFell {
        wave: usize,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Metrics {
    pub soldiers_forged: u64,
    pub total_traits: u64,
    pub landings_by_zone: [u64; 3],
    pub wave_ticks: [u64; WAVES.len()],
    pub waves_cleared: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn below(&mut self, limit: u32) -> u32 {
        // SplitMix64 makes zero and sequential seeds usable without platform entropy.
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut bits = self.0;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((bits ^ (bits >> 31)) % u64::from(limit)) as u32
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Game {
    phase: Phase,
    wave: usize,
    speed: Speed,
    gold: u32,
    shop: [Option<PieceKind>; 4],
    port: DropPort,
    pieces: Vec<Piece>,
    marbles: Vec<Marble>,
    battle: Battle,
    preview: Preview,
    next_id: u64,
    next_drop: u64,
    shop_rng: Rng,
    battle_rng: Rng,
    metrics: Metrics,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut game = Self {
            phase: Phase::Build,
            wave: 0,
            speed: Speed::Normal,
            gold: STARTING_GOLD,
            shop: [None; 4],
            port: DropPort::Center,
            pieces: Vec::new(),
            marbles: Vec::new(),
            battle: Battle::default(),
            preview: Preview::default(),
            next_id: 1,
            next_drop: 0,
            shop_rng: Rng::new(seed),
            battle_rng: Rng::new(seed ^ 0xade3c611941be541),
            metrics: Metrics::default(),
        };
        game.refresh_shop();
        game.refresh_preview();
        game
    }

    /// Start a scenario with an opening layout selected outside the shop.
    /// Every piece still costs the normal item price.
    pub fn with_layout(
        seed: u64,
        port: DropPort,
        layout: &[(PieceKind, Point)],
    ) -> Result<Self, BuildError> {
        let mut game = Self::new(seed);
        game.port = port;
        for &(kind, at) in layout {
            game.place(kind, at)?;
        }
        game.refresh_preview();
        Ok(game)
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn wave_number(&self) -> usize {
        self.wave + 1
    }
    pub fn speed(&self) -> Speed {
        self.speed
    }
    pub fn gold(&self) -> u32 {
        self.gold
    }
    pub fn shop(&self) -> &[Option<PieceKind>; 4] {
        &self.shop
    }
    pub fn drop_port(&self) -> DropPort {
        self.port
    }
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }
    pub fn marbles(&self) -> &[Marble] {
        &self.marbles
    }
    pub fn fighters(&self) -> &[Fighter] {
        &self.battle.fighters
    }
    pub fn projectiles(&self) -> &[Projectile] {
        &self.battle.projectiles
    }
    pub fn camp_hp(&self) -> f32 {
        self.battle.camp_hp
    }
    pub fn outpost_hp(&self) -> f32 {
        self.battle.outpost_hp
    }
    pub fn enemies_remaining(&self) -> usize {
        self.battle.remaining(WAVES[self.wave])
    }
    pub fn metrics(&self) -> &Metrics {
        &self.metrics
    }
    pub fn preview(&self) -> &Preview {
        &self.preview
    }

    /// Simulate one marble and its descendants on a private copy of the current layout.
    /// Trace samples are indexed by the original drop's simulation tick for playback.
    pub fn test_drop(&self) -> Result<Preview, BuildError> {
        self.require_build()?;
        Ok(Preview::run(self.port, &self.pieces))
    }

    pub fn set_drop_port(&mut self, port: DropPort) -> Result<(), BuildError> {
        self.require_build()?;
        self.port = port;
        self.refresh_preview();
        Ok(())
    }

    pub fn set_speed(&mut self, speed: Speed) {
        self.speed = speed;
    }

    pub fn buy(&mut self, slot: usize, at: Point) -> Result<u64, BuildError> {
        self.require_build()?;
        let kind = self
            .shop
            .get(slot)
            .copied()
            .flatten()
            .ok_or(BuildError::EmptySlot)?;
        let id = self.place(kind, at)?;
        self.shop[slot] = None;
        self.refresh_preview();
        Ok(id)
    }

    pub fn reroll(&mut self) -> Result<(), BuildError> {
        self.require_build()?;
        self.spend(REROLL_PRICE)?;
        self.refresh_shop();
        Ok(())
    }

    pub fn move_piece(&mut self, id: u64, at: Point) -> Result<(), BuildError> {
        self.require_build()?;
        let index = self.find_piece(id)?;
        self.pieces[index].at = self.available_position(at, Some(id))?;
        self.refresh_preview();
        Ok(())
    }

    pub fn flip_ramp(&mut self, id: u64) -> Result<RampTilt, BuildError> {
        self.require_build()?;
        let index = self.find_piece(id)?;
        let tilt = match self.pieces[index].kind {
            PieceKind::Ramp(RampTilt::Left) => RampTilt::Right,
            PieceKind::Ramp(RampTilt::Right) => RampTilt::Left,
            _ => return Err(BuildError::NotARamp),
        };
        self.pieces[index].kind = PieceKind::Ramp(tilt);
        self.refresh_preview();
        Ok(tilt)
    }

    pub fn sell(&mut self, id: u64) -> Result<(), BuildError> {
        self.require_build()?;
        let index = self.find_piece(id)?;
        self.pieces.remove(index);
        self.gold += ITEM_PRICE / 2;
        self.refresh_preview();
        Ok(())
    }

    pub fn start_wave(&mut self) -> Result<(), BuildError> {
        self.require_build()?;
        self.phase = Phase::Battle;
        self.next_drop = 0;
        Ok(())
    }

    /// Advance one 60 Hz simulation tick, independent of playback speed.
    pub fn step(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        if self.phase != Phase::Battle {
            return events;
        }
        let wave = WAVES[self.wave];
        let tick = self.metrics.wave_ticks[self.wave];
        if tick == self.next_drop {
            let marble = Marble::new(self.take_id(), self.port);
            events.push(Event::MarbleDropped {
                id: marble.id,
                at: marble.at,
            });
            self.marbles.push(marble);
            self.next_drop += u64::from(wave.drop_interval_ticks);
        }
        self.metrics.wave_ticks[self.wave] += 1;
        self.battle
            .spawn(wave, &mut self.battle_rng, &mut self.next_id, &mut events);
        self.gold += self.battle.step(wave, &mut events);
        self.step_marbles(&mut events);
        self.gold += self.battle.collect_dead(&mut events);
        if self.battle.camp_hp <= 0.0 {
            self.phase = Phase::Defeat;
            events.push(Event::CampFell {
                wave: self.wave_number(),
            });
        } else if self.enemies_remaining() == 0 && self.battle.outpost_hp <= 0.0 {
            self.clear_wave(wave.bonus_gold, &mut events);
        }
        events
    }

    /// Call once per real-time 60 Hz frame to apply 1x or 2x playback.
    pub fn advance_frame(&mut self) -> Vec<Event> {
        let mut events = self.step();
        if self.speed == Speed::Double && self.phase == Phase::Battle {
            events.extend(self.step());
        }
        events
    }

    /// Hash the complete simulation state with stable field and entity ordering.
    pub fn state_hash(&self) -> u64 {
        let bytes = serde_json::to_vec(self).expect("simulation state is serializable");
        bytes.into_iter().fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        })
    }

    fn step_marbles(&mut self, events: &mut Vec<Event>) {
        let active = std::mem::take(&mut self.marbles);
        self.marbles = Vec::with_capacity(active.capacity());
        for mut marble in active {
            let id = marble.id;
            let x = marble.at.x;
            match marble.step(&self.pieces, |change| {
                events.push(match change {
                    ForgeChange::Trait(kind, traits) => Event::Forged { id, kind, traits },
                    ForgeChange::Spring(hits) => Event::Sprung { id, hits },
                    ForgeChange::Unstick => Event::Unstuck { id },
                });
            }) {
                Motion::Move => {}
                Motion::Split => {
                    let child = self.take_id();
                    events.push(Event::Split {
                        id,
                        child,
                        at: marble.at,
                    });
                    self.marbles.extend(marble.split(child));
                    continue;
                }
                Motion::Exit => events.push(Event::Airdrop {
                    id,
                    x: marble.at.x,
                    zone: DropZone::at(marble.at.x),
                }),
                Motion::Land => {
                    let zone = DropZone::at(x);
                    events.push(Event::Impact {
                        id,
                        x,
                        zone,
                        slam: marble.traits.anvil >= 2,
                    });
                    self.metrics.soldiers_forged += 1;
                    self.metrics.total_traits += u64::from(marble.traits.total());
                    self.metrics.landings_by_zone[zone.index()] += 1;
                    self.battle.hatch(&marble, events);
                    continue;
                }
            }
            self.marbles.push(marble);
        }
    }

    fn clear_wave(&mut self, bonus: u32, events: &mut Vec<Event>) {
        self.gold += bonus;
        self.metrics.waves_cleared += 1;
        events.push(Event::WaveCleared {
            wave: self.wave_number(),
            bonus,
        });
        if self.wave + 1 == WAVES.len() {
            self.phase = Phase::Victory;
        } else {
            self.wave += 1;
            self.phase = Phase::Build;
            self.marbles.clear();
            self.battle.reset(WAVES[self.wave]);
            self.refresh_shop();
        }
    }

    fn require_build(&self) -> Result<(), BuildError> {
        if self.phase == Phase::Build {
            Ok(())
        } else {
            Err(BuildError::WrongPhase)
        }
    }

    fn available_position(&self, at: Point, except: Option<u64>) -> Result<Point, BuildError> {
        let at = at.snapped().ok_or(BuildError::InvalidPosition)?;
        if self.pieces.iter().any(|p| {
            Some(p.id) != except
                && (p.at.x - at.x).powi(2) + (p.at.y - at.y).powi(2) < 16.0_f32.powi(2)
        }) {
            return Err(BuildError::Occupied);
        }
        Ok(at)
    }

    fn find_piece(&self, id: u64) -> Result<usize, BuildError> {
        self.pieces
            .iter()
            .position(|p| p.id == id)
            .ok_or(BuildError::MissingPiece)
    }

    fn place(&mut self, kind: PieceKind, at: Point) -> Result<u64, BuildError> {
        let at = self.available_position(at, None)?;
        self.spend(ITEM_PRICE)?;
        let id = self.take_id();
        self.pieces.push(Piece { id, at, kind });
        Ok(id)
    }

    fn spend(&mut self, amount: u32) -> Result<(), BuildError> {
        self.gold = self
            .gold
            .checked_sub(amount)
            .ok_or(BuildError::InsufficientGold)?;
        Ok(())
    }

    fn take_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn refresh_shop(&mut self) {
        self.shop = std::array::from_fn(|_| {
            let pool = &PieceKind::SHOP_POOL;
            Some(pool[self.shop_rng.below(pool.len() as u32) as usize])
        });
    }

    fn refresh_preview(&mut self) {
        self.preview = Preview::run(self.port, &self.pieces);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GROUND_Y, OUTPOST_X};

    #[test]
    fn same_seed_and_layout_replay_to_identical_state_and_events() {
        let layout = [
            (PieceKind::Peg(Trait::Venom), Point::new(320.0, 40.0)),
            (PieceKind::Splitter, Point::new(320.0, 72.0)),
            (PieceKind::Spring, Point::new(300.0, 84.0)),
        ];
        let mut a = Game::with_layout(17, DropPort::Center, &layout).unwrap();
        let mut b = Game::with_layout(17, DropPort::Center, &layout).unwrap();
        for _ in 0..40_000 {
            if a.phase() == Phase::Build {
                a.start_wave().unwrap();
                b.start_wave().unwrap();
            }
            assert_eq!(a.step(), b.step());
            if matches!(a.phase(), Phase::Defeat | Phase::Victory) {
                break;
            }
        }
        assert!(matches!(a.phase(), Phase::Defeat | Phase::Victory));
        assert_eq!(a.metrics(), b.metrics());
        assert_eq!(a.camp_hp().to_bits(), b.camp_hp().to_bits());
        assert_eq!(a.state_hash(), b.state_hash());
        assert_eq!(
            serde_json::to_vec(&a).unwrap(),
            serde_json::to_vec(&b).unwrap()
        );
    }

    #[test]
    fn build_actions_are_frozen_and_refresh_the_side_effect_free_preview() {
        let ramp = (PieceKind::Ramp(RampTilt::Left), Point::new(320.0, 76.0));
        let mut game = Game::with_layout(42, DropPort::Center, &[ramp]).unwrap();
        let hash = game.state_hash();
        assert!(game.advance_frame().is_empty());
        let preview = game.test_drop().unwrap();
        assert_eq!(&preview, game.preview());
        assert_eq!(game.state_hash(), hash);
        assert!(preview.traces[0].landing.unwrap().x < 220.0);
        let ramp_id = game.pieces()[0].id;
        assert_eq!(game.flip_ramp(ramp_id), Ok(RampTilt::Right));
        assert!(game.preview().traces[0].landing.unwrap().x > 420.0);
        let gold = game.gold();
        game.move_piece(ramp_id, Point::new(479.0, 79.0)).unwrap();
        assert_eq!(game.pieces()[0].at, Point::new(480.0, 80.0));
        assert_eq!(game.gold(), gold);
        assert_eq!(game.preview().traces[0].landing.unwrap().x, 320.0);
        assert_eq!(
            game.buy(0, Point::new(480.0, 80.0)),
            Err(BuildError::Occupied)
        );
        assert!(game.shop().iter().all(Option::is_some));
        let peg_id = game.buy(0, Point::new(100.0, 60.0)).unwrap();
        assert_eq!(game.gold(), gold - ITEM_PRICE);
        assert_eq!(game.shop()[0], None);
        assert_eq!(
            game.buy(0, Point::new(120.0, 60.0)),
            Err(BuildError::EmptySlot)
        );
        game.sell(peg_id).unwrap();
        assert_eq!(game.gold(), gold - ITEM_PRICE / 2);
        game.reroll().unwrap();
        assert!(game.shop().iter().all(Option::is_some));
        assert_eq!(game.gold(), gold - ITEM_PRICE / 2 - REROLL_PRICE);
        game.set_drop_port(DropPort::LeftCenter).unwrap();
        assert_eq!(game.preview().traces[0].landing.unwrap().x, 200.0);
        game.start_wave().unwrap();
        assert_eq!(
            game.move_piece(ramp_id, Point::new(100.0, 90.0)),
            Err(BuildError::WrongPhase)
        );
        assert_eq!(game.test_drop(), Err(BuildError::WrongPhase));
    }

    #[test]
    fn actual_exit_impact_and_hatch_match_the_preview_bit_for_bit() {
        let ramp = (PieceKind::Ramp(RampTilt::Right), Point::new(320.0, 76.0));
        let mut game = Game::with_layout(3, DropPort::Center, &[ramp]).unwrap();
        let landing = game.preview().traces[0].landing.unwrap();
        assert_eq!(landing.y, GROUND_Y);
        game.start_wave().unwrap();
        let mut exited = false;
        for _ in 0..600 {
            let events = game.step();
            for event in &events {
                match *event {
                    Event::Airdrop {
                        id: 2,
                        x,
                        zone: DropZone::Right,
                    } => {
                        assert_eq!(x.to_bits(), landing.x.to_bits());
                        exited = true;
                    }
                    Event::Impact {
                        id: 2,
                        x,
                        zone: DropZone::Right,
                        slam: false,
                    } => {
                        assert!(exited);
                        assert_eq!(x.to_bits(), landing.x.to_bits());
                        assert!(events.contains(&Event::Hatched {
                            id: 2,
                            x,
                            traits: Traits::default()
                        }));
                        let fighter = game.fighters().iter().find(|f| f.id == 2).unwrap();
                        assert_eq!(fighter.x.to_bits(), x.to_bits());
                        return;
                    }
                    _ => {}
                }
            }
        }
        panic!("first marble did not land");
    }

    #[test]
    fn double_playback_advances_two_ticks_and_drop_schedule_is_in_simulation_time() {
        let mut game = Game::new(0);
        game.set_speed(Speed::Double);
        game.start_wave().unwrap();
        let mut events = game.advance_frame();
        assert_eq!(game.metrics().wave_ticks[0], 2);
        for _ in 0..39 {
            events.extend(game.advance_frame());
        }
        assert_eq!(game.metrics().wave_ticks[0], 80);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::MarbleDropped { .. }))
                .count(),
            1
        );
        assert!(
            game.advance_frame()
                .iter()
                .any(|e| matches!(e, Event::MarbleDropped { .. }))
        );
        assert_eq!(game.metrics().wave_ticks[0], 82);
    }

    #[test]
    fn every_wave_requires_gate_and_enemy_clear_and_pays_only_once() {
        let mut game = Game::new(0);
        let mut expected_gold = game.gold();
        for (index, wave) in WAVES.into_iter().enumerate() {
            game.start_wave().unwrap();
            game.battle.outpost_hp = 0.0;
            game.step();
            assert_eq!(game.phase(), Phase::Battle);
            assert_eq!(game.enemies_remaining(), wave.enemies.len());
            game.battle.outpost_hp = 1.0;
            while game.enemies_remaining() > 0 {
                game.battle.fighters.clear();
                game.battle.spawn(
                    wave,
                    &mut game.battle_rng,
                    &mut game.next_id,
                    &mut Vec::new(),
                );
            }
            game.step();
            assert_eq!(game.phase(), Phase::Battle);
            let mut player = Marble::new(game.take_id(), DropPort::Center);
            player.at.x = OUTPOST_X - 1.0;
            game.battle.hatch(&player, &mut Vec::new());
            let events = game.step();
            assert!(events.contains(&Event::WaveCleared {
                wave: index + 1,
                bonus: wave.bonus_gold
            }));
            expected_gold += wave.bonus_gold;
            assert_eq!(game.gold(), expected_gold);
            assert_eq!(game.metrics().waves_cleared, index + 1);
            assert_eq!(
                game.phase(),
                if index == 4 {
                    Phase::Victory
                } else {
                    Phase::Build
                }
            );
            assert!(game.step().is_empty());
        }
        assert_eq!(game.start_wave(), Err(BuildError::WrongPhase));
    }

    #[test]
    fn camp_at_zero_ends_the_run_with_no_wave_bonus() {
        let mut game = Game::new(0);
        let gold = game.gold();
        game.start_wave().unwrap();
        game.battle.camp_hp = 0.0;
        assert!(game.step().contains(&Event::CampFell { wave: 1 }));
        assert_eq!(game.phase(), Phase::Defeat);
        assert_eq!(game.metrics().waves_cleared, 0);
        assert_eq!(game.gold(), gold);
        assert!(game.step().is_empty());
    }
}
