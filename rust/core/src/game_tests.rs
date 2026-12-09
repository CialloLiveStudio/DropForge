use super::*;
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
                    angles.push((b.vel.x).atan2(-b.vel.y).to_degrees());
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
fn test_center_drain_gap_ratio() {
    let gap = (tip(1, 0.) - tip(0, 0.)).len() - 2. * FLIP_RADIUS;
    let ratio = gap / (2. * RADIUS);
    println!("drain opening {ratio:.4} ball diameters");
    assert!(
        (2.40..=2.60).contains(&ratio),
        "clear gap {ratio} diameters"
    );
}

fn shot(core: CoreType, side: Vec2) -> Game {
    let mut g = Game::new(1);
    let e = &g.enemies[0];
    let p = e.p + side * (e.radius + RADIUS + 0.5);
    g.balls[0].core = core;
    g.balls[0].free(p, side * (-350.));
    g.tick(Input::default());
    g
}
#[test]
fn test_direct_enemy_collision_shield_and_backstab() {
    let front = shot(CoreType::NanoSplit, vec2(0., 1.));
    assert!((front.enemies[0].hp - 36.).abs() < 0.01 && front.balls[0].vel.y > 0.);
    let rear = shot(CoreType::NanoSplit, vec2(0., -1.));
    assert!(
        (rear.enemies[0].hp - 11.2).abs() < 0.01
            && rear.events.iter().any(|e| e.kind == Cue::Backstab)
    );
    let broken = shot(CoreType::GorillaHeavy, vec2(0., 1.));
    assert!(broken.enemies[0].shield_hp == 0. && broken.enemies[0].stun > 1.99);
    let ghost = shot(CoreType::BlackwallGhost, vec2(0., 1.));
    assert!(ghost.enemies[0].hp == 24. && ghost.balls[0].vel.y < 0.);
    assert!(ghost.events.iter().any(|e| e.kind == Cue::Chain));
}
#[test]
fn test_sandevistan_midair_dash_slowmo_and_redirect() {
    let mut g = Game::new(7);
    g.dash_charge = 2.;
    g.balls[0].free(vec2(240., 347.), vec2(5., 18.));
    g.enemies[1].countdown = 1.;
    let start = g.balls[0].p;
    let id = g.balls[0].id;
    let hold = Input {
        plunge: true,
        ..Default::default()
    };
    g.step(hold);
    let d = g.enemies[1].p - start;
    assert!((g.dash_aim_angle - d.y.atan2(d.x)).abs() < 0.001);
    for _ in 0..12 {
        g.step(Input {
            right: true,
            ..hold
        });
    }
    assert!(g.dash_aiming && (g.balls[0].p - start).len() < 1.);
    let a = g.dash_aim_angle;
    g.step(Input::default());
    assert!(!g.dash_aiming && g.dash_active_timer > 0.32 && g.dash_charge == 1.);
    assert_eq!(id, g.balls[0].id);
    assert!(g.balls[0].vel.unit().dot(vec2(a.cos(), a.sin())) > 0.99);
    let mut g = Game::new(0);
    g.dash_charge = 2.;
    g.step(hold);
    g.step(Input::default());
    assert_eq!(g.balls[0].mode, Mode::Launch);
    assert_eq!(g.dash_charge, 2.);
}
#[test]
fn test_spatial_squad_skills_on_playfield() {
    let mut g = Game::new(2);
    let id = g.balls[0].id;
    for i in 0..3 {
        g.hit(0, Hit::Drop(i))
    }
    assert_eq!((g.shield, g.bounces, g.drops), (25., 2, [false; 3]));
    g.balls[0].free(vec2(190., 487.), vec2(0., 410.));
    g.tick(Input::default());
    assert!(g.balls[0].vel.y < 0. && g.bounces == 1);
    for e in &mut g.enemies {
        e.countdown = 1.
    }
    for _ in 0..3 {
        g.hit(0, Hit::Spinner(250.))
    }
    assert_eq!(g.metrics.interrupts, 3);
    assert!(g.enemies.iter().all(|e| e.vulnerable == 4.));
    for _ in 0..3 {
        g.hit(0, Hit::Pop(0))
    }
    assert!(g.barrage.is_some());
    for _ in 0..45 {
        g.tick(Input::default())
    }
    assert!(g.barrage.is_none());
    g.enemies = formation(1, &mut g.rng);
    for _ in 0..3 {
        g.hit(0, Hit::Ramp)
    }
    assert_eq!(g.hitstop, 0.045);
    assert_eq!(g.balls[0].id, id);
}
#[test]
fn test_flag5_boss_multipart_destruction() {
    let mut g = Game::new(2);
    g.wave = 5;
    g.enemies = formation(5, &mut g.rng);
    for j in [2, 1] {
        let p = g.enemies[j].p;
        let hp = g.enemies[j].hp;
        g.enemies[j].damage(hp - 1.);
        g.balls[0].free(p + vec2(0., 18.), vec2(0., -440.));
        g.tick(Input::default());
        assert!(!g.enemies[j].alive());
    }
    assert!(
        g.enemies[0].alive()
            && g.enemies[0].shield_max_hp == 0.
            && g.enemies[0].attack_damage == 8.
    );
}
#[test]
fn test_enemy_countdown_interrupt_and_daemon_synergies() {
    let mut g = Game::new(1);
    g.daemons = Daemon::DashReset.bit() | Daemon::MonowireRelay.bit();
    g.enemies[0].countdown = 2.;
    g.skill(1);
    assert_eq!(g.metrics.interrupts, 1);
    assert_eq!((g.dash_charge, g.pips[2]), (1., 1));
    assert_eq!(g.enemies[0].countdown, g.enemies[0].period);
    g.enemies[0].countdown = DT;
    g.shield = 3.;
    g.tick(Input::default());
    assert_eq!((g.shield, g.hp), (0., 45.));
    g.enemies[1].countdown = DT;
    g.tick(Input::default());
    assert!(g.ice[0].is_some());
    g.daemons |= Daemon::ShatterSplit.bit();
    g.shatter(0);
    assert_eq!(g.balls.len(), 3);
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
fn spinner_decay_pairs_award_points() {
    let mut g = Game::new(1);
    g.balls[0].free(SPINNER + vec2(0., 1.), vec2(0., -1200.));
    g.step(Input::default());
    let initial = g.spinner_speed;
    for _ in 0..600 {
        g.spin();
    }
    assert!(g.spinner_speed < initial && g.metrics.spins == 10);
    assert_eq!(g.balls[0].points, 5);
}
#[test]
fn saucer_holds_192_substeps_and_restores_kicker() {
    let mut g = Game::new(1);
    g.kickback = false;

    g.balls[0].free(SAUCER, vec2(0., -130.));
    for _ in 0..48 {
        g.step(Input::default());
    }
    assert_eq!(g.balls[0].mode, Mode::Saucer);
    assert!(!g.kickback);
    g.step(Input::default());
    assert!(g.kickback && g.balls[0].vel.y < 0. && g.balls[0].vel.x < 0.);
    assert_eq!(g.balls[0].points, 3);
}
#[test]
fn kickback_consumed_on_far_left_outlane() {
    let mut g = Game::new(1);
    g.balls[0].free(vec2(32., 464.), vec2(0., 360.));
    g.step(Input::default());
    assert!(!g.kickback && g.balls[0].vel.y < 0.);
}

#[test]
fn deterministic_replay_preserves_ball_and_squad_state() {
    use crate::pilot::{Pilot, Strategy};
    let mut a = Game::new(19);
    let mut b = Game::new(19);
    let mut pilot = Pilot::new(Strategy::Skilled, 19);
    let (mut first, mut second) = (Vec::new(), Vec::new());
    for _ in 0..36000 {
        match a.phase {
            Phase::Upgrade => {
                let slot = pilot.pick(&a);
                assert!(a.choose(slot) && b.choose(slot));
            }
            Phase::Battle => {
                let input = pilot.input(&a);
                let old_id = a.balls[0].id;
                let drained = a
                    .step(input)
                    .iter()
                    .any(|e| matches!(e.kind, Cue::Drain | Cue::BallSave));
                b.step(input);
                assert_eq!(old_id != a.balls[0].id, drained);
                assert_eq!(a.balls.iter().filter(|b| !b.support).count(), 1);
                for pack in [
                    Game::pack,
                    Game::pack_round,
                    Game::pack_enemies,
                    Game::pack_events,
                    Game::pack_cyber_field,
                ] {
                    pack(&a, &mut first);
                    pack(&b, &mut second);
                    assert_eq!(first, second);
                    assert!(first.iter().all(|v| v.is_finite()));
                }
                assert_eq!((a.phase, a.daemons, a.pips), (b.phase, b.daemons, b.pips));
            }
            _ => break,
        }
    }
    assert!(matches!(a.phase, Phase::Victory | Phase::Defeat));
}

#[test]
fn barrage_shatters_each_bomb_inside_the_blast() {
    let mut game = Game::new(3);
    let target = (ICE_PORTS[0].1 + ICE_PORTS[2].1) * 0.5;
    for slot in [0, 1, 2] {
        game.ice[slot] = Some(IceNode::new(ICE_PORTS[slot].0));
    }
    game.barrage = Some((target, DT));
    game.tick(Input::default());
    assert_eq!(game.metrics.ice_cleared, 2);
    assert!(game.ice[0].is_none() && game.ice[2].is_none() && game.ice[1].is_some());
}
