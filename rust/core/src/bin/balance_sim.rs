use drop_forge_core::{
    DropPort, Game, ITEM_PRICE, Phase, PieceKind, Point, RampTilt, STARTING_GOLD, TICKS_PER_SECOND,
    Trait,
};

const SEEDS: u64 = 64;
const WAVE_TIMEOUT: u64 = 180 * TICKS_PER_SECOND as u64;
const PIECES: usize = (STARTING_GOLD / ITEM_PRICE) as usize;
type Layout = Vec<(PieceKind, Point)>;

fn engineered() -> Layout {
    use PieceKind::{Peg, Ramp, Splitter, Spring};
    use Trait::{Anvil, Blade, Bomb, Bow, Venom};
    [
        (Peg(Blade), 320, 32),
        (Splitter, 320, 64),
        (Spring, 300, 76),
        (Splitter, 356, 88),
        (Peg(Bow), 252, 32),
        (Peg(Bow), 164, 52),
        (Peg(Anvil), 300, 128),
        (Peg(Anvil), 280, 188),
        (Ramp(RampTilt::Right), 404, 140),
        (Peg(Bomb), 468, 176),
        (Peg(Bomb), 504, 204),
        (Peg(Venom), 308, 108),
    ]
    .map(|(kind, x, y)| (kind, Point::new(x as f32, y as f32)))
    .to_vec()
}

fn random_pegs(seed: u64) -> Layout {
    let mut rng = seed + 0x15f563b938fae351;
    let mut below = |n: u32| {
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((rng >> 32) as u32) % n
    };
    let pegs = [
        Trait::Anvil,
        Trait::Blade,
        Trait::Bow,
        Trait::Bomb,
        Trait::Venom,
    ];
    let mut layout: Layout = Vec::with_capacity(PIECES);
    while layout.len() < PIECES {
        let x = (48 + 4 * below(137)) as f32;
        let y = (32 + 4 * below(46)) as f32;
        if layout
            .iter()
            .any(|(_, p)| (x - p.x).powi(2) + (y - p.y).powi(2) < 16.0_f32.powi(2))
        {
            continue;
        }
        layout.push((PieceKind::Peg(pegs[below(5) as usize]), Point::new(x, y)));
    }
    layout
}

#[derive(Default)]
struct Results {
    wins: u64,
    camp_hp: f64,
    traits: u64,
    units: u64,
    zones: [u64; 3],
    ticks: u64,
    waves: u64,
    warnings: u64,
    clears: [u64; 6],
}

impl Results {
    fn run(seed_layout: impl Fn(u64) -> Layout, name: &str) -> Self {
        let mut result = Self::default();
        for seed in 0..SEEDS {
            let layout = seed_layout(seed);
            let mut game =
                Game::with_layout(seed, DropPort::Center, &layout).expect("valid strategy");
            let mut timed_out = false;
            loop {
                match game.phase() {
                    Phase::Build => game.start_wave().expect("wave starts in build phase"),
                    Phase::Victory | Phase::Defeat => break,
                    Phase::Battle => {
                        game.step();
                        if game.metrics().wave_ticks[game.wave_number() - 1] > WAVE_TIMEOUT {
                            eprintln!(
                                "[WARN] {name}, seed {seed}, wave {} timed out",
                                game.wave_number()
                            );
                            result.warnings += 1;
                            timed_out = true;
                            break;
                        }
                    }
                }
            }
            result.wins += u64::from(game.phase() == Phase::Victory);
            result.camp_hp += f64::from(game.camp_hp());
            let metrics = game.metrics();
            result.clears[metrics.waves_cleared] += 1;
            result.traits += metrics.total_traits;
            result.units += metrics.soldiers_forged;
            for (sum, count) in result.zones.iter_mut().zip(metrics.landings_by_zone) {
                *sum += count;
            }
            result.ticks += metrics.wave_ticks.iter().sum::<u64>();
            result.waves += metrics
                .wave_ticks
                .iter()
                .filter(|&&ticks| ticks > 0)
                .count() as u64;
            if !timed_out && metrics.landings_by_zone.iter().sum::<u64>() != metrics.soldiers_forged
            {
                eprintln!("[WARN] {name}, seed {seed} has inconsistent landing counts");
                result.warnings += 1;
            }
        }
        result
    }

    fn win_rate(&self) -> f64 {
        100.0 * self.wins as f64 / SEEDS as f64
    }
    fn average_camp_hp(&self) -> f64 {
        self.camp_hp / SEEDS as f64
    }

    fn print(&self, name: &str) {
        let [left, middle, right] = self
            .zones
            .map(|n| 100.0 * n as f64 / self.units.max(1) as f64);
        let zones = format!("{left:.1}/{middle:.1}/{right:.1}");
        println!(
            "{name:<23} {:>8.1} {:>10.2} {:>16.3} {zones:>28} {:>11.2} {:>10}",
            self.win_rate(),
            self.average_camp_hp(),
            self.traits as f64 / self.units.max(1) as f64,
            self.ticks as f64 / (self.waves as f64 * f64::from(TICKS_PER_SECOND)),
            self.warnings
        );
    }
}

fn main() {
    let layout = engineered();
    assert_eq!(layout.len(), PIECES);
    check_engineered_routes(&layout);
    let blank = Results::run(|_| Vec::new(), "Blank-Board");
    let random = Results::run(random_pegs, "Random-Pegs");
    let designed = Results::run(|_| layout.clone(), "Engineered-SplitLoop");
    println!("{SEEDS} seeds per strategy. Each layout is held fixed across all five waves.");
    println!(
        "{:<23} {:>8} {:>10} {:>16} {:>28} {:>11} {:>10}",
        "Strategy",
        "WinRate%",
        "AvgCampHP",
        "AvgTraitsPerUnit",
        "DropZoneDistribution L/M/R%",
        "AvgWaveSec",
        "[WARN]"
    );
    blank.print("Blank-Board");
    random.print("Random-Pegs");
    designed.print("Engineered-SplitLoop");
    println!(
        "Runs by waves cleared (0–5): blank {:?}, random {:?}, engineered {:?}",
        blank.clears, random.clears, designed.clears
    );

    let passed = blank.wins == 0
        && blank.clears[1] + blank.clears[2] == SEEDS
        && random.win_rate() <= 35.0
        && designed.win_rate() >= 85.0
        && (35.0..=90.0).contains(&designed.average_camp_hp())
        && blank.warnings + random.warnings + designed.warnings == 0;
    if !passed {
        std::process::exit(1);
    }
}

fn check_engineered_routes(layout: &[(PieceKind, Point)]) {
    use drop_forge_core::DropZone;
    let game = Game::with_layout(0, DropPort::Center, layout).expect("valid engineering layout");
    let preview = game.preview();
    assert!(preview.completed);
    assert!(preview.traces.iter().any(|trace| trace.parent.is_some()));
    let mut routes = [false; 3];
    for trace in &preview.traces {
        match DropZone::at(trace.landing.expect("completed landing").x) {
            DropZone::Left => routes[0] |= trace.traits.bow >= 2 && trace.spring_hits > 0,
            DropZone::Middle => routes[1] |= trace.traits.anvil >= 2,
            DropZone::Right => routes[2] |= trace.traits.bomb >= 2,
        }
    }
    assert_eq!(
        routes, [true; 3],
        "engineered route lost a required trait or zone"
    );
}
