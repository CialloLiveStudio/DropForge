use drop_forge_core::{pilot::*, *};
fn main() {
    let count = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("integer seeds"))
        .unwrap_or(64u32);
    assert!(count > 0);
    println!(
        "Strategy         Seeds   Win %   Mean HP  Mean Drains  Mean Ramps/Orbits  Mean Multiballs  Mean Units"
    );
    let mut warnings = 0;
    for (strategy, name) in [
        (Strategy::NoFlipper, "No-Flipper"),
        (Strategy::BlindSpam, "Blind-Spam"),
        (Strategy::Skilled, "Skilled-Pinball"),
    ] {
        let mut total = [0.; 7];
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
                        game.step(input);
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
                m.drains as f64,
                m.ramps as f64,
                m.orbits as f64,
                m.multiballs as f64,
                m.units as f64,
            ]) {
                *sum += n;
            }
        }
        let [wins, hp, drains, ramps, orbits, multi, units] = total.map(|n| n / count as f64);
        println!(
            "{name:16} {count:5} {wins:6.1}% {hp:8.2} {drains:12.2} {ramps:9.2}/{orbits:<7.2} {multi:16.2} {units:11.2}"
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
