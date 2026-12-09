use super::*;

use crate::pilot::{Pilot, Strategy};

#[test]
fn deterministic_replay_preserves_ball_and_squad_state() {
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
        assert_eq!(a.round.charges, b.round.charges);
    }
    assert_eq!(
        serde_json::to_vec(&a).unwrap(),
        serde_json::to_vec(&b).unwrap()
    );
    assert!(a.metrics.rounds > 0);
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

fn ticks(g: &mut Game, frames: usize) {
    for _ in 0..frames {
        g.step(Input::default());
    }
}
fn force_drain(g: &mut Game) {
    let i = g.card_ball().unwrap();
    g.balls[i].free(vec2(190., 510.), vec2(0., 50.));
    g.step(Input::default());
    assert_eq!(g.round.phase, BattlePhase::Resolution);
}

#[test]
fn test_no_ball_swallow_space_and_ejector_preserve_ball() {
    let mut g = Game::new(0);
    g.balls[0].core = CoreType::BlackwallGhost;
    g.balls[0].pips = 5;
    g.balls[0].free(POD, vec2(30., 0.));
    let input = Input {
        plunge: true,
        manual_drop: true,
        ..Default::default()
    };
    assert!(g.step(input).iter().any(|e| e.kind == "BoostEjector"));
    assert_eq!(g.round.charges[2], 2);
    assert_eq!(g.balls[0].mode, Mode::BoostEjector);
    ticks(&mut g, 14);
    assert_eq!(g.balls[0].p, POD);
    ticks(&mut g, 1);
    assert_eq!(g.balls[0].mode, Mode::Free);
    assert!(g.balls[0].vel.len() > 600.);
    assert_eq!((g.balls[0].id, g.metrics.drains), (1, 0));
    g.spawn_support(CoreType::NanoSplit, TRAUMA, vec2(0., 4.), 120);
    assert_eq!(
        (g.balls[1].radius(), g.balls[1].micro_fade()),
        (RADIUS * 0.72, 0.5)
    );
    g.balls[1].shadow = 2;
    ticks(&mut g, 1);
    assert_eq!(g.balls.len(), 1);
    assert_eq!(g.round.phase, BattlePhase::BulletTime);
    g.balls[0].free(SWIVEL, vec2(10., 0.));
    ticks(&mut g, 1);
    assert!(g.step(input).iter().any(|e| e.kind == "Cannon"));
    assert_eq!(g.round.charges[1], 2);
}

#[test]
fn test_four_hero_skill_tiers_and_vertical_x_targeting() {
    let mut g = Game::new(1);
    assert_eq!(
        g.battle.units[..4]
            .iter()
            .map(|u| u.kind)
            .collect::<Vec<_>>(),
        [
            Kind::HeroPaladin,
            Kind::HeroBerserker,
            Kind::HeroFrost,
            Kind::HeroDemolisher
        ]
    );
    g.balls[0].core = CoreType::GorillaHeavy;
    for i in 0..3 {
        g.handle(0, Hit::Drop(i));
    }
    for h in [
        Hit::SwivelFire,
        Hit::Ramp,
        Hit::Orbit,
        Hit::Boost,
        Hit::Pop(0),
        Hit::Pop(1),
    ] {
        g.handle(0, h);
    }
    assert_eq!(g.round.charges, [5, 3, 3, 1]);
    assert_eq!([0, 1, 2, 3].map(|i| g.round.tier(i)), [3, 2, 2, 1]);
    assert_eq!([239.9, 240., 480., 480.1].map(column), [0, 1, 1, 2]);
    for _ in 0..10 {
        g.handle(0, Hit::Orbit);
    }
    assert_eq!(g.round.target_x, screen_x(ORBIT.x));
    force_drain(&mut g);
    assert_eq!(g.round.target_col, 2);
    let i = g.enemy_target(g.round.target_x).unwrap();
    assert_eq!(column(field_x(g.battle.units[i].x)), 2);
    assert_eq!(g.round.charges, [5, 3, 13, 1]);
}

#[test]
fn test_sandevistan_dual_speed_and_resolution_cycle() {
    let mut g = Game::new(4);
    for frame in 0..1080 {
        g.balls[0].free(vec2(180., 330.), vec2(0., 10.));
        ticks(&mut g, 1);
        if frame == 839 {
            assert_eq!(g.round.time_scale(), 0.08);
        }
        if frame == 959 {
            assert!((g.round.time_scale() - 0.315).abs() < 0.0001);
        }
    }
    assert_eq!(g.round.time_scale(), 0.55);
    g.round.charges = [4, 5, 3, 3];
    g.battle.units[4].intent_interruptible = true;
    g.battle.units[5].intent_interruptible = false;
    force_drain(&mut g);
    assert_eq!(g.round.time_scale(), 1.);
    ticks(&mut g, 24);
    assert!(g.round.team_shield > 0. && g.battle.units[4].stun > 0 && g.battle.units[5].vulnerable);
    ticks(&mut g, 47);
    assert!(
        g.step(Input::default())
            .iter()
            .any(|e| e.kind == "UltImpact")
    );
    ticks(&mut g, 30);
    assert_eq!(g.round.afterimage_count, 3);
    ticks(&mut g, 108);
    assert_eq!(g.round.phase, BattlePhase::BulletTime);
    assert_eq!(g.round.charges, [0; 4]);
    assert_eq!(g.balls[0].mode, Mode::Ready);
    for u in &mut g.battle.units[4..] {
        u.hp = 0.;
    }
    force_drain(&mut g);
    ticks(&mut g, 209);
    assert_eq!(g.round.phase, BattlePhase::Resolution);
    ticks(&mut g, 1);
    assert_eq!((g.phase, g.rewards.len()), (Phase::Upgrade, 3));
    assert!(g.choose(0));
    assert_eq!((g.wave, g.balls[0].mode), (2, Mode::Ready));
}

#[test]
fn test_25d_lanes_separation_and_no_overlap() {
    for wave in 1..=5 {
        let mut g = Game::new(9);
        g.wave = wave;
        g.encounter();
        if wave == 5 {
            assert_eq!(
                g.battle.units[4..]
                    .iter()
                    .map(|u| column(field_x(u.x)))
                    .collect::<Vec<_>>(),
                [0, 1, 2]
            );
            assert_eq!(g.battle.units[5].kind, Kind::EnemyBoss);
        }
        force_drain(&mut g);
        for _ in 0..210 {
            ticks(&mut g, 1);
            for (i, a) in g.battle.units.iter().enumerate() {
                assert!(a.lane < 3);
                for b in g.battle.units[..i].iter().filter(|b| a.ally == b.ally) {
                    assert!(((a.x - b.x) * BRIDGE_SCALE).hypot(a.y - b.y) >= 34.);
                }
            }
        }
    }
}

#[test]
fn test_trauma_team_revive_target_flow() {
    for core in [CoreType::BlackwallGhost, CoreType::GorillaHeavy] {
        let mut g = Game::new(1);
        g.battle.units[0].hp = 0.;
        g.battle.units[2].hp = 0.;
        for u in &mut g.battle.units[4..] {
            u.intent_dmg = 0.;
        }
        force_drain(&mut g);
        ticks(&mut g, 210);
        assert_eq!(g.round.trauma_hits, 2);
        g.balls[0].core = core;
        g.balls[0].free(TRAUMA, vec2(0., 50.));
        ticks(&mut g, 1);
        if core != CoreType::GorillaHeavy {
            assert_eq!(g.round.trauma_hits, 1);
            ticks(&mut g, 1);
            assert_eq!(g.round.trauma_hits, 1);
            g.balls[0].free(vec2(190., 330.), vec2(0., 50.));
            ticks(&mut g, 1);
            g.balls[0].free(TRAUMA, vec2(0., 50.));
            ticks(&mut g, 1);
        }
        assert_eq!((g.round.trauma_hits, g.metrics.revives), (0, 2));
        for i in [0, 2] {
            let h = &g.battle.units[i];
            assert_eq!(h.hp, 0.55 * h.max_hp);
        }
        force_drain(&mut g);
        for h in &mut g.battle.units[..4] {
            h.hp = 0.;
        }
        ticks(&mut g, 1);
        assert_eq!(g.phase, Phase::Defeat);
    }
}

#[test]
fn perf_smoke() {
    let mut g = Game::new(3);
    g.wave = 4;
    g.encounter();
    let mut f = vec![];
    let mut ints = vec![];
    let mut elapsed = std::time::Duration::ZERO;
    for frame in 0..1500 {
        if frame % 60 == 0 {
            g.balls.truncate(1);
            g.balls[0].free(POPS[0] - vec2(25., 0.), vec2(500., 0.));
            for dx in [-240., 240.] {
                g.spawn_support(CoreType::NanoSplit, POPS[2], vec2(dx, -750.), 1560);
            }
        }
        let now = std::time::Instant::now();
        g.step(Input {
            left: frame % 10 < 3,
            right: frame % 9 < 4,
            ..Default::default()
        });
        g.pack(&mut f);
        g.pack_cyber_state(&mut ints);
        g.pack_cyber_field(&mut f);
        g.pack_round(&mut f);
        std::hint::black_box((&f, &ints));
        elapsed += now.elapsed();
    }
    let ms = elapsed.as_secs_f64() * 1000. / 1500.;
    println!("perf_smoke {ms:.5} ms/frame");
    assert!(ms < 0.5);
}

#[test]
fn ranged_intents_spend_shield_before_target_hp_and_cannot_damage_base() {
    let mut g = Game::new(3);
    force_drain(&mut g);
    let enemy = &mut g.battle.units[5];
    enemy.intent_kind = Intent::Ranged;
    enemy.intent_col = 0;
    enemy.intent_dmg = 40.;
    g.battle.units[4].stun = 1;
    g.round.resolution_frame = 151;
    g.round.team_shield = 32.;
    let hp = g.battle.units[1].hp;
    ticks(&mut g, 1);
    assert_eq!(g.round.team_shield, 0.);
    assert_eq!(g.battle.units[1].hp, hp - 8.);
    let mut packed = vec![];
    g.pack(&mut packed);
    assert_eq!(packed[3], 100.); // v3 base health slot stays intact.
}

#[test]
fn round_snapshot_uses_contiguous_variable_length_records() {
    let mut g = Game::new(1);
    g.wave = 5;
    g.encounter();
    g.battle.units[3].hp = 0.;
    g.round.charges = [1, 3, 7, 0];
    g.round.trauma_hits = 2;
    g.spawn_support(CoreType::NanoSplit, TRAUMA, vec2(0., 10.), 120);
    let mut out = vec![];
    g.pack_round(&mut out);
    assert_eq!(
        &out[7..13],
        &[2., screen_x(TRAUMA.x), screen_y(TRAUMA.y), 4., 3., 2.]
    );
    let heroes = &out[13..49];
    for (i, row) in heroes.as_chunks::<9>().0.iter().enumerate() {
        assert_eq!(row[2], f32::from(g.round.charges[i]));
        assert_eq!(row[3], (i == 3) as u8 as f32);
        assert_eq!(row[4], field_x(g.battle.units[i].x));
    }
    let enemies = &out[49..91];
    for (row, u) in enemies.as_chunks::<14>().0.iter().zip(&g.battle.units[4..]) {
        assert_eq!(row[1], u.kind as u8 as f32);
        assert_eq!(row[8], g.intent_damage(u));
        assert_eq!(row[10], u.intent_interruptible as u8 as f32);
    }
    assert_eq!(
        &out[95..],
        &[g.balls[1].id as f32, 1., 0.5, RADIUS * 0.72, 0., 0.]
    );
}

#[test]
fn overclock_scales_each_excess_charge() {
    fn slash(charge: u16) -> f32 {
        let mut g = Game::new(1);
        force_drain(&mut g);
        g.round.charges[1] = charge;
        g.round.resolution_frame = 71;
        let before = g.battle.units[4..].iter().map(|u| u.hp).sum::<f32>();
        ticks(&mut g, 31);
        before - g.battle.units[4..].iter().map(|u| u.hp).sum::<f32>()
    }
    assert!((slash(7) / slash(5) - 1.30).abs() < 0.0001);
}
