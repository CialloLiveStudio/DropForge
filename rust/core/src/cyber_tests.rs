use super::*;

#[test]
fn test_four_cyber_cores_distinct_physics() {
    let launch_speed = |core| {
        let mut b = Ball::new(1);
        b.core = core;
        b.launch(0.75);
        while b.mode == Mode::Launch {
            b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut vec![])
        }
        b.vel.len()
    };
    assert!(
        (launch_speed(CoreType::Sandevistan) / launch_speed(CoreType::NanoSplit) - 1.08).abs()
            < 0.0001
    );
    assert_eq!(CoreType::GorillaHeavy.mass(), 1.5);
    let mut g = Game::new(0);
    let preview = g.core_queue;
    for core in preview {
        assert_eq!(g.balls[0].core, core);
        g.save = 0.;
        g.shield = 99.;
        g.balls[0].free(vec2(190., 509.), vec2(0., 50.));
        g.step(Input::default());
    }
    g.balls[0].core = CoreType::NanoSplit;
    for _ in 0..3 {
        g.credit(0)
    }
    assert_eq!(g.balls.len(), 3);
    assert!(g.balls[1..].iter().all(|b| b.support && b.shadow == 1440));
    let old = g.dash_charge;
    g.balls[0].core = CoreType::Sandevistan;
    g.credit(0);
    assert!((g.dash_charge - old - 1.5 / 7.).abs() < 0.00001);
}
#[test]
fn daemon_rewards_are_unique_and_capped() {
    let mut g = Game::new(4);
    for count in 0..5 {
        g.phase = Phase::Upgrade;
        g.offer();
        let choices = &g.rewards;
        assert_eq!(choices.len(), 3);
        for (i, r) in choices.iter().enumerate() {
            assert!(!choices[..i].contains(r))
        }
        assert!(g.choose(1));
        assert_eq!(g.daemons.count_ones(), count + 1);
    }
    g.phase = Phase::Upgrade;
    g.offer();
    assert!(!g.choose(0));
}
#[test]
fn ice_breach_uses_table_contacts_and_double_charge() {
    for core in [CoreType::BlackwallGhost, CoreType::GorillaHeavy] {
        let mut g = Game::new(1);
        let k = IceKind::EmGravityWell;
        g.ice[k as usize] = Some(IceNode::new(k));
        g.balls[0].core = core;
        g.balls[0].free(ICE_PORTS[k as usize].1 + vec2(55., 0.), vec2(0., 0.));
        g.step(Input::default());
        assert!(g.balls[0].vel.x < 0.);
        g.balls[0].free(ICE_PORTS[k as usize].1 - vec2(18., 0.), vec2(980., 0.));
        g.step(Input::default());
        assert!(g.ice[k as usize].is_none() && g.frenzy > 9.98);
        let charge = g.dash_charge;
        g.credit(0);
        assert!((g.dash_charge - charge - 2. / 7.).abs() < 0.0001);
        assert_eq!(g.balls[0].id, 1);
    }
}
#[test]
fn test_no_ball_swallow_space_and_ejector_preserve_ball() {
    let mut g = Game::new(0);
    g.balls[0].free(POD, vec2(30., 0.));
    g.step(Input::default());
    assert_eq!(g.balls[0].mode, Mode::BoostEjector);
    for _ in 0..16 {
        g.step(Input {
            plunge: true,
            manual_drop: true,
            ..Default::default()
        });
    }
    assert_eq!(g.balls[0].mode, Mode::Free);
    g.step(Input::default());
    g.balls[0].free(SWIVEL, vec2(10., 0.));
    g.step(Input::default());
    assert_eq!(g.balls[0].mode, Mode::Swivel);
    g.dash_charge = 1.;
    let hold = Input {
        aim: true,
        ..Default::default()
    };
    for _ in 0..27 {
        g.step(hold);
    }
    assert_eq!(g.balls[0].mode, Mode::Free);
    assert!(g.dash_active_timer > 0.);
    assert_eq!((g.balls[0].id, g.metrics.drains), (1, 0));
}
#[test]
fn saved_drain_relaunches_current_core_and_awards_no_damage() {
    let mut g = Game::new(8);
    let core = g.core_queue;
    let hp = g.hp;
    g.balls[0].free(vec2(190., 509.), vec2(0., 50.));
    g.step(Input::default());
    assert_eq!(g.balls[0].mode, Mode::Ready);
    assert_eq!(core, g.core_queue);
    assert_eq!(hp, g.hp);
}
