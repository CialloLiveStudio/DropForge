use super::*;

impl Game {
    pub fn has(&self, daemon: Daemon) -> bool {
        self.daemons & daemon.bit() != 0
    }

    pub(super) fn roll_rewards(&mut self) {
        self.rewards.clear();
        if self.daemons.count_ones() < 5 {
            let mut pool: Vec<_> = Daemon::ALL.into_iter().filter(|d| !self.has(*d)).collect();
            for _ in 0..2.min(pool.len()) {
                let i = self.rng.below(pool.len() as u32) as usize;
                self.rewards.push(Reward::Equip(pool.swap_remove(i)));
            }
        }
        let mut cores = CoreType::CYCLE.to_vec();
        while self.rewards.len() < 3 {
            let i = self.rng.below(cores.len() as u32) as usize;
            self.rewards.push(Reward::Expand(cores.swap_remove(i)));
        }
        self.rewards.rotate_left(self.rng.below(3) as usize);
    }

    pub(super) fn apply_reward(&mut self, reward: Reward) {
        match reward {
            Reward::Equip(d) if !self.has(d) && self.daemons.count_ones() < 5 => {
                self.daemons |= d.bit();
                self.metrics.daemons += 1;
                if d == Daemon::NoSafetyOverdrive {
                    self.post_timer = 0;
                }
            }
            Reward::Expand(c) => self.core_queue.push_back(c),
            _ => {}
        }
    }

    pub(super) fn spawn_support(&mut self, core: CoreType, at: Vec2, velocity: Vec2, ticks: u16) {
        let mut b = self.fresh();
        b.core = core;
        b.support = true;
        b.shadow = ticks;
        b.free(at, velocity * core.speed());
        self.balls.push(b);
        self.refresh_stack();
    }

    pub(super) fn toy_hit(&mut self, i: usize, at: Vec2) {
        let voltage = self.has(Daemon::HighVoltageCombo);
        let b = &mut self.balls[i];
        self.combo += u32::from(b.core.hit_credit());
        if b.core == CoreType::BlackwallGhost {
            self.arcs.push(ToyArc {
                kind: ArcKind::Blackwall,
                ball: b.id,
                from: b.p,
                to: at,
                age: 0,
            });
        }
        if voltage {
            b.streak += 1;
            if b.streak == 5 {
                b.streak = 0;
                for hero in self
                    .battle
                    .units
                    .iter_mut()
                    .filter(|u| u.ally && u.star > 0 && u.hp > 0.)
                {
                    hero.energy = (hero.energy + 35.).min(100.);
                }
            }
        }
        if b.core == CoreType::NanoSplit && !b.support {
            b.toy_hits += 1;
            if b.toy_hits == 3 {
                b.toy_hits = 0;
                for vx in [-380., 380.] {
                    self.spawn_support(CoreType::NanoSplit, at, vec2(vx, -580.), 1560);
                }
            }
        }
    }

    pub(super) fn arc_jump(&mut self, i: usize, from: Vec2) {
        if !self.has(Daemon::ArcJump) {
            return;
        }
        self.bumper_parity = !self.bumper_parity;
        if self.bumper_parity {
            return;
        }
        let standing = self.drops.iter().filter(|down| !**down).count();
        if standing != 0 {
            let n = self.rng.below(standing as u32) as usize;
            let j = (0..3).filter(|j| !self.drops[*j]).nth(n).unwrap();
            self.arcs.push(ToyArc {
                kind: ArcKind::ArcJump,
                ball: self.balls[i].id,
                from,
                to: DROPS[j],
                age: 0,
            });
            self.handle(i, Hit::Drop(j));
        }
    }

    pub(super) fn shatter_split(&mut self) {
        if self.has(Daemon::ShatterSplit)
            && let Some(main) = self.card_ball()
        {
            self.spawn_support(
                CoreType::NanoSplit,
                self.balls[main].p,
                vec2(410., -550.),
                1440,
            );
        }
    }

    pub fn lit_lanes(&self) -> u8 {
        if self.frenzy_frames > 0 {
            0b11111
        } else {
            self.spotlight
        }
    }

    fn stacking(&self) -> bool {
        self.frenzy_frames > 0
            && self
                .balls
                .iter()
                .filter(|b| !matches!(b.mode, Mode::Ready | Mode::Deployed))
                .nth(1)
                .is_some()
    }

    pub(super) fn refresh_stack(&mut self) {
        if self.stacking() {
            if self.stack_frames == 0 {
                self.metrics.stacks += 1;
            }
            self.stack_frames = self.frenzy_frames;
        } else {
            self.stack_frames = 0;
        }
    }

    pub fn orbital_multiplier(&self) -> f32 {
        if self.stacking() {
            3.
        } else if self.frenzy_frames > 0 {
            2.
        } else {
            1.
        }
    }

    pub(super) fn ice_mask(&self) -> u8 {
        self.ice
            .iter()
            .flatten()
            .fold(0, |mask, node| mask | node.kind.bit())
    }

    pub(super) fn tick_cyberware(&mut self) {
        self.burnout_frames = self.burnout_frames.saturating_sub(1);
        self.frenzy_frames = self.frenzy_frames.saturating_sub(1);
        self.arcs.retain_mut(|arc| {
            arc.age += 1;
            arc.age < 12
        });
        for slot in &mut self.ice {
            let Some(node) = slot else { continue };
            if node.frames_left == 0 {
                continue;
            } // Ramp lock persists until breached.
            node.frames_left -= 1;
            if node.frames_left == 0 {
                if node.kind == IceKind::LogicBomb {
                    self.battle.detonate_logic_bomb();
                }
                *slot = None;
            }
        }
        if self.wave >= 2 && self.battle.elapsed.is_multiple_of(420) {
            let i = (self.wave - 2 + self.battle.elapsed as usize / 420) % 3;
            self.ice[i].get_or_insert_with(|| IceNode::new(IceKind::ALL[i]));
        }
        self.refresh_stack();
    }

    pub(super) fn hit_ice(&mut self, i: usize, kind: IceKind) {
        let Some(node) = &mut self.ice[kind as usize] else {
            return;
        };
        let damage = if self.balls[i].core == CoreType::GorillaHeavy {
            2
        } else {
            1
        };
        node.hp = node.hp.saturating_sub(damage);
        let broken = node.hp == 0;
        let at = kind.center();
        self.toy_hit(i, at);
        self.charge(i, if kind == IceKind::RampIceLock { 1 } else { 0 }, true);
        if !broken {
            return;
        }
        self.ice[kind as usize] = None;
        self.emit(
            match kind {
                IceKind::LogicBomb => "Defuse",
                IceKind::RampIceLock => "Unlock",
                IceKind::EmGravityWell => "IceGlitch",
            },
            at,
            None,
        );
        self.metrics.ice_cleared += 1;
        self.frenzy_frames = self.frenzy_frames.max(720);
        self.refresh_stack();
        // A breach also disrupts the siege unit sharing the quickhack's socket.
        let slot = match kind {
            IceKind::LogicBomb => 0,
            IceKind::EmGravityWell => 1,
            IceKind::RampIceLock => self.battle.crystal_mask().trailing_zeros() as usize,
        };
        if let Some(x) = self.battle.shatter(slot) {
            self.metrics.crystals += 1;
            self.effect(Impact::Shatter, at, x);
        }
        if kind == IceKind::LogicBomb {
            let x = deployment_x(at.x);
            for enemy in self
                .battle
                .units
                .iter_mut()
                .filter(|u| !u.ally && (u.x - x).abs() <= 120.)
            {
                enemy.armor_break = 240;
            }
            self.battle.blast(x, 120., 110., 0);
        }
        self.strike(Impact::Heavy, at);
        self.shatter_split();
        if self.has(Daemon::IceFeedback) {
            self.battle.camp_hp = (self.battle.camp_hp + 6.).min(100.);
            for dx in [-42., 0., 42.] {
                self.strike(Impact::Pulse, at + vec2(dx, 0.));
            }
        }
    }
}
