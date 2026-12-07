use drop_forge_core::{pilot::*, *};
fn main() {
    let count = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("integer seeds"))
        .unwrap_or(128u32);
    assert!(count > 0);
    println!(
        "Strategy         Seeds   Win %   Mean HP  Minions   Heroes  Meteor Drops  Avg Hero Tier  Avg Frame(ms)"
    );
    let mut warnings = 0;
    for (strategy, name) in [
        (Strategy::NoFlipper, "No-Flipper"),
        (Strategy::BlindSpam, "Blind-Spam"),
        (Strategy::Skilled, "Skilled-Pinball-DropPod"),
    ] {
        let mut total = [0.; 6];
        let mut frames = 0u64;
        let mut duration = std::time::Duration::ZERO;
        let mut buf = Vec::new();
        for seed in 0..count {
            let mut game = Game::new(seed as u64);
            let mut pilot = Pilot::new(strategy, seed as u64);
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
                    }
                    _ => break,
                }
            }
            assert!(
                matches!(game.phase, Phase::Victory | Phase::Defeat),
                "unresolved seed {seed}"
            );
            let m = game.metrics;
            for (sum, n) in total.iter_mut().zip([
                f64::from(game.phase == Phase::Victory) * 100.,
                game.battle.camp_hp as f64,
                m.units as f64,
                m.heroes as f64,
                m.meteors as f64,
                m.tier_sum as f64,
            ]) {
                *sum += n;
            }
        }
        let [wins, hp, minions, heroes, meteors, tiers] = total.map(|n| n / count as f64);
        println!(
            "{name:24} {count:4} {wins:6.1}% {hp:8.2} {minions:8.2} {heroes:8.2} {meteors:9.2} {:12.2} {:14.5}",
            tiers / heroes.max(f64::EPSILON),
            duration.as_secs_f64() * 1000. / frames as f64
        );
        let pass = match strategy {
            Strategy::NoFlipper => wins == 0.,
            Strategy::BlindSpam => wins <= 35.,
            Strategy::Skilled => wins >= 85. && (35. ..=90.).contains(&hp),
        };
        if !pass {
            eprintln!("[WARN] {name} outside acceptance range");
            warnings += 1;
        }
    }
    if warnings > 0 {
        std::process::exit(1)
    }
}
