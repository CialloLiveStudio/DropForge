use drop_forge_core::{pilot::*, *};
fn main() {
    let count = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("integer seeds"))
        .unwrap_or(128u32);
    assert!(count > 0);
    println!(
        "Strategy         Seeds   Win %   Mean HP  Ammo Earned  Observe(s)  Spinner Spins  Wireforms  Post Saves  Heroes  Avg Frame(ms)  Softlocks"
    );
    let mut warnings = 0;
    for (strategy, name) in [
        (Strategy::NoFlipper, "No-Flipper"),
        (Strategy::BlindSpam, "Blind-Spam"),
        (Strategy::Skilled, "Skilled-Pinball-V4"),
    ] {
        let mut total = [0.; 8];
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
                m.earned as f64,
                m.observe as f64 / 60.,
                m.spins as f64,
                m.ramps as f64,
                m.post_saves as f64,
                m.heroes as f64,
            ]) {
                *sum += n;
            }
        }
        let [wins, hp, ammo, observe, spins, ramps, saves, heroes] =
            total.map(|n| n / count as f64);
        println!(
            "{name:24} {count:4} {wins:6.1}% {hp:8.2} {ammo:10.2} {observe:11.2} {spins:13.2} {ramps:10.2} {saves:11.2} {heroes:7.2} {:14.5} {softlocks:10}",
            duration.as_secs_f64() * 1000. / frames as f64
        );
        let pass = match strategy {
            Strategy::NoFlipper => wins == 0.,
            Strategy::BlindSpam => wins <= 35.,
            Strategy::Skilled => wins >= 85. && (35. ..=90.).contains(&hp),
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
