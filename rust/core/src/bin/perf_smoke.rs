use drop_forge_core::{pilot::*, *};
use std::time::{Duration, Instant};
fn main() {
    let mut elapsed = Duration::ZERO;
    let mut g = Game::new(0);
    let mut bot = Pilot::new(Strategy::CasualHuman, 0);
    let mut f = Vec::new();
    let mut ints = Vec::new();
    for i in 0..24000 {
        match g.phase {
            Phase::Upgrade => {
                g.choose(bot.pick(&g));
            }
            Phase::Victory | Phase::Defeat => g = Game::new(i),
            _ => {}
        }
        let input = bot.input(&g);
        let start = Instant::now();
        g.step(input);
        g.pack(&mut f);
        g.pack_round(&mut f);
        g.pack_enemies(&mut f);
        g.pack_cyber_state(&mut ints);
        g.pack_cyber_field(&mut f);
        g.pack_events(&mut f);
        std::hint::black_box((&g, &f, &ints));
        elapsed += start.elapsed();
    }
    let ms = elapsed.as_secs_f64() * 1000. / 24000.;
    println!("24000 frames, {ms:.6} ms/frame");
    assert!(ms < 0.5);
}
