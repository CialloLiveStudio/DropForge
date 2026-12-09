use super::*;
use crate::Ultimate;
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
    assert_eq!(g.battle.units[0].hp, hp - atk * 0.4);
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
        if m.bay() != 0 {
            g.module_hit(0, m.bay(), at, None);
        }
        let u = &g.battle.units[0];
        assert_eq!((u.x, u.kind, u.fall), (deployment_x(at.x), kinds[id], 30));
        assert_eq!(
            (g.metrics.units, g.balls[0].points, g.balls[0].traits),
            (1, 1, 1 << [0, 2, 8, 1, 3, 5, 4, 6, 7, 9, 3, 1][id])
        );
        match m {
            Module::Prism => assert_eq!(g.balls[1].shadow, 840),
            Module::Ward => assert_eq!(g.battle.camp_hp, 78.),
            Module::Furnace => assert_eq!(g.balls[0].mode, Mode::Furnace),
            Module::Mortar => assert!(
                g.effects
                    .iter()
                    .any(|fx| fx.kind == Impact::Mortar && fx.x == deployment_x(at.x))
            ),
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
        for x in [30., 193., 355.] {
            let landing = deployment_x(x);
            let mut g = Game::new(17);
            let b = &mut g.balls[0];
            b.points = points;
            b.pips = if tier > 1 { 3 } else { 0 };
            b.traits = 17;
            b.free(vec2(x, 510.), Vec2::default());
            assert_eq!((b.tier(), b.gravity()), (tier, gravity));
            g.multiplier = 2;
            g.step(Input::default());
            let hero = &g.battle.units[0];
            assert_eq!(
                (g.reload, g.multiplier, hero.tier, hero.traits, hero.x),
                (
                    270,
                    1,
                    if tier == 1 { 0 } else { tier as u8 },
                    if tier == 1 { 0 } else { 17 },
                    landing
                )
            );
            for _ in 0..269 {
                g.step(Input::default());
                assert!(g.balls.is_empty());
            }
            g.step(Input::default());
            assert_eq!(g.balls[0].mode, Mode::Ready);
        }
    }
}
#[test]
fn pod_sweep_landing_cluster_stun_frenzy_and_observation() {
    let mut g = Game::new(12);
    g.multiplier = 3;
    for x in [371., 595., 604., 618.] {
        g.battle.spawn(Kind::Troll, x, 1., &g.modules);
    }
    let b = &mut g.balls[0];
    b.points = 9;
    b.pips = 3;
    b.traits = 5;
    b.free(POD, vec2(12., -600.));
    g.step(Input::default());
    assert_eq!(
        (g.metrics.meteors, g.reload, g.balls.len(), g.multiplier),
        (1, 270, 0, 3)
    );
    let h = &g.battle.units[4];
    assert_eq!((h.tier, h.traits, h.x), (3, 5, deployment_x(POD.x)));
    for _ in 0..29 {
        g.step(Input::default());
    }
    assert_eq!(g.battle.units[1].stun, 90);
    assert_eq!(g.battle.units[4].frenzy, 300);
    assert!(g.battle.units[1].hp < 320.);
    assert_eq!(g.battle.units[0].stun, 0);
}
#[test]
fn target_bank_lock_releases_three_and_launch_saves_for_six_seconds() {
    let mut g = Game::new(9);
    g.set_pull(0.5);
    g.step(Input::default());
    assert_eq!(g.save, 360);
    for i in 0..3 {
        g.balls[0].hit_delay = 0;
        g.handle(0, Hit::Drop(i));
    }
    assert!(g.lock_lit);
    g.balls[0].free(ORBIT + vec2(0., 1.), vec2(0., -300.));
    for _ in 0..49 {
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
    assert_eq!(v.len(), 17 + 9 + 12 + 24 + 9 + 12 + 40 + 13);
    assert_eq!(
        &v[17..24],
        &[1., screen_x(FEED.x), screen_y(FEED.y), 1., 1., 1., 1.]
    );
    assert_eq!(v[42], screen_x(POPS[0].x));
    assert_eq!(v[43], screen_y(POPS[0].y));
}
#[test]
fn perf_smoke() {
    let mut g = Game::new(11);
    let mut buf = vec![];
    let mut elapsed = std::time::Duration::ZERO;
    let mut cyber = Vec::new();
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
        for (ally, n) in [(true, 36), (false, 10)] {
            let count = g
                .battle
                .units
                .iter()
                .filter(|u| u.ally == ally && u.tier == 0)
                .count();
            for i in count..n {
                g.battle.spawn(
                    if ally {
                        Module::ALL[i % 12].kind()
                    } else {
                        Kind::Guard
                    },
                    340. + 5. * i as f32,
                    10.,
                    &g.modules,
                );
            }
        }
        for (i, class) in [
            Ultimate::Beam,
            Ultimate::Frost,
            Ultimate::Dome,
            Ultimate::Venom,
        ]
        .into_iter()
        .enumerate()
        {
            if !g
                .battle
                .units
                .iter()
                .any(|h| h.star == 3 && h.ultimate == class)
            {
                g.battle
                    .spawn(class.hero_kind(), 365. + 9. * i as f32, 10., &g.modules);
                let h = g.battle.units.last_mut().unwrap();
                h.tier = 4;
                h.star = 3;
                h.ultimate = class;
            }
        }
        if frame % 60 == 0 {
            for h in g.battle.units.iter_mut().filter(|u| u.star > 0) {
                h.energy = 100.;
            }
        }
        while g.battle.shots.len() < 30 {
            g.battle.shots.push(Shot {
                from: CAMP,
                to: OUTPOST,
                ally: true,
                ticks: 12,
                fan: 1,
                style: 5,
            });
        }
        g.post_timer = POST_TICKS;
        g.lock_lit = true;
        g.kickback = true;
        if frame % 120 == 0 {
            g.balls[0].free(SPINNER + vec2(0., 1.), vec2(0., -800.));
            g.balls[1].free(RAMP + vec2(0., 1.), vec2(0., -650.));
            g.balls[2].free(SAUCER, vec2(0., -200.));
        }
        let now = std::time::Instant::now();
        g.step(Input {
            left: frame % 7 < 3,
            right: frame % 11 < 4,
            ..Input::default()
        });
        g.pack(&mut buf);
        g.pack_cyber_state(&mut cyber);
        g.pack_cyber_field(&mut buf);
        std::hint::black_box((&buf, &cyber));
        elapsed += now.elapsed();
        assert_eq!(g.phase, Phase::Battle);
    }
    let ms = elapsed.as_secs_f64();
    println!("perf_smoke 1000 frames, average {ms:.5} ms");
    assert!(g.battle.casts >= 4);
    assert!(ms < 0.5);
}

#[test]
fn spinner_decay_pairs_award_strikers_and_points() {
    let mut g = Game::new(1);
    g.balls[0].free(SPINNER + vec2(0., 1.), vec2(0., -1200.));
    g.step(Input::default());
    let initial = g.spinner_speed;
    for _ in 0..600 {
        g.spin();
    }
    assert!(g.spinner_speed < initial && g.metrics.spins == 10);
    assert_eq!((g.metrics.units, g.balls[0].points), (5, 5));
}
#[test]
fn saucer_holds_192_substeps_and_restores_kicker() {
    let mut g = Game::new(1);
    g.kickback = false;
    g.battle.camp_hp = 80.;
    g.balls[0].free(SAUCER, vec2(0., -130.));
    for _ in 0..48 {
        g.step(Input::default());
    }
    assert_eq!(g.balls[0].mode, Mode::Saucer);
    assert!(!g.kickback);
    g.step(Input::default());
    assert!(g.kickback && g.balls[0].vel.y < 0. && g.balls[0].vel.x < 0.);
    assert_eq!((g.battle.camp_hp, g.balls[0].points), (85., 3));
}
#[test]
fn center_post_charges_saves_and_retracts() {
    let mut g = Game::new(1);
    for _ in 0..6 {
        g.balls[0].hit_delay = 0;
        g.handle(0, Hit::Pop(0));
    }
    assert_eq!(g.post_timer, 330);
    g.balls[0].free(POST - vec2(0., 17.), vec2(0., 570.));
    g.step(Input::default());
    assert!(g.metrics.post_saves > 0 && g.balls[0].vel.y < 0.);
    g.balls[0] = Ball::new(1);
    for _ in 0..329 {
        g.step(Input::default());
    }
    assert_eq!(g.post_timer, 0);
}
#[test]
fn kickback_consumed_on_far_left_outlane() {
    let mut g = Game::new(1);
    g.balls[0].free(vec2(32., 464.), vec2(0., 360.));
    g.step(Input::default());
    assert!(!g.kickback && g.balls[0].vel.y < 0.);
}
#[test]
fn multiball_observes_only_after_final_deployment() {
    let mut g = Game::new(1);
    g.handle(0, Hit::Eject);
    for left in [2, 1, 0] {
        g.balls[0].free(vec2(220., 510.), Vec2::default());
        g.step(Input::default());
        assert_eq!(g.balls.len(), left);
        assert_eq!(g.reload, if left == 0 { 270 } else { 0 });
    }
}
#[test]
fn destroyed_supply_and_elite_ammo_and_capacity() {
    let mut g = Game::new(1);
    assert_eq!(g.magazine, [Ammo::Standard; 3]);
    g.battle.spawn(Kind::Guard, 550., 1., &g.modules);
    g.battle.units[0].hp = 0.;
    g.battle.blast(530., 100., 20., 0);
    g.step(Input::default());
    assert_eq!(
        g.magazine,
        [
            Ammo::Standard,
            Ammo::Standard,
            Ammo::Standard,
            Ammo::Standard,
            Ammo::Gold,
            Ammo::Flame
        ]
    );
    g.reward(Ammo::Standard, CAMP);
    g.step(Input::default());
    assert_eq!(g.metrics.earned, 3);
    for ammo in [Ammo::Gold, Ammo::Flame] {
        g.balls.clear();
        g.magazine = [ammo].into();
        g.chamber();
        assert_eq!(g.balls[0].tier(), if ammo == Ammo::Gold { 2 } else { 1 });
        assert_eq!(
            g.balls[0].traits,
            if ammo == Ammo::Flame { 1024 } else { 0 }
        );
    }
}
#[test]
fn emergency_forge_mints_after_ten_seconds_or_allied_kill() {
    for accelerate in [false, true] {
        let mut g = Game::new(1);
        g.balls.clear();
        g.magazine.clear();
        if accelerate {
            g.battle.spawn(Kind::Goblin, 300., 1., &g.modules);
            g.battle.units[0].hp = 1.;
            g.battle.spawn(Kind::Knight, 305., 1., &g.modules);
        }
        for tick in 0..(if accelerate { 563 } else { 599 }) {
            g.step(Input::default());
            if tick == 0 {
                g.battle.units.retain(|u| !u.ally);
            }
            assert!(g.balls.is_empty());
        }
        g.step(Input::default());
        assert_eq!(g.balls[0].mode, Mode::Ready);
        assert_eq!(g.magazine, [Ammo::Standard]);
    }
}

#[test]
fn flags_freeze_then_restore_the_same_army_and_table() {
    let mut g = Game::new(44);
    g.unit(Kind::Vanguard, 690.);
    let ball = g.balls[0].clone();
    g.hero(&ball, 620., DropKind::Drain);
    g.balls[0].free(RAMP, vec2(9., -160.));
    g.magazine = [Ammo::Flame].into();
    for wave in 1..5 {
        for u in &mut g.battle.units {
            u.hp = u.max_hp * 0.4;
        }
        // Finish a real flag by defeating each incoming group.
        while g.phase == Phase::Battle {
            if g.battle.remaining == 1 {
                g.balls = vec![Ball::new(910)];
                g.balls[0].free(vec2(193., 330.), vec2(30., -55.));
                g.magazine = [Ammo::Flame].into();
            }
            g.battle.blast(500., 600., 100000., 0);
            g.step(Input::default());
        }
        assert_eq!(g.phase, Phase::Upgrade);
        assert_eq!(g.balls[0].mode, Mode::Free);
        assert_eq!(g.magazine.front(), Some(&Ammo::Flame));
        assert!(g.magazine.iter().filter(|a| **a == Ammo::Standard).count() >= 2);
        assert!(g.battle.units.iter().any(|u| u.tier > 0));
        let before = g.clone();
        g.step(Input::default());
        assert_eq!(g.frame, before.frame);
        assert!(g.choose(0));
        assert_eq!(g.wave, wave + 1);
        assert_eq!(g.magazine, before.magazine);
        assert_eq!(
            serde_json::to_vec(&g.balls).unwrap(),
            serde_json::to_vec(&before.balls).unwrap()
        );
        assert_eq!(g.battle.units.len(), before.battle.units.len());
        for (a, b) in g.battle.units.iter().zip(before.battle.units) {
            assert_eq!((a.id, a.x, a.tier), (b.id, b.x, b.tier));
            assert_eq!(a.hp, (b.hp + b.max_hp * 0.25).min(b.max_hp));
            assert!(a.rally);
        }
    }
}

#[test]
fn excess_deployments_stack_banner_after_veteran_upgrade() {
    let mut g = Game::new(7);
    for _ in 0..21 {
        g.unit(Kind::Knight, CAMP);
    }
    assert_eq!((g.battle.units.len(), g.battle.banner), (10, 1));
    let b = g.balls[0].clone();
    for _ in 0..30 {
        g.hero(&b, CAMP, DropKind::Drain);
        for _ in 0..30 {
            g.battle.resolve_arrivals();
        }
    }
    assert_eq!((g.battle.units.len(), g.battle.banner), (14, 19));
}

#[test]
fn archers_walk_to_gate_and_both_fuses_repel_and_stun() {
    let mut g = Game::new(8);
    g.battle.spawn(Kind::Archer, 364., 30., &g.modules);
    g.step(Input::default());
    let mut buf = vec![];
    g.pack(&mut buf);
    assert_eq!(buf[buf.len() - 3], 1.);
    assert_eq!(g.battle.camp_hp, 100.);
    assert!(g.battle.shots.is_empty());
    for (hp, expected, fuses) in [(51., 44., 1), (1., 15., 0)] {
        g.battle.camp_hp = hp;
        let a = &mut g.battle.units[0];
        a.x = CAMP;
        a.atk = 7.;
        a.stun = 0;
        a.cooldown = 0;
        let health = a.hp;
        g.step(Input::default());
        let a = &g.battle.units[0];
        assert_eq!((g.battle.camp_hp, g.battle.fuses), (expected, fuses));
        assert!(a.x > 500. && a.hp < health);
        assert_eq!(a.stun, 150);
    }
    assert_eq!(g.battle.invulnerable, 90);
    let caster = &mut g.battle.units[0];
    caster.kind = Kind::Hexer;
    caster.x = CAMP;
    caster.stun = 0;
    caster.cooldown = 0;
    g.step(Input::default());
    assert_eq!(g.battle.camp_hp, 15.);
}

#[test]
fn test_plunger_launches_into_upper_playfield() {
    let mut landings = [0; 3];
    let mut full_velocities = Vec::new();
    for (index, charge) in [0.55, 0.75, 1.].into_iter().enumerate() {
        for id in 0..19 {
            let mut b = Ball::new(id);
            b.launch(charge);
            let mut hits = Vec::new();
            let mut lane_seen = false;
            let mut bumper_seen = false;
            for _ in 0..720 {
                b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
                for h in hits.drain(..) {
                    match h {
                        Hit::Lane(i, true) => {
                            assert!((b.p - LANES[i]).len() < 1.);
                            landings[index] |= 1 << i;
                            lane_seen = true;
                            if index == 2 {
                                full_velocities.push(b.vel.x.to_bits());
                            }
                        }
                        Hit::Pop(_) => bumper_seen = true,
                        _ => (),
                    }
                }
                if bumper_seen || b.p.y > 505. {
                    break;
                }
            }
            assert!(lane_seen && (index != 2 || bumper_seen));
        }
    }
    assert_eq!(landings, [2, 4, 1]);
    full_velocities.sort_unstable();
    full_velocities.dedup();
    assert!(full_velocities.len() >= 3);
}

#[test]
fn test_flipper_sightlines_and_angle_spread() {
    for (side, &pivot) in PIVOTS[..2].iter().enumerate() {
        let arm = tip(side, 0.) - pivot;
        let sign = if side == 0 { 1. } else { -1. };
        let normal = vec2(arm.y * sign, -arm.x * sign) * (1. / arm.len());
        let mut angles = Vec::new();
        let mut zones = std::collections::BTreeSet::new();
        let mut ramps = 0;
        for ratio in [0.22, 0.38, 0.54, 0.70, 0.86] {
            let mut b = Ball::new(1);
            b.free(
                pivot + arm * ratio + normal * (RADIUS + FLIP_RADIUS + 0.01),
                vec2(0., 15.),
            );
            let mut lift = [0.; 3];
            let mut hits = Vec::new();
            let mut crossed = false;
            for tick in 0..240 {
                let next = lift_flippers(lift, side == 0 && tick < 35, side == 1 && tick < 35);
                let prev = b.p;
                b.step(lift, next, false, [false; 3], 0, &mut hits);
                lift = next;
                if tick == 0 {
                    assert!(hits.contains(&Hit::Flip(side)));
                    angles.push((b.vel.x * 1.8).atan2(-b.vel.y * 1.25).to_degrees());
                }
                if side == 1 && tick < 60 && prev.x > 298. && prev.y < 315. {
                    assert!(b.vel.y < 0., "early rebound at {prev:?}");
                }
                if prev.y >= 220. && b.p.y < 220. {
                    zones.insert((b.p.x / 75.) as u32);
                    crossed = true;
                }
                if hits.contains(&Hit::Ramp) && side == 0 {
                    ramps += 1;
                    zones.insert(0);
                    break;
                }
                if crossed && tick >= 60 {
                    break;
                }
            }

            if side == 1 {
                assert!(
                    crossed && !hits.iter().any(|h| matches!(h, Hit::Sling(_))),
                    "right {ratio} ended at {:?} {hits:?}",
                    b.p
                );
            }
        }
        println!(
            "side {side} projected spread {:.2} degrees",
            (angles[0] - angles[4]).abs()
        );
        assert!((angles[0] - angles[4]).abs() >= 65., "{angles:?}");
        if side == 0 {
            assert!(ramps <= 2 && zones.len() >= 3, "{ramps} {zones:?}");
        }
    }
}

#[test]
fn test_strict_1d_frontline_blocking() {
    let mut battle = Battle::new(1, 100.);
    battle.quota = 0;
    let mods = Modules::default();
    let mut rng = Rng::new(5);
    for x in [435., 451.] {
        battle.spawn(Kind::Knight, x, 1., &mods);
        let guard = battle.units.last_mut().unwrap();
        guard.tier = u8::from(x > 440.);
        guard.atk = 1.;
    }
    for i in 0..10 {
        battle.spawn(
            if i % 3 == 0 {
                Kind::Hexer
            } else {
                Kind::Berserker
            },
            525. + i as f32,
            3.,
            &mods,
        );
        let enemy = battle.units.last_mut().unwrap();
        enemy.siege = i % 2 == 0;
        enemy.speed = 210.;
    }
    let mut contacted = false;
    for _ in 0..1800 {
        battle.step(1, &mut rng);
        let Some(front) = battle
            .units
            .iter()
            .filter(|u| u.ally)
            .map(|u| u.x)
            .max_by(f32::total_cmp)
        else {
            break;
        };
        for enemy in battle.units.iter().filter(|u| !u.ally) {
            assert!(enemy.x >= front - 6.);
            contacted |= enemy.x - front <= 23.;
        }
    }
    assert!(contacted && battle.units.iter().all(|u| !u.ally));
}

#[test]
fn test_allied_formation_no_clumping() {
    let mut b = Battle::new(1, 100.);
    b.quota = 0;
    let mut rng = Rng::new(1);
    for (kind, affix) in [
        (Kind::Ranger, 16),
        (Kind::Mage, 32),
        (Kind::Vanguard, 1),
        (Kind::Knight, 2),
    ] {
        for i in 0..5 {
            b.spawn(
                if i == 4 { Kind::Elite } else { kind },
                390.,
                1.,
                &Modules::default(),
            );
            if i == 4 {
                let u = b.units.last_mut().unwrap();
                u.tier = 3;
                u.traits = affix;
            }
        }
    }
    for _ in 0..1200 {
        b.step(1, &mut rng);
    }
    let mut previous = f32::NEG_INFINITY;
    let mut means = Vec::new();
    assert_eq!(b.units.len(), 20);
    for tier in b.units.as_chunks::<5>().0 {
        let mut x: Vec<_> = tier.iter().map(|u| u.x).collect();
        x.sort_by(f32::total_cmp);
        assert!(
            x[0] > previous && x.windows(2).all(|pair| pair[1] - pair[0] > 5.),
            "{x:?}, previous {previous}"
        );
        previous = x[4];
        means.push(x.iter().sum::<f32>() / 5.);
    }
    assert!(means[3] - means[0] >= 110.);
}

#[test]
fn test_chevron_spotlight_mission_and_resonance() {
    let mut game = Game::new(19);
    game.battle.spawn(Kind::Knight, CAMP, 1., &game.modules);
    game.battle.spawn(Kind::Goblin, OUTPOST, 1., &game.modules);
    game.battle.spawn(Kind::Vanguard, CAMP, 1., &game.modules);
    for u in &mut game.battle.units {
        u.hp = u.max_hp * 0.45;
    }
    game.battle.units[2].hp = 0.;
    let enemy_hp = game.battle.units[1].hp;
    game.balls.push(Ball::new(2));
    let unlit = (0..5).find(|i| game.spotlight & (1 << i) == 0).unwrap();
    game.handle(0, Hit::Chevron(unlit));
    assert_eq!((game.balls[0].points, game.metrics.chevrons), (1, 0));
    for n in 1..=3 {
        let i = game.spotlight.trailing_zeros() as usize;
        game.balls[0].free(CHEVRONS[i] + vec2(0., 1.), vec2(0., -600.));
        let mut hits = Vec::new();
        game.balls[0].step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
        assert!(hits.contains(&Hit::Chevron(i)));
        for h in hits {
            game.handle(0, h);
        }
        assert_eq!(game.spotlight & (1 << i), 0);
        assert!((1..=2).contains(&game.spotlight.count_ones()));
        assert_eq!(
            (game.metrics.chevrons, game.combo, game.multiplier),
            (n, n, n as u8 + 1)
        );
    }
    assert_eq!((game.balls[0].points, game.balls[1].points), (9, 2));
    let units = &game.battle.units;
    assert!((units[0].hp / units[0].max_hp - 0.65).abs() < 1e-5);
    assert_eq!(
        (units[0].frenzy, units[1].frenzy, units[2].frenzy),
        (240, 0, 0)
    );
    assert!(units[1].hp == enemy_hp && units[2].hp <= 0.);
    assert_eq!(
        game.events.iter().filter(|e| e.kind == "Chevron").count(),
        3
    );
    assert_eq!(game.events.iter().filter(|e| e.kind == "Surge").count(), 1);
    let mut packed = Vec::new();
    game.pack(&mut packed);
    assert_eq!(
        &packed[packed.len() - 11..packed.len() - 7],
        &[game.spotlight as f32, 3., 1., 60.]
    );
}

#[test]
fn test_center_drain_gap_ratio() {
    let gap = (tip(1, 0.) - tip(0, 0.)).len() - 2. * FLIP_RADIUS;
    let ratio = gap / (2. * RADIUS);
    println!("drain opening {ratio:.4} ball diameters");
    assert!(
        (2.40..=2.60).contains(&ratio),
        "clear gap {ratio} diameters"
    );
    let mut g = Game::new(19);
    for lane in 0..3 {
        g.handle(0, Hit::Lane(lane, false));
    }
    assert_eq!(g.post_timer as f32 / 60., 5.5);
}

#[test]
fn test_drop_pod_magnetic_capture_tier_gated() {
    assert_eq!((POD_MOUTH, POD_FIELD), (16. * 1.25, 2.1 * RADIUS));
    for points in [0, 4, 9] {
        let mut g = Game::new(19);
        g.battle.quota = 0;
        for x in [355., 594., 602., 610.] {
            g.battle.spawn(Kind::Troll, x, 2., &g.modules);
        }
        g.multiplier = 3;
        g.combo = 7;
        let pos = POD + vec2(POD_MOUTH + POD_FIELD - 0.08, 0.);
        g.balls[0].free(pos, vec2(0., -55.));
        g.balls[0].points = points;
        g.balls[0].pips = if points > 0 { 3 } else { 0 };
        g.balls[0].traits = 4;
        g.step(Input::default());
        if points == 0 {
            assert_eq!(g.balls[0].mode, Mode::Free);
            assert_eq!(g.balls[0].p.x.to_bits(), pos.x.to_bits());
            assert_eq!(g.metrics.meteors, 0);
            continue;
        }
        assert_eq!(g.balls[0].mode, Mode::Magnetic);
        let outer = (g.balls[0].p - POD).len();
        for _ in 0..6 {
            g.step(Input::default());
        }
        assert!((g.balls[0].p - POD).len() < outer && g.balls[0].p.y != pos.y);
        for _ in 0..12 {
            if g.balls.is_empty() {
                break;
            }
            g.step(Input::default());
        }
        assert!(g.balls.is_empty());
        assert_eq!(
            (g.metrics.meteors, g.reload, g.combo, g.multiplier),
            (1, 270, 7, 3)
        );
        let hero = &g.battle.units[4];
        assert_eq!((hero.drop, hero.traits), (DropKind::Super, 4));
        assert_eq!(hero.x, deployment_x(POD.x));
        for _ in 0..29 {
            g.step(Input::default());
        }
        assert_eq!(g.battle.units[4].frenzy, 300);
        for enemy in &g.battle.units[1..4] {
            assert_eq!(enemy.stun, 90);
            assert!(enemy.hp < enemy.max_hp);
        }
    }
}

#[test]
fn test_manual_active_meteor_drop_rules() {
    let setup = |points, ticks| {
        let mut g = Game::new(19);
        let b = &mut g.balls[0];
        b.free(vec2(191., 325.), Vec2::default());
        b.points = points;
        b.field_ticks = ticks;
        b.pips = 3;
        b.traits = 33;
        g.combo = 11;
        g.multiplier = 3;
        g
    };
    for button in [
        Input {
            manual_drop: true,
            ..Default::default()
        },
        Input {
            plunge: true,
            ..Default::default()
        },
    ] {
        let mut partial = setup(16, 200);
        partial.balls[0].pips = 2;
        partial.step(button);
        assert_eq!(partial.metrics.manual_drops, 0);
        let mut g = setup(4, 97);
        let x = deployment_x(g.balls[0].p.x);
        g.battle.spawn(Kind::Troll, x + 12., 2., &g.modules);
        g.battle.spawn(Kind::Troll, x - 100., 2., &g.modules);
        g.step(button);
        assert_eq!(
            (g.metrics.manual_drops, g.reload, g.combo, g.multiplier),
            (1, 270, 11, 3)
        );
        let h = &g.battle.units[2];
        assert_eq!(
            (h.x, h.tier, h.traits, h.drop),
            (x, 2, 33, DropKind::Tactical)
        );
        for _ in 0..29 {
            g.step(Input::default());
        }
        assert_eq!(g.battle.units[0].stun, 60);
        assert!(g.battle.units[0].hp < g.battle.units[0].max_hp);
        assert_eq!((g.battle.units[1].stun, g.battle.units[2].frenzy), (0, 0));
    }
    let mut g = setup(4, 200);
    g.balls[0].points = 10;
    let mut best = g.balls[0].clone();
    best.id = 2;
    best.points = 14;
    g.balls.push(best);
    g.balls.push(Ball::new(3));
    g.selected_ball = 2;
    g.step(Input {
        plunge: true,
        ..Default::default()
    });
    assert_eq!(
        (
            g.balls.len(),
            g.balls[0].id,
            g.metrics.manual_drops,
            g.reload
        ),
        (2, 1, 1, 0)
    );
    assert!(g.battle.units.iter().any(|u| u.tier == 3));
    g.step(Input::default());
    assert_eq!(g.balls[1].mode, Mode::Launch);

    let mut g = setup(5, 97);
    g.balls.push(Ball::new(2));
    g.step(Input {
        manual_drop: true,
        ..Default::default()
    });
    assert_eq!(
        (g.balls.len(), g.balls[0].mode, g.reload),
        (1, Mode::Ready, 270)
    );
}

#[test]
fn test_casual_human_pilot_deterministic() {
    fn replay() -> (Vec<u8>, Vec<u32>) {
        let mut g = Game::new(19);
        let mut pilot = Pilot::new(Strategy::CasualHuman, 19);
        let mut delays = 0u16;
        while g.frame < 36000 {
            match g.phase {
                Phase::Upgrade => {
                    assert!(g.choose(pilot.pick(&g)));
                }
                Phase::Battle => {
                    let input = pilot.input(&g);
                    let frames = pilot.reaction_frames();
                    if frames > 0 {
                        assert!((180. ..=240.).contains(&(1000. * frames as f32 / 60.)));
                        delays |= 1 << frames;
                    }
                    g.step(input);
                }
                _ => break,
            }
        }
        assert!(matches!(g.phase, Phase::Victory | Phase::Defeat));
        assert_eq!(delays.count_ones(), 4);
        let mut packed = vec![];
        g.pack(&mut packed);
        (
            serde_json::to_vec(&g).unwrap(),
            packed.into_iter().map(f32::to_bits).collect(),
        )
    }
    assert_eq!(replay(), replay());
}

#[test]
fn test_new_ball_ready_alert_lifecycle() {
    let mut game = Game::new(7);
    assert!(game.plunger_ball_ready && game.ammo_reload_just_triggered);
    assert!(
        game.step(Input::default())
            .iter()
            .any(|e| e.kind == "BallReady")
    );
    game.step(Input {
        plunge: true,
        ..Input::default()
    });
    assert!(!game.plunger_ball_ready && !game.ammo_reload_just_triggered);
    game.step(Input::default());
    game.balls.clear();
    game.reload = 270;
    for _ in 1..270 {
        game.step(Input::default());
        assert!(!game.plunger_ball_ready);
    }
    game.step(Input::default());
    assert!(game.plunger_ball_ready && game.ammo_reload_just_triggered);
    assert_eq!(game.new_ball_alert_timer, 0);
    game.step(Input::default());
    assert!(game.plunger_ball_ready && !game.ammo_reload_just_triggered);
    game.balls.clear();
    game.magazine.clear();
    game.emergency = 599;
    game.step(Input::default());
    assert!(game.ammo_reload_just_triggered);
}
#[test]
fn test_open_card_hero_forge_deterministic_class_selection() {
    let mut g = Game::new(0);
    for i in 0..3 {
        g.balls[0].hit_delay = 0;
        g.handle(0, Hit::Pop(i));
    }
    assert_eq!((g.balls[0].class, g.balls[0].pips), (Ultimate::Jaunt, 1));
    g.handle(0, Hit::Drop(1));
    g.modules.0[1] = Module::Frost;
    g.handle(0, Hit::Orbit);
    assert_eq!((g.balls[0].class, g.balls[0].pips), (Ultimate::Dome, 3));
    g.balls[0].hit_delay = 0;
    g.handle(0, Hit::Ramp);
    g.step(Input {
        manual_drop: true,
        ..Default::default()
    });
    assert!(
        g.battle
            .units
            .iter()
            .any(|u| u.star == 1 && u.ultimate == Ultimate::Frost)
    );
    let mut partial = Ball::new(9);
    partial.pips = 2;
    partial.points = 40;
    partial.class = Ultimate::Frost;
    partial.binding = Module::Frost;
    g.drain(partial);
    assert_eq!(g.metrics.heroes, 1);
    assert_eq!(g.battle.units.last().unwrap().kind, Kind::Mage);
}
#[test]
fn test_hero_cap_four_merge_starup_and_overcharge() {
    let mut g = Game::new(19);
    let mut ball = g.balls[0].clone();
    for affix in [16, 1, 8, 32] {
        ball.traits = affix;
        ball.class = match affix {
            16 => Ultimate::Beam,
            1 => Ultimate::Jaunt,
            8 => Ultimate::Slam,
            _ => Ultimate::Frost,
        };
        g.hero(&ball, CAMP, DropKind::Drain);
    }
    let base = g.battle.units[0].max_hp;
    ball.traits = 16;
    ball.class = Ultimate::Beam;
    for rank in 2..=3 {
        g.battle.units[0].hp = 1.;
        g.hero(&ball, OUTPOST, DropKind::Super);
        for _ in 0..30 {
            g.battle.resolve_arrivals();
        }
        let h = &g.battle.units[0];
        assert!(g.battle.meteor_impact);
        assert_eq!((h.star, h.hp), (rank, h.max_hp));
        assert!((h.hp - base * if rank == 2 { 1.5 } else { 2.15 }).abs() < 0.001);
    }
    for _ in 0..6 {
        g.hero(&ball, CAMP, DropKind::Drain);
        for _ in 0..30 {
            g.battle.resolve_arrivals();
        }
    }
    for h in &mut g.battle.units {
        assert_eq!(h.star, 3);
        h.hp = h.max_hp * 0.5;
        h.energy = 75.;
    }
    g.battle.units[2].energy = 0.;
    g.hero(&ball, CAMP, DropKind::Drain);
    for _ in 0..30 {
        g.battle.resolve_arrivals();
    }
    assert_eq!((g.battle.units.len(), g.battle.banner), (4, 1));
    assert_eq!(g.battle.units[2].energy, 100.);
    assert!(
        g.battle
            .units
            .iter()
            .all(|u| (u.hp / u.max_hp - 0.85).abs() < 0.001)
    );
}
#[test]
fn test_six_hero_ultimates_telegraph_and_effects() {
    use Ultimate::*;
    for (scene, pair) in [(1, [Beam, Jaunt]), (2, [Frost, Dome])] {
        let mut g = Game::new(19);
        g.showcase_scene(scene);
        for kind in pair {
            assert!(
                g.battle.zones.iter().any(|z| z.kind == kind),
                "missing {kind:?}"
            );
        }
    }
    for kind in [Beam, Jaunt, Slam, Frost, Dome, Venom] {
        let mut g = Game::new(5);
        let b = g.balls[0].clone();
        g.hero(&b, 500., DropKind::Drain);
        let h = &mut g.battle.units[0];
        h.fall = 0;
        h.star = 3;
        h.ultimate = kind;
        h.energy = 100.;
        h.hp *= 0.5;
        let hp = h.hp;
        g.battle.spawn(Kind::Guard, 530., 20., &g.modules);
        let initial = g.battle.units[1].hp;
        for tick in 0..=21 {
            assert!(g.battle.hero_step(0));
            assert_eq!(g.battle.units[0].charge, 21 - tick);
            assert_eq!(g.battle.casts, u32::from(tick == 21));
        }
        g.battle.step_zones();
        let z = g.battle.zones[0];
        assert_eq!((z.kind, z.star), (kind, 3));
        match kind {
            Dome => {
                assert!(g.battle.units[0].hp > hp && z.absorb > 0.);
            }
            Frost => {
                assert_eq!(z.duration, 204);
                assert!(g.battle.hero_step(1));
                for _ in 1..z.duration {
                    g.battle.step_zones();
                }
                assert!(g.battle.units[1].hp < initial);
            }
            Slam => assert!(g.battle.units[1].x > 530. && g.battle.units[1].stun > 0),
            Venom => assert!(g.battle.units[1].etched > 0 && g.battle.units[1].hp < initial),
            _ => assert!(g.battle.units[1].hp < initial),
        }
    }
}

#[test]
fn test_boss_cannot_damage_base_from_range() {
    let mut b = Battle::new(5, 100.);
    b.quota = 0;
    let mods = Modules::default();
    b.spawn(Kind::Troll, OUTPOST, 152., &mods);
    b.spawn(Kind::Elite, 505., 1., &mods);
    let h = &mut b.units[1];
    h.star = 3;
    h.ultimate = Ultimate::Jaunt;
    h.energy = 100.;
    h.max_hp = 10_000_000.;
    h.hp = h.max_hp;
    h.atk = 0.;
    let mut rng = Rng::new(3);
    let mut jaunt = false;
    let mut stone = false;
    for _ in 0..3600 {
        b.step(5, &mut rng);
        jaunt |= b.zones.iter().any(|z| z.kind == Ultimate::Jaunt);
        stone |= b.shots.iter().any(|s| !s.ally);
        assert!(b.units[0].x > BASE_MELEE_CONTACT_X);
        assert_eq!(b.camp_hp, 100.);
    }
    assert!(jaunt && stone);
}

#[test]
fn test_eight_units_and_six_distinct_hero_classes() {
    use std::collections::BTreeSet;
    let mut ids = BTreeSet::new();
    let mut packed = Vec::new();
    for m in Module::ALL {
        let mut g = Game::new(1);
        g.unit(m.kind(), CAMP);
        g.pack(&mut packed);
        ids.insert(packed[55 + 9 * g.balls.len()] as u8);
    }
    for bit in [16, 1, 8, 32, 64, 4] {
        let mut g = Game::new(1);
        let mut ball = Ball::new(1);
        ball.traits = bit;
        ball.class = match bit {
            16 => Ultimate::Beam,
            1 => Ultimate::Jaunt,
            8 => Ultimate::Slam,
            32 => Ultimate::Frost,
            64 => Ultimate::Dome,
            _ => Ultimate::Venom,
        };
        g.hero(&ball, CAMP, DropKind::Tactical);
        g.pack(&mut packed);
        ids.insert(packed[55 + 9 * g.balls.len()] as u8);
    }
    assert_eq!(ids, (0..14).collect());
    for m in [Module::Mortar, Module::Prism, Module::Ward] {
        let mut b = Battle::new(1, 100.);
        b.quota = 0;
        let mods = Modules::default();
        b.crates = [0.; 2];
        b.spawn(m.kind(), 360., 1., &mods);
        for x in [398., 460., 478.] {
            b.spawn(
                if m == Module::Ward {
                    Kind::Knight
                } else {
                    Kind::Guard
                },
                x,
                2.,
                &mods,
            );
        }
        for u in &mut b.units[1..] {
            u.cooldown = 500;
            u.hp = 90.;
        }
        b.step(1, &mut Rng::new(3));
        match m {
            Module::Ward => assert!(b.units[3].hp > 90.),
            Module::Mortar => {
                assert!(b.units[3].hp < 90. && b.units[2].hp < 90. && b.units[1].hp == 90.)
            }
            _ => assert!(b.units[1..].iter().all(|u| u.hp < 90.)),
        }
    }
}

#[test]
fn test_swivel_cannon_capture_fire_and_wall_blast() {
    for manual in [true, false] {
        let mut g = Game::new(12);
        g.balls[0].free(SWIVEL, vec2(0., -400.));
        g.step(Input::default());
        assert_eq!(g.balls[0].mode, Mode::Swivel);
        let mut fired = false;
        for _ in 0..156 {
            fired = g
                .step(Input {
                    plunge: manual,
                    ..Default::default()
                })
                .iter()
                .any(|e| e.kind == "Barrage");
            if fired {
                break;
            }
        }
        assert!(fired && g.balls[0].vel.len() > 900.);
        assert_eq!(g.effects.last().unwrap().kind, Impact::Heavy);
    }
}
#[test]
fn test_three_bank_drop_targets_and_jackpot() {
    let mut g = Game::new(3);
    for (i, at) in DROPS.into_iter().enumerate() {
        g.balls[0].free(at + vec2(0., 14.), vec2(0., -1100.));
        g.step(Input::default());
        assert_eq!(g.drops[i], i < 2);
    }
    assert!(g.lock_lit && g.metrics.banks == 1);
    assert_eq!((g.balls[0].pips, g.metrics.strikes), (3, 4));
}
#[test]
fn test_siege_crystal_spawn_and_shatter_debuff() {
    let mut g = Game::new(5);
    g.battle.spawn(Kind::Troll, OUTPOST, 12., &g.modules);
    assert_eq!(g.battle.crystal_mask(), 1);
    let hp = g.battle.units[0].hp;
    g.balls[0].free(CRYSTALS[0], vec2(0., 100.));
    g.step(Input::default());
    assert_eq!((g.battle.crystal_mask(), g.metrics.crystals), (0, 1));
    assert_eq!(g.battle.units[0].stun, 119);
    assert!(g.battle.units[0].hp <= hp * 0.65);
}

#[test]
fn test_vertical_drop_x_mapping_and_zone_effects() {
    for (ball_x, stun) in [(65., 0), (190., 60), (330., 90)] {
        let mut game = Game::new(42);
        game.battle.quota = 0;
        let x = deployment_x(ball_x);
        let origin = vec2(ball_x, 510.);
        assert!((screen_x(ball_x) - field_x(x)).abs() < 0.001);
        game.battle.spawn(Kind::Troll, x, 10., &game.modules);
        let mut ball = Ball::new(9);
        ball.free(origin, Vec2::default());
        game.drain(ball);
        assert_eq!(game.battle.units[1].x, x);
        game.battle.units[0].stun = 29;
        for _ in 0..30 {
            game.battle.step(1, &mut game.rng);
        }
        let enemy = &game.battle.units[0];
        assert_eq!(enemy.stun, stun);
        assert_eq!(game.battle.units[1].shield > 0, stun == 0);
        if stun > 0 {
            assert!(enemy.x > x && enemy.hp < enemy.max_hp);
        }
    }
    assert_eq!(deployment_x(-200.), CAMP);
    assert_eq!(deployment_x(900.), OUTPOST);
}

#[test]
fn test_vertical_orbital_strike_alignment() {
    for (toy, hit) in [
        (POPS[0], Hit::Pop(0)),
        (RAMP, Hit::Ramp),
        (SWIVEL, Hit::SwivelFire),
    ] {
        let mut game = Game::new(42);
        let x = deployment_x(toy.x);
        game.battle.spawn(Kind::Guard, x, 10., &game.modules);
        game.battle.spawn(Kind::Guard, OUTPOST, 10., &game.modules);
        let card = game.balls[0].clone();
        game.hero(&card, CAMP, DropKind::Drain);
        game.handle(0, hit);
        assert!(game.battle.units[0].hp < game.battle.units[0].max_hp);
        assert_eq!(game.battle.units[1].hp, game.battle.units[1].max_hp);
        assert_eq!(
            game.battle.units[2].energy,
            if toy == RAMP { 15. } else { 0. }
        );
        let fx = game.effects[0];
        assert!((field_x(fx.x) - screen_x(toy.x)).abs() < 0.001);
    }
}

#[test]
fn test_elite_unit_cap_and_veteran_merge() {
    let mut g = Game::new(2);
    for _ in 0..9 {
        g.unit(Kind::Ranger, CAMP);
    }
    g.unit(Kind::Knight, CAMP);
    let hp = g.battle.units[9].max_hp;
    let atk = g.battle.units[9].atk;
    for rank in 1..=2 {
        g.unit(Kind::Knight, OUTPOST);
        let veteran = &g.battle.units[9];
        assert_eq!(
            (veteran.veteran_rank, veteran.max_hp, veteran.atk),
            (rank, hp * 1.3, atk * 1.3)
        );
        assert_eq!(g.battle.units.len(), 10);
    }
    assert_eq!(g.battle.banner, 1);
}

#[test]
fn test_articulated_anim_state_and_hit_recoil_ffi() {
    let mut g = Game::new(9);
    g.unit(Kind::Knight, CAMP);
    let mut buf = vec![];
    for expected in 0..6 {
        let u = &mut g.battle.units[0];
        u.moving = expected == 1;
        u.cooldown = if expected == 2 { 7 } else { 0 };
        u.slash = if expected == 3 { 3 } else { 0 };
        u.hit_flash = if expected == 4 { 4 } else { 0 };
        u.charge = if expected == 5 { 8 } else { 0 };
        u.veteran_rank = 1;
        g.pack(&mut buf);
        let anim = &buf[buf.len() - 18..buf.len() - 12];
        assert_eq!(anim[2], expected as f32);
        assert!((0. ..=1.).contains(&anim[3]));
        assert_eq!(anim[4] > 0., expected == 4);
        assert_eq!(anim[5], 1.);
    }
}
