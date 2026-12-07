use drop_forge_core::{
    BuildError, DropPort, Game, ITEM_PRICE, Phase, PieceKind, Point, REROLL_PRICE, Speed, WAVES,
};
use godot::prelude::*;
use serde::Serialize;
use serde_json::json;

struct DropForgeExtension;

#[gdextension]
unsafe impl ExtensionLibrary for DropForgeExtension {}

#[derive(GodotClass)]
#[class(base=RefCounted, init)]
struct DropForgeBridge {
    #[init(val = Game::new(0))]
    game: Game,
    max_traits: u32,
}

fn encode(value: impl Serialize) -> GString {
    serde_json::to_string(&value)
        .unwrap_or_else(|_| String::from(r#"{"ok":false,"error":"Serialization"}"#))
        .as_str()
        .into()
}

fn action<T: Serialize>(result: Result<T, BuildError>) -> GString {
    match result {
        Ok(value) => encode(json!({ "ok": true, "value": value })),
        Err(error) => failure(&format!("{error:?}")),
    }
}

fn failure(error: &str) -> GString {
    encode(json!({ "ok": false, "error": error }))
}

#[godot_api]
impl DropForgeBridge {
    #[func]
    fn new_game(&mut self, seed: i64) {
        self.game = Game::new(seed as u64);
        self.max_traits = 0;
    }

    #[func]
    fn restart_game(&mut self, seed: i64) {
        self.new_game(seed);
    }

    /// Scenario setup for the deterministic showcase. Core validates and charges for placements.
    #[func]
    fn load_scenario(&mut self, seed: i64, layout_json: GString) -> GString {
        let Ok(layout) = serde_json::from_str::<Vec<(PieceKind, Point)>>(&layout_json.to_string())
        else {
            return failure("InvalidLayout");
        };
        match Game::with_layout(seed as u64, DropPort::Center, &layout) {
            Ok(game) => {
                self.game = game;
                self.max_traits = 0;
                action(Ok(()))
            }
            Err(error) => action::<()>(Err(error)),
        }
    }

    /// Advance 60 Hz playback frames. Double speed runs two core ticks per frame.
    #[func]
    fn step_ticks(&mut self, ticks: i32) -> GString {
        let mut events = Vec::new();
        for _ in 0..ticks.clamp(0, 600) {
            if self.game.phase() != Phase::Battle {
                break;
            }
            let frame = self.game.advance_frame();
            for event in &frame {
                if let drop_forge_core::Event::Hatched { traits, .. } = event {
                    self.max_traits = self.max_traits.max(traits.total());
                }
            }
            events.extend(frame);
        }
        encode(events)
    }

    #[func]
    fn get_snapshot_json(&self) -> GString {
        let game = &self.game;
        let marbles: Vec<_> = game
            .marbles()
            .iter()
            .map(|m| {
                json!({
                    "id": m.id, "at": m.at, "traits": m.traits, "stage": m.stage,
                    "scale": m.scale(), "aura": m.aura_rgb(), "trail": m.trail_strength(),
                    "spring_hits": m.spring_hits, "parent": m.parent,
                })
            })
            .collect();
        let fighters: Vec<_> = game.fighters().iter().map(|f| json!({
            "id": f.id, "x": f.x, "hp": f.hp, "max_hp": f.stats.max_hp, "side": f.side,
            "enemy": f.enemy, "traits": f.traits, "scale": f.scale, "poison": f.poison_stacks(),
        })).collect();
        encode(json!({
            "phase": game.phase(), "wave": game.wave_number(), "speed": game.speed(),
            "gold": game.gold(), "port": game.drop_port(), "shop": game.shop(),
            "item_price": ITEM_PRICE, "reroll_price": REROLL_PRICE, "pieces": game.pieces(),
            "marbles": marbles, "fighters": fighters, "projectiles": game.projectiles(),
            "enemies_remaining": game.enemies_remaining(), "camp_hp": game.camp_hp(),
            "outpost_hp": game.outpost_hp(), "outpost_max_hp": WAVES[game.wave_number()-1].outpost_hp,
            "metrics": game.metrics(), "max_traits": self.max_traits,
        }))
    }

    #[func]
    fn get_preview_json(&self) -> GString {
        encode(self.game.preview())
    }

    #[func]
    fn select_drop_port(&mut self, idx: i32) -> GString {
        let port = match idx {
            0 => DropPort::LeftCenter,
            1 => DropPort::Center,
            2 => DropPort::RightCenter,
            _ => return failure("InvalidPort"),
        };
        action(self.game.set_drop_port(port))
    }

    #[func]
    fn buy_and_place(&mut self, shop_idx: i32, x: f32, y: f32) -> GString {
        action(self.game.buy(shop_idx as usize, Point::new(x, y)))
    }

    #[func]
    fn move_piece(&mut self, piece_id: i32, x: f32, y: f32) -> GString {
        action(self.game.move_piece(piece_id as u64, Point::new(x, y)))
    }

    #[func]
    fn toggle_ramp(&mut self, piece_id: i32) -> GString {
        action(self.game.flip_ramp(piece_id as u64))
    }

    #[func]
    fn sell_piece(&mut self, piece_id: i32) -> GString {
        action(self.game.sell(piece_id as u64))
    }

    #[func]
    fn reroll_shop(&mut self) -> GString {
        action(self.game.reroll())
    }

    #[func]
    fn test_drop_one(&self) -> GString {
        action(self.game.test_drop())
    }

    #[func]
    fn start_battle(&mut self) -> GString {
        action(self.game.start_wave())
    }

    #[func]
    fn set_speed(&mut self, mult: i32) -> GString {
        self.game.set_speed(match mult {
            1 => Speed::Normal,
            2 => Speed::Double,
            _ => return failure("InvalidSpeed"),
        });
        action(Ok(()))
    }
}
