use drop_forge_core::{pilot::*, *};
fn main() {
    let count = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("integer seeds"))
        .unwrap_or(128u32);
    assert!(count > 0);
    println!(
        "Strategy                 Seeds   Win %   Drains      Dashes  Interrupts   Skills  ICE Cleared   Mean HP  Shield Breaks  Boss Parts  Avg Frame(ms)  Softlocks"
    );
    let mut warnings = 0;
    for (strategy, name) in [
        (Strategy::NoFlipper, "No-Flipper"),
        (Strategy::BlindSpam, "Blind-Spam"),
        (Strategy::CasualHuman, "Casual-Human"),
        (Strategy::Skilled, "Skilled-Pinball-V50"),
    ] {
        let workers = (std::thread::available_parallelism().map_or(1, |n| n.get()) as u32)
            .min(count)
            .min(16);
        let chunks = std::thread::scope(|scope| {
            (0..workers)
                .map(|worker| scope.spawn(move || simulate(strategy, count, worker, workers)))
                .collect::<Vec<_>>()
                .into_iter()
                .map(|thread| thread.join().unwrap())
                .collect::<Vec<_>>()
        });
        let mut total = [0.; 9];
        let mut frames = 0;
        let mut duration = std::time::Duration::ZERO;
        let mut softlocks = 0;
        for (sums, time, ticks, locks) in chunks {
            for (total, sum) in total.iter_mut().zip(sums) {
                *total += sum;
            }
            frames += ticks;
            duration += time;
            softlocks += locks;
        }
        let [
            wins,
            drains,
            dashes,
            interrupts,
            skills,
            ice,
            hp,
            breaks,
            parts,
        ] = total.map(|n| n / count as f64);
        println!(
            "{name:24} {count:4} {wins:6.1}% {drains:7.2} {dashes:10.2} {interrupts:10.2} {skills:8.2} {ice:12.2} {hp:9.2} {breaks:13.2} {parts:11.2} {:14.5} {softlocks:10}",
            duration.as_secs_f64() * 1000. / frames as f64
        );
        let pass = match strategy {
            Strategy::NoFlipper => wins == 0.,
            Strategy::BlindSpam => wins <= 20.,
            Strategy::CasualHuman => (70. ..=85.).contains(&wins),
            Strategy::Skilled => wins >= 95.,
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

fn simulate(
    strategy: Strategy,
    count: u32,
    worker: u32,
    workers: u32,
) -> ([f64; 9], std::time::Duration, u64, u32) {
    let mut total = [0.; 9];
    let mut softlocks = 0;
    let mut frames = 0u64;
    let mut duration = std::time::Duration::ZERO;
    let mut buf = Vec::new();
    let mut ints = Vec::new();
    for seed in (worker..count).step_by(workers as usize) {
        let mut game = Game::new(seed as u64);
        let mut pilot = Pilot::new(strategy, seed as u64);
        let mut shield_breaks = 0;
        let mut idle_frames = 0;
        while game.frame < 36000 {
            match game.phase {
                Phase::Upgrade => {
                    if !game.choose(pilot.pick(&game)) {
                        break;
                    }
                }
                Phase::Battle => {
                    let input = pilot.input(&game);
                    let now = std::time::Instant::now();
                    shield_breaks += game
                        .step(input)
                        .iter()
                        .filter(|e| e.kind == Cue::ShieldBreak)
                        .count();
                    game.pack_round(&mut buf);
                    game.pack_enemies(&mut buf);
                    game.pack_events(&mut buf);
                    game.pack(&mut buf);
                    game.pack_cyber_state(&mut ints);
                    game.pack_cyber_field(&mut buf);
                    duration += now.elapsed();
                    frames += 1;
                    if !game.balls.iter().any(|b| !b.support) {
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
            eprintln!(
                "softlock seed {seed}, flag {}, frame {}, remaining {}, balls {:?}, enemies {:?}",
                game.wave,
                game.frame,
                game.enemies.len(),
                game.balls
                    .iter()
                    .map(|b| (b.mode, b.p, b.vel, b.timer, b.shadow))
                    .collect::<Vec<_>>(),
                game.enemies
                    .iter()
                    .map(|u| (u.kind, u.hp, u.p))
                    .collect::<Vec<_>>()
            );
            softlocks += 1;
        }
        let m = game.metrics;
        for (sum, n) in total.iter_mut().zip([
            f64::from(game.phase == Phase::Victory) * 100.,
            m.drains as f64,
            m.dashes as f64,
            m.interrupts as f64,
            m.skills as f64,
            m.ice_cleared as f64,
            game.hp as f64,
            shield_breaks as f64,
            game.enemies
                .iter()
                .filter(|e| e.kind.part() && !e.alive())
                .count() as f64,
        ]) {
            *sum += n;
        }
    }
    (total, duration, frames, softlocks)
}
