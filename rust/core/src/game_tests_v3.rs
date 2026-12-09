use super::*;
use crate::Ultimate;

fn free_ball(core: CoreType) -> Game {
    let mut g = Game::new(0);
    g.balls[0].core = core;
    g.balls[0].free(vec2(188., 345.), vec2(10., 20.));
    g
}

#[test]
fn test_four_cyber_cores_distinct_physics() {
    use CoreType::*;
    let mut g = Game::new(0);
    let mut packed = Vec::new();
    g.pack_cyber_state(&mut packed);
    let preview = packed[..4].to_vec();
    let mut ids = preview.clone();
    ids.sort();
    assert_eq!(ids, [0, 1, 2, 3]);
    for expected in preview {
        assert_eq!(g.balls[0].core as i32, expected);
        g.set_pull(0.75);
        g.step(Input::default());
        g.balls.clear();
        g.magazine.push_back(Ammo::Standard);
        g.chamber();
    }
    let launch_speed = |core| {
        let mut b = Ball::new(1);
        b.core = core;
        b.launch(0.75);
        while b.mode == Mode::Launch {
            b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut vec![]);
        }
        b.vel.len()
    };
    assert!((launch_speed(Sandevistan) / launch_speed(NanoSplit) - 1.22).abs() < 0.0001);
    let mut sandy = free_ball(Sandevistan);
    sandy.handle(0, Hit::Drop(0));
    assert_eq!((sandy.balls[0].pips, sandy.combo), (2, 2));
    sandy.pack_cyber_state(&mut packed);
    assert_eq!(packed[14 + sandy.core_queue.len() + 1 + 2], 1); // rainbow flag

    let mut nano = free_ball(NanoSplit);
    for i in 0..3 {
        nano.handle(0, Hit::Pop(i));
    }
    assert_eq!(nano.balls.len(), 3);
    assert!(
        nano.balls[1..]
            .iter()
            .all(|b| b.support && b.shadow == 1560 && b.vel.len() > 600.)
    );
    let strikes = nano.metrics.strikes;
    nano.handle(1, Hit::Drop(0));
    assert_eq!(nano.metrics.strikes, strikes + 1);
    let magazine = nano.magazine.clone();
    let combo = nano.combo;
    let micro = nano.balls.remove(1);
    nano.drain(micro);
    assert_eq!(
        (nano.metrics.drains, nano.combo, nano.magazine),
        (0, combo, magazine)
    );

    let mut ghost = free_ball(BlackwallGhost);
    ghost.balls[0].free(POPS[0] - vec2(23., 0.), vec2(550., 0.));
    for _ in 0..4 {
        ghost.step(Input::default());
    }
    assert!(ghost.balls[0].p.x > POPS[0].x && ghost.balls[0].vel.x > 500.);
    assert_eq!((ghost.metrics.bumpers, ghost.arcs.len()), (1, 1));
    let mut field = Vec::new();
    ghost.pack_cyber_field(&mut field);
    assert_eq!(
        (field[1], field[5], field[6]),
        (1., screen_x(POPS[0].x), screen_y(POPS[0].y))
    );

    let wall_speed = |core| {
        let mut b = Ball::new(1);
        b.core = core;
        b.free(vec2(395., 350.), vec2(1000., 0.));
        for _ in 0..2 {
            b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut vec![]);
        }
        assert!(b.vel.x < 0.);
        b.vel.x
    };
    assert!((wall_speed(GorillaHeavy) / wall_speed(BlackwallGhost) - 0.65).abs() < 0.001);
    assert_eq!(GorillaHeavy.mass(), 1.6);
    let mut heavy = free_ball(GorillaHeavy);
    heavy.battle.spawn(Kind::Goblin, 515., 10., &heavy.modules);
    let hp = heavy.battle.units[0].hp;
    heavy.battle.meteor_landing(410., 1, true);
    let enemy = &heavy.battle.units[0];
    assert_eq!((hp - enemy.hp, enemy.x), (80., 551.));
}

#[test]
fn test_cyberware_daemons_synergy_and_bidirectional_loop() {
    use Daemon::*;
    let mut g = free_ball(CoreType::BlackwallGhost);
    for _ in 0..5 {
        g.roll_rewards();
        assert_eq!(g.rewards.len(), 3);
        assert_eq!(
            g.rewards
                .iter()
                .filter(|r| matches!(r, Reward::Equip(d) if !g.has(*d)))
                .count(),
            2
        );
        g.apply_reward(
            *g.rewards
                .iter()
                .find(|r| matches!(r, Reward::Equip(_)))
                .unwrap(),
        );
    }
    for d in Daemon::ALL {
        g.apply_reward(Reward::Equip(d));
    }
    assert_eq!(g.daemons.count_ones(), 5);
    g.roll_rewards();
    assert!(g.rewards.iter().all(|r| matches!(r, Reward::Expand(_))));
    g.apply_reward(g.rewards[0]);
    assert_eq!(g.core_queue.len(), 5);

    let mut g = free_ball(CoreType::BlackwallGhost);
    for d in [
        ArcJump,
        ShatterSplit,
        HighVoltageCombo,
        NeuralRecycle,
        NoSafetyOverdrive,
    ] {
        g.apply_reward(Reward::Equip(d));
    }
    g.drops = [true, true, false];
    g.handle(0, Hit::Pop(0));
    g.handle(0, Hit::Pop(1));
    assert!(g.lock_lit && g.metrics.banks == 1);
    assert_eq!((g.balls[1].support, g.balls[1].shadow), (true, 1440));
    let main = g.balls[0].clone();
    g.hero(&main, CAMP, DropKind::Tactical);
    let hero = g.battle.units.iter().position(|u| u.star > 0).unwrap();
    assert_eq!(g.battle.units[hero].star, 2);
    g.handle(0, Hit::FlipperTouch);
    for i in 0..4 {
        g.handle(0, Hit::Pop(i % 3));
    }
    // ArcJump targets count as toy hits as well.
    assert_eq!(g.battle.units[hero].energy, 35. + 2. * 15.);
    assert_eq!(g.post_timer, 0);
    g.battle.spawn(Kind::Elite, CAMP, 1., &g.modules);
    g.battle.units.last_mut().unwrap().hp = 0.;
    g.balls[0].pips = 0;
    g.step(Input::default());
    assert_eq!(g.balls[0].pips, 1);

    let mut g = free_ball(CoreType::GorillaHeavy);
    for d in [IceFeedback, ShatterSplit, SandyResonance, PsychoSurge] {
        g.apply_reward(Reward::Equip(d));
    }
    g.battle.camp_hp = 65.;
    g.ice[1] = Some(IceNode::new(IceKind::RampIceLock));
    g.handle(0, Hit::Ice(IceKind::RampIceLock));
    assert_eq!(
        (g.battle.camp_hp, g.metrics.strikes, g.balls.len()),
        (71., 4, 2)
    );
    assert_eq!(g.balls[1].shadow, 1440);
    g.balls[0].pips = 5;
    g.step(Input {
        manual_drop: true,
        ..Default::default()
    });
    assert_eq!(g.frenzy_frames, 719 + 360);
    for _ in 0..29 {
        g.step(Input::default());
    }
    assert_eq!(g.battle.casts, 1);
    assert!(
        g.balls.iter().any(|b| b.support
            && b.core == CoreType::Sandevistan
            && b.shadow == 1920
            && b.p.y < 100.)
    );
}

#[test]
fn test_cyberpsychosis_push_your_luck_burn_and_overclock_deploy() {
    for pips in [4, 5] {
        let mut g = free_ball(CoreType::BlackwallGhost);
        g.balls[0].pips = pips;
        g.balls[0].free(vec2(150., 510.), Vec2::default());
        g.save = 60;
        g.step(Input::default());
        assert!(g.balls.is_empty() && g.burnout_frames > 0);
        assert_eq!(
            (
                g.metrics.heroes,
                g.battle.units.iter().filter(|u| u.ally).count()
            ),
            (0, 1)
        );
        let recruit = &g.battle.units[0];
        assert_eq!(
            (recruit.star, recruit.stun, recruit.x),
            (0, 90, deployment_x(150.))
        );
        let mut data = vec![];
        g.pack_cyber_state(&mut data);
        assert_eq!((data[5], data[7], data[9]), (0, 0, 90));
    }
    let mut g = free_ball(CoreType::BlackwallGhost);
    g.balls[0].class = Ultimate::Beam;
    g.balls[0].pips = 3;
    g.step(Input {
        manual_drop: true,
        ..Default::default()
    });
    assert_eq!(
        (g.battle.units[0].star, g.battle.units[0].ultimate),
        (1, Ultimate::Beam)
    );
    let mut b = Ball::new(4);
    b.class = Ultimate::Beam;
    b.pips = 5;
    for cast in 1..=2 {
        g.hero(&b, CAMP + 110., DropKind::Super);
        for _ in 0..30 {
            g.step(Input::default());
        }
        assert_eq!((g.battle.units[0].star, g.battle.casts), (3, cast));
        assert_eq!(g.battle.units[0].overcharged, cast == 2);
    }
    let mut g = free_ball(CoreType::BlackwallGhost);
    g.balls[0].pips = 5;
    g.balls[0].free(POD, vec2(30., 5.));
    g.step(Input::default());
    assert_eq!(
        (g.battle.units[0].star, g.battle.units[0].energy),
        (2, 100.)
    );
    assert_eq!(g.battle.units[0].x, deployment_x(POD.x));
    for _ in 0..29 {
        g.step(Input::default());
    }
    assert_eq!(
        (
            g.metrics.overclocks,
            g.battle.casts,
            g.battle.units[0].energy
        ),
        (1, 1, 0.)
    );
}

#[test]
fn test_corporate_ice_breach_and_overdrive_multiball_stacking() {
    use IceKind::*;
    let mut g = free_ball(CoreType::BlackwallGhost);
    g.wave = 2;
    g.step(Input::default());
    let mut field = vec![];
    g.pack_cyber_field(&mut field);
    let p = LogicBomb.center();
    assert_eq!(
        &field[..6],
        &[1., 0., screen_x(p.x), screen_y(p.y), 300., 1.]
    );
    g.battle.spawn(Kind::Knight, CAMP, 10., &g.modules);
    g.battle.units.last_mut().unwrap().shield = 120;
    for _ in 0..299 {
        g.tick_cyberware();
    }
    assert_eq!(g.ice[0].unwrap().frames_left, 1);
    g.tick_cyberware();
    let ally = g.battle.units.last().unwrap();
    assert!(g.ice[0].is_none() && ally.hp < ally.max_hp);
    assert_eq!(
        (ally.stun, ally.shield, g.battle.camp_hp, g.frenzy_frames),
        (90, 0, 100., 0)
    );

    g.ice[1] = Some(IceNode::new(RampIceLock));
    for hp in [1, 0] {
        g.balls[0].free(RAMP + vec2(0., 40.), vec2(0., -900.));
        for _ in 0..4 {
            g.step(Input::default());
        }
        assert_eq!(g.ice[1].map_or(0, |n| n.hp), hp);
        assert!(g.balls[0].vel.y < 0.);
    }
    assert_eq!((g.lit_lanes(), g.orbital_multiplier()), (31, 2.));
    g.spawn_support(CoreType::NanoSplit, vec2(183., 335.), vec2(160., -460.), 10);
    assert_eq!(g.orbital_multiplier(), 3.);
    assert_eq!(g.stack_frames, g.frenzy_frames);
    let at = vec2(200., 310.);
    g.battle
        .spawn(Kind::Goblin, deployment_x(at.x), 10., &g.modules);
    let hp = g.battle.units.last().unwrap().hp;
    g.strike(Impact::Pulse, at);
    assert_eq!(hp - g.battle.units.last().unwrap().hp, 42.);
    for _ in 0..3 {
        g.step(Input::default());
    }
    assert_eq!((g.orbital_multiplier(), g.stack_frames), (2., 0));

    g.ice[2] = Some(IceNode::new(EmGravityWell));
    g.balls[0].free(EmGravityWell.center() + vec2(60., 0.), Vec2::default());
    g.step(Input::default());
    assert!(g.balls[0].vel.x < 0.);
    g.balls[0].free(EmGravityWell.center(), vec2(10., 0.));
    g.step(Input::default());
    assert!(g.ice[2].is_none());
    g.ice[0] = Some(IceNode::new(LogicBomb));
    g.battle
        .spawn(Kind::Guard, deployment_x(p.x), 20., &g.modules);
    let hp = g.battle.units.last().unwrap().hp;
    g.handle(0, Hit::Ice(LogicBomb));
    let guard = g.battle.units.last().unwrap();
    assert!(guard.hp < hp && guard.armor_break > 0);
    assert_eq!(
        (g.metrics.ice_cleared, g.frenzy_frames, g.battle.camp_hp),
        (3, 720, 100.)
    );
    for _ in 0..720 {
        g.tick_cyberware();
    }
    assert_eq!(g.orbital_multiplier(), 1.);
}
