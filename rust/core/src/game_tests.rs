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
            for (i, m) in g.modules.0.iter().enumerate() {
                assert_eq!(i, m.bay());
            }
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
    g.unit(Kind::Ranger, CAMP + 12.);
    let hp = g.battle.units[0].hp;
    let atk = g.battle.units[1].atk;
    g.battle.step(1, &mut Rng::new(0));
    assert_eq!(g.battle.units[0].hp, hp - atk);
}

#[test]
fn installed_modules_drop_and_forge_independently() {
    use Kind::*;
    let kinds = [
        Vanguard, Slime, Golem, Knight, Bombardier, Mage, Ranger, Paladin, Raider, Runner, Sapper,
        Warden,
    ];
    for (id, m) in Module::ALL.into_iter().enumerate() {
        let mut g = Game::new(0);
        g.phase = Phase::Upgrade;
        g.offers = vec![m];
        assert!(g.choose(0));
        g.battle.camp_hp = 75.;
        let at = [POPS[0], RAMP, DROPS[0], SLINGS[0][0]][m.bay()];
        g.module_hit(0, m.bay(), at, (m.bay() == 2).then_some(0));
        g.module_hit(0, m.bay(), at, None);
        let u = &g.battle.units[0];
        assert_eq!((u.x, u.kind, u.fall), (screen_x(at.x), kinds[id], 30));
        assert_eq!(
            (g.metrics.units, g.balls[0].points, g.balls[0].traits),
            (1, 1, 1 << [0, 2, 8, 1, 3, 5, 4, 6, 7, 9, 3, 1][id])
        );
        match m {
            Module::Prism => assert_eq!(g.balls[1].shadow, 840),
            Module::Ward => assert_eq!(g.battle.camp_hp, 78.),
            Module::Furnace => assert_eq!(g.balls[0].mode, Mode::Furnace),
            Module::Mortar => assert_eq!(g.battle.shots.len(), 1),
            Module::Magnet => assert!(g.balls[0].vel.y < 0.),
            _ => {}
        }
    }
}
#[test]
fn grade_and_passive_exits() {
    for (points, tier, gravity) in [
        (0, 1, 1.),
        (3, 1, 1.),
        (4, 2, 1.08),
        (8, 2, 1.08),
        (9, 3, 1.16),
        (15, 3, 1.16),
        (16, 4, 1.26),
    ] {
        for (x, landing) in [(30., CAMP + 36.), (193., 600.), (355., OUTPOST - 44.)] {
            let mut g = Game::new(17);
            let b = &mut g.balls[0];
            b.points = points;
            b.traits = 17;
            b.free(vec2(x, 510.), Vec2::default());
            assert_eq!((b.tier(), b.gravity()), (tier, gravity));
            g.multiplier = 2;
            g.step(Input::default());
            let hero = &g.battle.units[0];
            assert_eq!(
                (g.reload, g.multiplier, hero.tier, hero.traits, hero.x),
                (120, 1, tier as u8, 17, landing)
            );
            for _ in 0..119 {
                g.step(Input::default());
                assert!(g.balls.is_empty());
            }
            g.step(Input::default());
            assert_eq!(g.balls[0].mode, Mode::Ready);
        }
    }
}
#[test]
fn pod_sweep_landing_cluster_stun_and_instant_replacement() {
    let mut g = Game::new(12);
    g.multiplier = 3;
    for x in [371., 480., 484., 498.] {
        g.battle.spawn(Kind::Troll, x, 1., &g.modules);
    }
    let b = &mut g.balls[0];
    b.points = 9;
    b.traits = 5;
    b.free(POD, vec2(12., -600.));
    g.step(Input::default());
    assert_eq!(
        (g.metrics.meteors, g.reload, g.balls[0].points, g.multiplier),
        (1, 0, 0, 3)
    );
    let h = &g.battle.units[4];
    assert_eq!((h.tier, h.traits, h.x), (3, 5, 480.));
    for _ in 0..29 {
        g.step(Input::default());
    }
    assert_eq!(g.battle.units[1].stun, 72);
    assert!(g.battle.units[1].hp < 320.);
    assert_eq!(g.battle.units[0].stun, 0);
}
#[test]
fn target_bank_lock_releases_three_and_launch_saves_for_four_seconds() {
    let mut g = Game::new(9);
    g.set_pull(0.5);
    g.step(Input::default());
    assert_eq!(g.save, 240);
    for i in 0..3 {
        g.balls[0].hit_delay = 0;
        g.handle(0, Hit::Drop(i));
    }
    assert!(g.lock_lit);
    g.balls[0].free(LOCK, Vec2::default());
    for _ in 0..22 {
        g.step(Input::default());
    }
    assert_eq!(g.balls.len(), 3);
    assert_eq!(g.balls[1].traits, 0);
}
#[test]
fn snapshot_matches_simulation() {
    let mut g = Game::new(1);
    g.handle(0, Hit::Pop(0));
    let mut v = vec![];
    g.pack(&mut v);
    assert_eq!(v.len(), 17 + 9 + 12 + 24 + 9 + 2);
    assert_eq!(
        &v[17..24],
        &[1., screen_x(FEED.x), screen_y(FEED.y), 1., 1., 1., 1.]
    );
    assert_eq!(v[62], screen_x(POPS[0].x));
    assert_eq!(v[63], screen_y(POPS[0].y));
}
#[test]
fn perf_smoke() {
    let mut g = Game::new(11);
    let mut buf = vec![];
    let mut elapsed = std::time::Duration::ZERO;
    for frame in 0..1000 {
        while g.balls.len() < 3 {
            let b = g.fresh();
            g.balls.push(b);
        }
        for (i, b) in g.balls.iter_mut().enumerate() {
            if b.mode == Mode::Ready {
                b.free(POPS[i] + vec2(0., -25.), vec2(50., 160.));
            }
        }
        while g.battle.units.len() < 50 {
            let i = g.battle.units.len();
            g.battle.spawn(
                if i.is_multiple_of(2) {
                    Kind::Knight
                } else {
                    Kind::Troll
                },
                CAMP + 10. * i as f32,
                10.,
                &g.modules,
            );
        }
        while g.battle.shots.len() < 30 {
            g.battle.shots.push(Shot {
                from: CAMP,
                to: OUTPOST,
                ally: true,
                ticks: 12,
                fan: 1,
            });
        }
        let now = std::time::Instant::now();
        g.step(Input {
            left: frame % 7 < 3,
            right: frame % 11 < 4,
            ..Input::default()
        });
        g.pack(&mut buf);
        std::hint::black_box(&buf);
        elapsed += now.elapsed();
        assert_eq!(g.phase, Phase::Battle);
    }
    let ms = elapsed.as_secs_f64();
    println!("perf_smoke 1000 frames, average {ms:.5} ms");
    assert!(ms < 0.5);
}
