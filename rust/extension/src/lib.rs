use drop_forge_core::{
    pilot::{Pilot, Strategy},
    *,
};
use godot::prelude::*;
struct DropForgeExtension;
#[gdextension]
unsafe impl ExtensionLibrary for DropForgeExtension {}
#[derive(GodotClass)]
#[class(base=RefCounted,init)]
struct DropForgeBridge {
    #[init(val=Game::new(0))]
    game: Game,
    buffer: Vec<f32>,
    ints: Vec<i32>,
    accumulator: f64,
    aim: bool,
    aim_axis: f32,

    #[init(val=Pilot::new(Strategy::Skilled,0))]
    pilot: Pilot,
}
// One game tick contains four 240 Hz collision steps. Carry only the fractional tick.
fn render_ticks(accumulator: &mut f64, delta: f64) -> usize {
    const TICK: f64 = 1. / 60.;
    *accumulator += delta.clamp(0., 1. / 30.);
    let ticks = (((*accumulator + 1e-12) / TICK) as usize).min(2);
    *accumulator = (*accumulator - ticks as f64 * TICK).max(0.);
    ticks
}
#[godot_api]
impl DropForgeBridge {
    #[func]
    fn new_game(&mut self, seed: i64) {
        self.accumulator = 0.;
        self.aim = false;
        self.aim_axis = 0.;

        self.game = Game::new(seed as u64);
        self.pilot = Pilot::new(Strategy::Skilled, seed as u64);
    }
    #[func]
    fn set_pull(&mut self, power: f32) {
        self.game.set_pull(power);
    }
    /// Optional second aim button and signed analog steering, sampled by step().
    #[func]
    fn set_dash_input(&mut self, held: bool, axis: f32) {
        self.aim = held;
        self.aim_axis = axis.clamp(-1., 1.);
    }
    #[func]
    fn request_manual_drop(&mut self) {
        // Compatibility entry point for older cabinets.
    }
    #[func]
    fn step(
        &mut self,
        delta: f64,
        left: bool,
        right: bool,
        plunge: bool,
        nudge: bool,
        drag: f32,
    ) -> i32 {
        let mut cues = 0;
        for _ in 0..render_ticks(&mut self.accumulator, delta) {
            cues |= 1;
            let events = self.game.step(Input {
                left,
                right,
                plunge,
                nudge,
                manual_drop: false,
                aim: self.aim,
                aim_axis: self.aim_axis,
                drag: (drag >= 0.).then_some(drag),
            });
            for e in events {
                // The low bit indicates a completed tick; retain the established sound bits.
                let bit = match e.kind {
                    Cue::Plunge => 1,
                    Cue::Clack => 2,
                    Cue::Pop => 3,
                    Cue::Ramp => 4,
                    Cue::Orbit => 5,
                    Cue::Barrage => 6,
                    Cue::Drain => 8,
                    Cue::Drop => 13,
                    Cue::Cannon => 26,
                    _ => continue,
                };
                cues |= 1 << bit;
            }
        }
        cues
    }
    /// Start a deterministic first-flag preview.
    #[func]
    fn showcase_formation(&mut self) {
        self.new_game(0);
    }
    #[func]
    fn showcase_scene(&mut self, scene: i32) {
        self.new_game(scene as i64);
    }
    #[func]
    fn casual_replay(&mut self, seed: i64) {
        self.new_game(seed);
        self.pilot = Pilot::new(Strategy::CasualHuman, seed as u64);
    }
    #[func]
    fn replay_choose(&mut self) {
        self.game.choose(self.pilot.pick(&self.game));
    }
    #[func]
    fn replay_step(&mut self) {
        let input = self.pilot.input(&self.game);

        self.game.step(input);
    }
    #[func]
    fn enemies(&mut self) -> PackedFloat32Array {
        self.game.pack_enemies(&mut self.buffer);
        PackedFloat32Array::from(self.buffer.as_slice())
    }
    #[func]
    fn spatial_events(&mut self) -> PackedFloat32Array {
        self.game.pack_events(&mut self.buffer);
        PackedFloat32Array::from(self.buffer.as_slice())
    }
    #[func]
    fn round_snapshot(&mut self) -> PackedFloat32Array {
        self.game.pack_round(&mut self.buffer);
        PackedFloat32Array::from(self.buffer.as_slice())
    }
    #[func]
    fn snapshot(&mut self) -> PackedFloat32Array {
        self.game.pack(&mut self.buffer);
        PackedFloat32Array::from(self.buffer.as_slice())
    }
    #[func]
    fn cyber_state(&mut self) -> PackedInt32Array {
        self.game.pack_cyber_state(&mut self.ints);
        PackedInt32Array::from(self.ints.as_slice())
    }
    #[func]
    fn cyber_field(&mut self) -> PackedFloat32Array {
        self.game.pack_cyber_field(&mut self.buffer);
        PackedFloat32Array::from(self.buffer.as_slice())
    }
    /// Three distinct daemon IDs in selection order.
    #[func]
    fn cyber_rewards(&self) -> PackedInt32Array {
        self.game.rewards.iter().map(|r| r.id()).collect()
    }
    #[func]
    fn options(&self) -> PackedInt32Array {
        self.cyber_rewards()
    }
    #[func]
    fn choose(&mut self, slot: i32) -> bool {
        self.game.choose(slot as usize)
    }
    /// Paired endpoints for the fixed rails. Separate from the stable fixture layout.
    #[func]
    fn rail_segments(&self) -> PackedFloat32Array {
        WALLS
            .iter()
            .chain(INLANE_GUIDES)
            .chain(SPLITTER)
            .flat_map(|&(a, b)| [screen(a), screen(b)])
            .flat_map(|p| [p.x, p.y])
            .collect()
    }

    #[func]
    fn playfield_layout(&self) -> PackedFloat32Array {
        PackedFloat32Array::from(LAYOUT.as_slice())
    }
    #[func]
    fn table_geometry(&self) -> PackedFloat32Array {
        // One-time schema: seven fixtures, three bumper and three lamp centers, three targets,
        // five mission entrances, two triangles, then radius, mouth and gate angles.
        let mut data = Vec::with_capacity(58);
        for p in [POD, SAUCER, LOCK, SPINNER, HINGE, POST, RAMP]
            .into_iter()
            .chain(POPS)
            .chain(LANES)
            .chain(DROPS)
            .chain(CHEVRONS)
            .chain(SLINGS.into_iter().flatten())
        {
            let p = screen(p);
            data.extend([p.x, p.y]);
        }
        data.extend([RADIUS * 1.8, POD_MOUTH * 1.8, GATE_ARM[1], GATE_ARM[2]]);
        for p in [SWIVEL, CRYSTALS[0], CRYSTALS[1]] {
            let p = screen(p);
            data.extend([p.x, p.y]);
        }
        for p in [vec2(159., 488.), vec2(221., 488.), ORBIT, FEED]
            .into_iter()
            .chain(PIVOTS)
        {
            let p = screen(p);
            data.extend([p.x, p.y]);
        }
        PackedFloat32Array::from(data.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::render_ticks;
    #[test]
    fn stalled_render_frame_never_runs_more_than_eight_physics_substeps() {
        let mut carry = 0.;
        assert_eq!(render_ticks(&mut carry, 1. / 120.), 0);
        assert_eq!(render_ticks(&mut carry, 9.) * 4, 8);
        assert_eq!(render_ticks(&mut carry, 1. / 120.) * 4, 4);
        assert_eq!(render_ticks(&mut carry, 0.), 0);
    }
}
