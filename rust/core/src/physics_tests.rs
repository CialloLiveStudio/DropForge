use super::*;

#[test]
fn swinging_flippers_stop_1536_high_speed_multi_angle_shots() {
    let mut shots = 0;
    for i in 0..3 {
        for k in 0..512 {
            // Sweep both faces, in both swing directions, across the bat's working length.
            let lift = 0.12 + 0.70 * ((k * 47 % 509) as f32 / 509.);
            let finish = lift + if k % 4 < 2 { 0.095 } else { -0.067 };
            let pivot = PIVOTS[i];
            let axis = (tip(i, (lift + finish) * 0.5) - pivot).unit();
            let normal = axis.perp() * if k % 2 == 0 { 1. } else { -1. };
            let radius = LENGTH[i] * (0.18 + 0.65 * ((k * 29 % 503) as f32 / 503.));
            let impact = pivot + axis * radius + normal * (RADIUS + FLIP_RADIUS);
            let travel = normal * (-31. - (k % 35) as f32) + axis * ((k % 23) as f32 - 11.);
            let start = impact - travel * 0.42;
            let mut ball = Ball::new(0);
            ball.free(start, travel * (1. / DT));
            let mut a = [0.; 3];
            a[i] = lift;
            let mut b = a;
            b[i] = finish;
            let hit = flipper_contact(i, start, travel, lift, finish, RADIUS)
                .expect("missed incoming ball");
            assert!((hit.t - 0.42).abs() < 0.06 && hit.normal.dot(normal) > 0.98);
            ball.step(a, b, false, [false; 3], 0, &mut vec![]);
            let axis_end = (tip(i, finish) - pivot).unit();
            let side = axis_end.perp() * if k % 2 == 0 { 1. } else { -1. };
            let projection = (ball.p - pivot).dot(axis_end);
            if (0. ..=LENGTH[i]).contains(&projection) {
                assert!(
                    (ball.p - pivot).dot(side) >= RADIUS + FLIP_RADIUS - 0.08,
                    "penetration: bat {i} shot {k}, position {:?}",
                    ball.p
                );
            }
            shots += 1;
        }
    }
    assert_eq!(shots, 1536);
}

#[test]
fn walls_stop_high_speed_balls_and_gate_allows_only_outbound_launch() {
    for (p, vel) in [
        (vec2(140., 60.), vec2(500., -35000.)),
        (vec2(30., 250.), vec2(-28000., 800.)),
        (vec2(352., 247.), vec2(40000., 1000.)),
    ] {
        let mut b = Ball::new(1);
        b.free(p, vel);
        b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut vec![]);
        assert!(b.p.y >= 54. && b.p.x >= 23. && b.p.x <= 364.);
    }
    let mut b = Ball::new(1);
    b.launch(0.55);
    let mut hits = vec![];
    let mut crossed = false;
    while b.mode == Mode::Launch {
        let prev = b.p;
        b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
        crossed |= prev.y >= 128. && b.p.y < 128. && b.p.x > 375.;
    }
    assert!(crossed && hits == [Hit::Lane(1, true)] && b.p == LANES[1]);
    b.free(vec2(392., 110.), vec2(0., 32000.));
    b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
    assert!(b.p.y < 126. && b.vel.y < 0.);
}

#[test]
fn paths_dispatch_only_on_upward_entry_then_return_to_flippers() {
    for (mouth, mode, hit) in [
        (RAMP, Mode::Ramp, Hit::Ramp),
        (ORBIT, Mode::Orbit, Hit::Orbit),
    ] {
        let mut b = Ball::new(1);
        b.free(mouth + vec2(0., 1.), vec2(0., -600.));
        let mut hits = vec![];
        b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
        if mouth == ORBIT {
            for _ in 0..40 {
                if b.mode != Mode::Free {
                    break;
                }
                b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
            }
        }
        assert_eq!((b.mode, hits[0]), (mode, hit));
        while b.mode != Mode::Free {
            let prev = b.p;
            b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
            assert!((prev - b.p).len() < 7.);
        }
        assert!(b.vel.y > 0. && b.p.x < 105.);
    }
}

#[test]
fn bumper_debounce_is_independent_for_each_ball() {
    let mut first = Ball::new(1);
    let mut second = Ball::new(2);
    let mut hits = vec![];
    for b in [&mut first, &mut second] {
        b.free(POPS[0] + vec2(0., -21.), vec2(0., 430.));
        b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
        assert!(b.vel.y < -430.);
    }
    assert_eq!(hits, [Hit::Pop(0), Hit::Pop(0)]);
    for tick in 0..28 {
        first.free(POPS[tick % 3] + vec2(0., -21.), vec2(0., 430.));
        first.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
    }
    assert_eq!(hits.len(), 2);
    first.free(POPS[0] + vec2(0., -21.), vec2(0., 430.));
    first.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
    assert_eq!(hits.len(), 3);
}

#[test]
fn anti_stuck_impulse_after_two_seconds_and_ready_ball_is_exempt() {
    let mut b = Ball::new(1);
    let mut hits = vec![];
    for _ in 0..500 {
        b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
    }
    assert_eq!(b.p, FEED);
    b.free(vec2(195., 359.), vec2(0., 0.));
    for _ in 0..479 {
        b.vel = vec2(0., 0.);
        b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
        assert!(b.vel.len() < 5.);
    }
    b.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
    assert!(b.vel.y < -90.);
}

#[test]
fn tip_transfers_more_momentum_and_held_base_cradles_until_release() {
    let strike = |r: f32| {
        let axis = (tip(0, 0.) - PIVOTS[0]).unit();
        let mut b = Ball::new(1);
        b.free(
            PIVOTS[0] + axis * r - axis.perp() * (RADIUS + FLIP_RADIUS + 0.01),
            vec2(0., 15.),
        );
        b.step([0.; 3], [0.095, 0., 0.], false, [false; 3], 0, &mut vec![]);
        -b.vel.y
    };
    assert!(strike(62.) > strike(16.) * 2.);
    let mut b = Ball::new(1);
    let axis = (tip(0, 1.) - PIVOTS[0]).unit();
    let rest = PIVOTS[0] + axis * 16. - axis.perp() * (RADIUS + FLIP_RADIUS);
    b.free(rest, vec2(0., 32.));
    for _ in 0..180 {
        b.step([1.; 3], [1.; 3], false, [false; 3], 0, &mut vec![]);
    }
    assert!((b.p - rest).len() < 2. && b.vel.len() < 10.);
    let mut lift = [1.; 3];
    for _ in 0..36 {
        let next = lift_flippers(lift, false, false);
        b.step(lift, next, false, [false; 3], 0, &mut vec![]);
        lift = next;
    }
    assert!(b.p.y > rest.y + 5.);
}

#[test]
fn tungsten_increases_rebound_and_plunger_compression_changes_launch_speed() {
    let rebound = |heavy| {
        let mut b = Ball::new(1);
        b.free(POPS[0] + vec2(0., -21.), vec2(0., 450.));
        b.step([0.; 3], [0.; 3], false, [false; 3], heavy, &mut Vec::new());
        b.vel.len()
    };
    assert!(rebound(2) > rebound(1) && rebound(1) > rebound(0));
    let launch = |power| {
        let mut b = Ball::new(1);
        b.launch(power);
        for _ in 0..15 {
            b.guided(&mut vec![]);
        }
        b.vel.len()
    };
    assert!(launch(1.) > launch(0.2));
}

#[test]
fn elevated_wireform_bypasses_lower_hardware_and_delivers_to_left_inlane() {
    for module in 0..3 {
        let mut b = Ball::new(11);
        b.hardware[1] = module;
        b.free(RAMP + vec2(0., 21.), vec2(0., -660.));
        let mut hits = vec![];
        for _ in 0..12 {
            b.step([0.; 3], [1.; 3], false, [false; 3], 0, &mut hits);
            if b.mode == Mode::Ramp {
                break;
            }
        }
        assert_eq!(b.mode, Mode::Ramp);
        assert_eq!(hits, [Hit::Ramp]);
        hits.clear();
        for _ in 0..260 {
            b.step([0.; 3], [1.; 3], true, [false; 3], 0, &mut hits);
        }
        assert!(hits.is_empty());
        assert_eq!(b.mode, Mode::Free);
        assert!((b.p - vec2(98., 433.)).len() < 0.01 && b.vel.y > 0.);
    }
}

#[test]
fn test_return_balls_feed_flippers_not_sdtm() {
    let mut fed = 0;
    for i in 0..24 {
        let mut ball = Ball::new(i);
        ball.free(vec2(54. + i as f32 * 12., 145.), Vec2::default());
        let mut hits = Vec::new();
        for _ in 0..240 * 24 {
            hits.clear();
            ball.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
            if ball.return_contact {
                fed += 1;
                break;
            }
            if ball.p.y > 505. {
                break;
            }
        }
    }
    println!("{fed}/24 returns");
    assert!(fed >= 17);
}

#[test]
fn test_flipper_cradle_trap() {
    for (i, &pivot) in PIVOTS[..2].iter().enumerate() {
        let side = if i == 0 { 1. } else { -1. };
        let mut b = Ball::new(1);
        b.free(pivot + vec2(-39. * side, -32.), vec2(132. * side, 70.));
        let mut held = 0;
        for _ in 0..360 {
            b.step([1.; 3], [1.; 3], false, [false; 3], 0, &mut Vec::new());
            if (b.p - pivot).len() < 27. && b.vel.len() < 12. {
                held += 1;
            } else {
                held = 0;
            }
            if held >= 84 {
                break;
            }
        }
        assert!(held >= 84, "side {i} {:?}", b.p);
    }
}

#[test]
fn inner_nest_kicks_chain_then_release() {
    for id in 0..5 {
        let mut ball = Ball::new(id);
        ball.nest_armed = true;
        let center = (POPS[0] + POPS[1] + POPS[2]) * (1. / 3.);
        let normal = (center - POPS[0]).unit();
        ball.free(POPS[0] + normal * 22., normal * (-540.));
        let mut hits = Vec::new();
        for _ in 0..180 {
            ball.step([0.; 3], [0.; 3], false, [false; 3], 0, &mut hits);
            if (ball.p - center).len() > 72. {
                break;
            }
        }
        let pops = hits.iter().filter(|h| matches!(h, Hit::Pop(_))).count();
        assert!((4..=8).contains(&pops), "id {id}: {pops} {:?}", ball.p);
    }
}
