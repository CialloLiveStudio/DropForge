use drop_forge_core::{
    pilot::{Pilot, Strategy},
    *,
};
use godot::prelude::*;
use serde::Serialize;
use serde_json::json;
struct DropForgeExtension;
#[gdextension]
unsafe impl ExtensionLibrary for DropForgeExtension {}
#[derive(GodotClass)]
#[class(base=RefCounted,init)]
struct DropForgeBridge {
    #[init(val=Game::new(0))]
    game: Game,
    #[init(val=Pilot::new(Strategy::Skilled,0))]
    pilot: Pilot,
}
fn encode(value: impl Serialize) -> GString {
    serde_json::to_string(&value)
        .expect("finite simulation state")
        .as_str()
        .into()
}
#[godot_api]
impl DropForgeBridge {
    #[func]
    fn new_game(&mut self, seed: i64) {
        self.game = Game::new(seed as u64);
        self.pilot = Pilot::new(Strategy::Skilled, seed as u64);
    }
    #[func]
    fn set_pull(&mut self, power: f32) {
        self.game.set_pull(power);
    }
    #[func]
    fn step(&mut self, left: bool, right: bool, plunge: bool, nudge: bool, drag: f32) -> GString {
        encode(self.game.step(Input {
            left,
            right,
            plunge,
            nudge,
            drag: (drag >= 0.).then_some(drag),
        }))
    }
    #[func]
    fn replay_step(&mut self) -> GString {
        let i = self.pilot.input(&self.game);
        encode(self.game.step(i))
    }
    #[func]
    fn get_snapshot_json(&self) -> GString {
        encode(&self.game)
    }
    #[func]
    fn choose(&mut self, slot: i32) -> bool {
        self.game.choose(slot as usize)
    }
    #[func]
    fn get_table_json(&self) -> GString {
        encode(
            json!({"walls":WALLS,"slings":SLINGS,"pops":POPS,"lanes":LANES,"drops":DROPS,"lock":LOCK,"ramp":RAMP,"orbit":ORBIT,"pivots":PIVOTS,"feed":FEED,"gate":GATE}),
        )
    }
}
