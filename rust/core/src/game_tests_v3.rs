use super::*;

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
    assert!((launch_speed(Sandevistan) / launch_speed(NanoSplit) - 1.10).abs() < 0.0001);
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
    let charge = nano.round.charges[0];
    nano.handle(1, Hit::Drop(0));
    assert_eq!(nano.round.charges[0], charge + 1);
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
}

#[test]
fn corporate_ice_and_overdrive_stacking() {
    let mut g = free_ball(CoreType::GorillaHeavy);
    g.ice = IceKind::ALL.map(|k| Some(IceNode::new(k)));
    for _ in 0..300 {
        g.tick_cyberware();
    }
    assert_eq!(g.round.bombs, 1);
    assert!(g.battle.units[..4].iter().all(|h| h.hp == h.max_hp));
    g.handle(0, Hit::Ice(IceKind::RampIceLock));
    assert_eq!(
        (g.metrics.ice_cleared, g.frenzy_frames, g.lit_lanes()),
        (1, 720, 31)
    );
    assert!(g.ice[1].is_none());
    assert_eq!(g.orbital_multiplier(), 2.);
    g.spawn_support(CoreType::NanoSplit, TRAUMA, vec2(-120., 220.), 4);
    assert_eq!(g.orbital_multiplier(), 3.);
    g.step(Input::default());
    assert_eq!(g.orbital_multiplier(), 2.);
    for _ in 0..719 {
        g.tick_effect_timers();
    }
    assert_eq!(g.orbital_multiplier(), 1.);
    g.apply_reward(Reward::Equip(Daemon::IceFeedback));
    g.handle(0, Hit::Ice(IceKind::EmGravityWell));
    assert!(g.round.team_shield > 0.);
}
#[test]
fn daemon_rewards_are_unique_and_capped() {
    let mut g = Game::new(10);
    for _ in 0..5 {
        g.roll_rewards();
        assert_eq!(g.rewards.len(), 3);
        let next = *g
            .rewards
            .iter()
            .find(|r| matches!(r, Reward::Equip(_)))
            .unwrap();
        g.apply_reward(next);
    }
    for d in Daemon::ALL {
        g.apply_reward(Reward::Equip(d));
    }
    assert_eq!(g.daemons.count_ones(), 5);
    g.roll_rewards();
    assert!(g.rewards.iter().all(|r| matches!(r, Reward::Expand(_))));
}

#[test]
fn ice_breach_uses_table_contacts_and_heavy_hit_credit() {
    for core in [CoreType::BlackwallGhost, CoreType::GorillaHeavy] {
        let mut g = free_ball(core);
        g.ice[1] = Some(IceNode::new(IceKind::RampIceLock));
        let attempts = if core == CoreType::GorillaHeavy { 1 } else { 2 };
        for n in 0..attempts {
            g.balls[0].free(RAMP + vec2(0., 52.), vec2(0., -850.));
            for _ in 0..4 {
                g.step(Input::default());
            }
            assert_eq!(g.ice[1].is_none(), n + 1 == attempts);
        }
        assert_eq!(g.metrics.ice_cleared, 1);
        g.ice[2] = Some(IceNode::new(IceKind::EmGravityWell));
        g.balls[0].free(
            IceKind::EmGravityWell.center() + vec2(60., 0.),
            Vec2::default(),
        );
        g.step(Input::default());
        assert!(g.balls[0].vel.x < 0.);
        g.balls[0].free(IceKind::EmGravityWell.center(), vec2(10., 0.));
        g.step(Input::default());
        assert!(g.ice[2].is_none());
    }
}
