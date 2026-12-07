use super::*;
use crate::pilot::{Pilot, Strategy};

#[test]
fn deterministic_replay_preserves_float_bits_units_and_camp_hp() {
    let mut a = Game::new(19);
    let mut b = Game::new(19);
    let mut pilot = Pilot::new(Strategy::Skilled, 19);
    for _ in 0..3500 {
        if a.phase == Phase::Upgrade {
            let slot = pilot.pick(&a);
            assert!(a.choose(slot) && b.choose(slot));
        }
        let input = pilot.input(&a);
        a.step(input);
        b.step(input);
        assert_eq!(a.balls.len(), b.balls.len());
        for (x, y) in a.balls.iter().zip(&b.balls) {
            assert_eq!(
                [x.p.x.to_bits(), x.p.y.to_bits()],
                [y.p.x.to_bits(), y.p.y.to_bits()]
            );
        }
        assert_eq!(a.battle.units.len(), b.battle.units.len());
        assert_eq!(a.battle.camp_hp.to_bits(), b.battle.camp_hp.to_bits());
    }
    assert_eq!(
        serde_json::to_vec(&a).unwrap(),
        serde_json::to_vec(&b).unwrap()
    );
    assert!(a.metrics.units > 10 && a.wave > 1);
}

#[test]
fn lane_change_skill_and_four_multiplier_levels() {
    let mut g = Game::new(0);
    g.flashing = 1;
    g.handle(0, Hit::Lane(1, true));
    assert_eq!(g.metrics.units, 2);
    assert!(g.battle.units.iter().all(|u| u.kind == Kind::Elite));
    g.step(Input {
        left: true,
        ..Default::default()
    });
    assert_eq!(g.lanes, [true, false, false]);
    g.step(Input {
        right: true,
        ..Default::default()
    });
    assert_eq!(g.lanes, [false, true, false]);
    for (level, factor) in [(2, 1.25), (3, 1.55), (4, 1.9), (4, 1.9)] {
        for i in 0..3 {
            g.handle(0, Hit::Lane(i, false));
        }
        assert_eq!(
            (g.multiplier, g.metrics.max_multiplier, g.lanes),
            (level, level, [false; 3])
        );
        g.handle(0, Hit::Pop(0));
        let u = g.battle.units.last().unwrap();
        assert_eq!((u.hp, u.atk), (16. * factor, 3.2 * factor));
        assert!((g.battle.units[0].max_hp - 36. * factor).abs() < 0.001);
    }
}
#[test]
fn dispatches_and_causal_endpoints() {
    let mut g = Game::new(0);
    for (hit, kind, p) in [
        (Hit::Pop(2), Kind::Vanguard, POPS[2]),
        (Hit::Ramp, Kind::Knight, RAMP),
        (Hit::Orbit, Kind::Ranger, ORBIT),
    ] {
        g.handle(0, hit);
        let u = g.battle.units.last().unwrap();
        let e = g.events.last().unwrap();
        assert_eq!(u.kind, kind);
        assert_eq!(e.from, p);
        assert_eq!(e.to, Some(vec2(u.x, GROUND - 12.)));
    }
    for _ in 0..5 {
        g.handle(0, Hit::Sling(SLINGS[0][0]));
    }
    assert_eq!(g.energy, 0);
    assert!(g.battle.units.iter().all(|u| u.shield == 240));
}

#[test]
fn target_bank_barrages_every_enemy_then_lock_holds_and_releases_three() {
    let mut g = Game::new(19);
    for (k, x) in [(Kind::Goblin, CAMP), (Kind::Archer, OUTPOST)] {
        g.battle.spawn(k, x, 1., &g.modules);
    }
    for i in 0..3 {
        g.handle(0, Hit::Drop(i));
    }
    assert!(g.lock_lit && g.battle.units.iter().all(|u| u.hp <= 0.));
    assert_eq!(g.metrics.barrages, 1);
    g.balls[0].free(LOCK, vec2(0., 1.));
    g.step(Input::default());
    assert!(!g.lock_lit && g.balls[0].mode == Mode::Lock);
    for _ in 0..20 {
        g.step(Input::default());
        assert_eq!(g.balls.len(), 1);
    }
    g.step(Input::default());
    assert!(g.multiball);
    assert_eq!(g.balls.len(), 3);
    for b in g.balls.iter_mut().skip(1) {
        b.free(vec2(192., 509.), vec2(0., 10.));
    }
    g.step(Input::default());
    assert!(!g.multiball);
    assert_eq!((g.balls.len(), g.reload), (1, 0));
}

#[test]
fn saved_drain_preserves_multiplier_and_reload_lasts_150_frames() {
    let mut g = Game::new(0);
    let idle = Input::default();
    g.step(Input {
        plunge: true,
        ..idle
    });
    g.step(idle);
    assert_eq!(g.save, 300);
    g.multiplier = 3;
    g.balls[0].free(vec2(193., 510.), vec2(0., 0.));
    g.step(idle);
    assert_eq!(
        (g.balls[0].mode, g.metrics.drains, g.multiplier),
        (Mode::Launch, 0, 3)
    );
    for _ in 0..299 {
        g.step(idle);
    }
    assert_eq!(g.save, 0);
    g.balls[0].free(vec2(193., 510.), vec2(0., 0.));
    g.step(idle);
    assert_eq!((g.multiplier, g.reload, g.metrics.drains), (1, 150, 1));
    let enemy = g.battle.units.iter().find(|u| !u.ally).unwrap().id;
    let elapsed = g.battle.elapsed;
    let units = g.metrics.units;
    for _ in 0..149 {
        g.step(idle);
        assert!(g.balls.is_empty());
    }
    assert_eq!(g.metrics.units, units);
    assert_eq!(g.battle.elapsed, elapsed + 149);
    assert!(
        g.battle
            .units
            .iter()
            .all(|u| u.id != enemy || u.x < OUTPOST - 12.)
    );
    g.step(idle);
    assert_eq!(g.balls[0].mode, Mode::Ready);
}

#[test]
fn combined_and_stacked_modules_apply_in_battle() {
    let mut g = Game::new(7);
    g.modules = Modules([2, 2, 1, 1, 2, 1, 1, 1, 1]);
    for _ in 0..3 {
        g.handle(0, Hit::Pop(0));
    }
    assert_eq!(g.metrics.units, 5);
    assert_eq!(g.battle.units[0].hp, 20.);
    assert_eq!(g.battle.units[0].atk, 4.);
    g.battle
        .spawn(Kind::Guard, CAMP + 17., 1., &Modules::default());
    g.battle.step(1, &mut g.rng);
    let guard = g
        .battle
        .units
        .iter()
        .find(|u| u.kind == Kind::Guard)
        .unwrap();
    assert_eq!(guard.poison.len(), 10);
    assert!(g.battle.units[0].cooldown < 43);
    g.handle(0, Hit::Ramp);
    assert_eq!(
        g.battle
            .units
            .iter()
            .filter(|u| u.kind == Kind::Sapper)
            .count(),
        2
    );
    assert!(g.battle.units.iter().any(|u| u.burn > 0));
    // Leave a target at bow range after the two suicide sappers detonate.
    g.battle
        .spawn(Kind::Guard, CAMP + 110., 1., &Modules::default());
    g.handle(0, Hit::Orbit);
    g.battle.step(1, &mut g.rng);
    assert!(g.battle.shots.iter().any(|s| s.fan == 3));
    g.handle(0, Hit::Drop(0));
    g.handle(0, Hit::Drop(1));
    assert!(g.lock_lit);
    assert_eq!(g.metrics.barrages, 0);
    g.battle
        .spawn(Kind::Troll, OUTPOST, 1., &Modules::default());
    let hp = g.battle.units.last().unwrap().hp;
    g.handle(0, Hit::Drop(2));
    assert!((g.battle.units.last().unwrap().hp - (hp - 42. * 1.6)).abs() < 0.01);
    g.handle(0, Hit::Eject);
    assert_eq!((g.balls.len(), g.save), (4, 480));
}
#[test]
fn campaign_runs_to_both_terminal_states_through_buttons_and_upgrade_offers() {
    for (strategy, result) in [
        (Strategy::Skilled, Phase::Victory),
        (Strategy::NoFlipper, Phase::Defeat),
    ] {
        let mut g = Game::new(19);
        let mut pilot = Pilot::new(strategy, 19);
        let mut choices = 0;
        while g.frame < 15000 {
            match g.phase {
                Phase::Battle => {
                    g.step(pilot.input(&g));
                }
                Phase::Upgrade => {
                    assert_eq!(g.offers.len(), 3);
                    assert!(
                        g.offers[0] != g.offers[1]
                            && g.offers[0] != g.offers[2]
                            && g.offers[1] != g.offers[2]
                    );
                    assert!(!g.choose(3));
                    assert!(g.choose(pilot.pick(&g)));
                    choices += 1;
                }
                _ => break,
            }
        }
        assert_eq!(g.phase, result);
        if result == Phase::Victory {
            assert_eq!((g.wave, choices), (5, 4));
            assert_eq!(g.modules.0.iter().sum::<u8>(), 4);
        } else {
            assert_eq!(g.battle.camp_hp, 0.);
        }
    }
}

#[test]
fn nudge_and_analog_pull_follow_player_input() {
    let mut g = Game::new(1);
    g.step(Input {
        plunge: true,
        drag: Some(0.65),
        ..Input::default()
    });
    assert_eq!(g.power, 0.65);
    g.step(Input::default());
    assert_eq!(g.balls[0].mode, Mode::Launch);
    g.balls[0].free(vec2(194., 334.), vec2(0., 0.));
    g.step(Input {
        nudge: true,
        ..Input::default()
    });
    assert_eq!(g.nudge, 150);
    assert!(g.balls[0].vel.y < -100.);
    for i in 0..149 {
        g.step(Input {
            nudge: i % 2 == 1,
            ..Input::default()
        });
    }
    assert_eq!(g.nudge, 1);
    g.step(Input::default());
    assert_eq!(g.nudge, 0);
}

#[test]
fn shield_speed_poison_slow_and_armor_piercing_are_applied_during_combat() {
    fn displacement(side: Kind, pulse: bool, poison: bool) -> f32 {
        let mut b = Battle::new(1, 100.);
        b.spawn(side, 670., 1., &Modules::default());
        if pulse {
            b.pulse();
        }
        if poison {
            b.units[0].poison.push(180);
        }
        let x = b.units[0].x;
        b.step(1, &mut Rng::new(0));
        (b.units[0].x - x).abs()
    }
    let normal = displacement(Kind::Vanguard, false, false);
    assert!((displacement(Kind::Vanguard, true, false) / normal - 1.4).abs() < 0.001);
    let normal = displacement(Kind::Goblin, false, false);
    assert!((displacement(Kind::Goblin, false, true) / normal - 0.7).abs() < 0.001);
    let mut g = Game::new(1);
    g.battle.spawn(Kind::Guard, CAMP + 70., 1., &g.modules);
    g.handle(0, Hit::Orbit);
    let hp = g.battle.units[0].hp;
    let atk = g.battle.units[1].atk;
    g.battle.step(1, &mut Rng::new(0));
    assert_eq!(g.battle.units[0].hp, hp - atk);
}
