use drop_forge_core::{pilot::*, *};
fn main() {
    let count = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("integer seeds"))
        .unwrap_or(128u32);
    assert!(count > 0);
    println!(
        "Strategy                 Seeds   Win %   Mean HP  Shockwaves  Observe(s)   Heroes  Manual Drops   Pod Drops  Avg Frame(ms)  Softlocks"
    );
    let mut warnings = 0;
    for (strategy, name) in [
        (Strategy::NoFlipper, "No-Flipper"),
        (Strategy::BlindSpam, "Blind-Spam"),
        (Strategy::CasualHuman, "Casual-Human"),
        (Strategy::Skilled, "Skilled-Pinball-V61"),
    ] {
        let mut total = [0.; 7];
        let mut softlocks = 0;
        let mut frames = 0u64;
        let mut duration = std::time::Duration::ZERO;
        let mut buf = Vec::new();
        for seed in 0..count {
            let mut game = Game::new(seed as u64);
            let mut pilot = Pilot::new(strategy, seed as u64);
            let mut idle_frames = 0;
            while game.frame < 36000 {
                match game.phase {
                    Phase::Upgrade => {
                        game.choose(pilot.pick(&game));
                    }
                    Phase::Battle => {
                        let input = pilot.input(&game);
                        let now = std::time::Instant::now();
                        game.step(input);
                        game.pack(&mut buf);
                        duration += now.elapsed();
                        frames += 1;
                        if game.balls.is_empty() && game.magazine.is_empty() && game.reload == 0 {
                            idle_frames += 1;
                            if idle_frames > 600 {
                                break;
                            }
                        } else {
                            idle_frames = 0;
                        }
                    }
                    _ => break,
                }
            }
            if !matches!(game.phase, Phase::Victory | Phase::Defeat) {
                softlocks += 1;
            }
            let m = game.metrics;
            for (sum, n) in total.iter_mut().zip([
                f64::from(game.phase == Phase::Victory) * 100.,
                game.battle.camp_hp as f64,
                (2 - game.battle.fuses) as f64,
                m.observe as f64 / 60.,
                m.heroes as f64,
                m.manual_drops as f64,
                m.meteors as f64,
            ]) {
                *sum += n;
            }
        }
        let [wins, hp, shock, observe, heroes, manual, pods] = total.map(|n| n / count as f64);
        println!(
            "{name:24} {count:4} {wins:6.1}% {hp:8.2} {shock:10.2} {observe:11.2} {heroes:8.2} {manual:12.2} {pods:11.2} {:14.5} {softlocks:10}",
            duration.as_secs_f64() * 1000. / frames as f64
        );
        let pass = match strategy {
            Strategy::NoFlipper => wins == 0.,
            Strategy::BlindSpam => wins <= 35.,
            Strategy::CasualHuman => (60. ..=75.).contains(&wins) && (25. ..=65.).contains(&hp),
            Strategy::Skilled => wins >= 90. && (60. ..=95.).contains(&hp),
        };
        if !pass || softlocks > 0 {
            eprintln!("[WARN] {name} outside acceptance range");
            warnings += 1;
        }
    }
    if warnings > 0 {
        std::process::exit(1)
    }
}
