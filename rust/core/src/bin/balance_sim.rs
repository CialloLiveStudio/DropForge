use drop_forge_core::{pilot::*, *};
fn main() {
    let count = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("integer seeds"))
        .unwrap_or(128u32);
    assert!(count > 0);
    println!(
        "Strategy                 Seeds   Win %   Mean HP  Orbital Hits  Crystals Broken  Bank Clears   Heroes   Hero Ults    Cores  Daemons  Overclocks  ICE Cleared  Stacks  Avg Frame(ms)  Softlocks"
    );
    let mut warnings = 0;
    for (strategy, name) in [
        (Strategy::NoFlipper, "No-Flipper"),
        (Strategy::BlindSpam, "Blind-Spam"),
        (Strategy::CasualHuman, "Casual-Human"),
        (Strategy::Skilled, "Skilled-Pinball-V30"),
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
        let mut total = [0.; 12];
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
            hp,
            strikes,
            crystals,
            banks,
            heroes,
            casts,
            cores,
            daemons,
            overclocks,
            ice,
            stacks,
        ] = total.map(|n| n / count as f64);
        println!(
            "{name:24} {count:4} {wins:6.1}% {hp:8.2} {strikes:12.2} {crystals:15.2} {banks:12.2} {heroes:8.2} {casts:11.2} {cores:8.2} {daemons:8.2} {overclocks:10.2} {ice:12.2} {stacks:7.2} {:14.5} {softlocks:10}",
            duration.as_secs_f64() * 1000. / frames as f64
        );
        let pass = match strategy {
            Strategy::NoFlipper => wins == 0.,
            Strategy::BlindSpam => wins <= 20.,
            Strategy::CasualHuman => (70. ..=85.).contains(&wins) && (45. ..=80.).contains(&hp),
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
) -> ([f64; 12], std::time::Duration, u64, u32) {
    let mut total = [0.; 12];
    let mut softlocks = 0;
    let mut frames = 0u64;
    let mut duration = std::time::Duration::ZERO;
    let mut buf = Vec::new();
    let mut ints = Vec::new();
    for seed in (worker..count).step_by(workers as usize) {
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
                    game.pack_cyber_state(&mut ints);
                    game.pack_cyber_field(&mut buf);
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
            eprintln!(
                "softlock seed {seed}, flag {}, frame {}, remaining {}, balls {:?}, enemies {:?}",
                game.wave,
                game.frame,
                game.battle.remaining,
                game.balls
                    .iter()
                    .map(|b| (b.mode, b.p, b.vel, b.timer, b.shadow))
                    .collect::<Vec<_>>(),
                game.battle
                    .units
                    .iter()
                    .filter(|u| !u.ally)
                    .map(|u| (u.kind, u.hp, u.x, u.cooldown, u.crystal))
                    .collect::<Vec<_>>()
            );
            softlocks += 1;
        }
        let m = game.metrics;
        for (sum, n) in total.iter_mut().zip([
            f64::from(game.phase == Phase::Victory) * 100.,
            game.battle.camp_hp as f64,
            m.strikes as f64,
            m.crystals as f64,
            m.banks as f64,
            m.heroes as f64,
            game.battle.casts as f64,
            m.cores as f64,
            m.daemons as f64,
            m.overclocks as f64,
            m.ice_cleared as f64,
            m.stacks as f64,
        ]) {
            *sum += n;
        }
    }
    (total, duration, frames, softlocks)
}
