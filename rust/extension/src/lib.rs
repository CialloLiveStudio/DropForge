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
    manual_pending: bool,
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
        self.manual_pending = false;
        self.game = Game::new(seed as u64);
        self.pilot = Pilot::new(Strategy::Skilled, seed as u64);
    }
    #[func]
    fn set_pull(&mut self, power: f32) {
        self.game.set_pull(power);
    }
    #[func]
    fn request_manual_drop(&mut self) {
        self.manual_pending = self.game.manual_candidate().is_some();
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
                manual_drop: std::mem::take(&mut self.manual_pending),
                drag: (drag >= 0.).then_some(drag),
            });
            for e in events {
                if let Some(i) = [
                    "Plunge",
                    "Clack",
                    "Pop",
                    "Ramp",
                    "Orbit",
                    "Barrage",
                    "Multi",
                    "Drain",
                    "Skill",
                    "Sling",
                    "Charge",
                    "Pulse",
                    "Drop",
                    "Meteor",
                    "Spinner",
                    "Kickback",
                    "Alarm",
                    "Shock",
                    "MeteorImpact",
                    "Chevron",
                    "Surge",
                    "BallReady",
                    "Defuse",
                    "Unlock",
                    "IceGlitch",
                    "Cannon",
                    "Overclock",
                    "UltImpact",
                ]
                .iter()
                .position(|&k| k == e.kind)
                {
                    cues |= 2 << i;
                }
            }
        }
        if cues != 0 {
            self.game.ammo_reload_just_triggered = cues & (2 << 21) != 0;
        }
        cues
    }
    /// Staging exhibit for the manual showcase. Use normal movement and separation
    /// to settle the four squads before starting the first flag.
    #[func]
    fn showcase_formation(&mut self) {
        let field = &mut self.game.battle;
        field.quota = 0;
        let mut rng = Rng::new(19);
        for (kind, affix) in [
            (Kind::Ranger, 16),
            (Kind::Mage, 32),
            (Kind::Vanguard, 1),
            (Kind::Knight, 2),
        ] {
            for member in 0..4 {
                let hero = member == 3;
                field.spawn(
                    if hero { Kind::Elite } else { kind },
                    CAMP + 35.,
                    1.,
                    &self.game.modules,
                );
                let unit = field.units.last_mut().unwrap();
                unit.tier = if hero { 2 } else { 0 };
                unit.traits = affix;
            }
        }
        for _ in 0..1000 {
            field.step(1, &mut rng);
        }
        field.next_flag(1);
        field.step(1, &mut rng);
    }
    #[func]
    fn showcase_scene(&mut self, scene: i32) {
        self.game.showcase_scene(scene as u8);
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
        let mut input = self.pilot.input(&self.game);
        input.manual_drop |= std::mem::take(&mut self.manual_pending);
        self.game.step(input);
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
    /// Parallel to options(): IDs 0..7 equip a daemon, 8..11 expand the core cycle.
    #[func]
    fn cyber_rewards(&self) -> PackedInt32Array {
        self.game.rewards.iter().map(|r| r.id()).collect()
    }
    #[func]
    fn options(&self) -> PackedInt32Array {
        self.game.offers.iter().map(|m| *m as i32).collect()
    }
    #[func]
    fn choose(&mut self, slot: i32) -> bool {
        self.game.choose(slot as usize)
    }
    /// Paired endpoints for the fixed rails. Separate from the stable fixture layout.
    #[func]
    fn rail_segments(&self) -> PackedVector2Array {
        WALLS
            .iter()
            .chain(INLANE_GUIDES)
            .chain(SPLITTER)
            .copied()
            .flat_map(|(a, b)| [a, b])
            .map(|p| Vector2::new(p.x, p.y))
            .collect()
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
            data.extend([p.x, p.y]);
        }
        data.extend([RADIUS, POD_MOUTH, GATE_ARM[1], GATE_ARM[2]]);
        for p in [SWIVEL, CRYSTALS[0], CRYSTALS[1]] {
            data.extend([p.x, p.y]);
        }
        data.extend(Module::ALL.map(|m| m.class() as u8 as f32));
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
