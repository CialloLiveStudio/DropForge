//! DropForge's fixed-step simulation and build-phase preview.

mod battle;
mod forge;
mod game;

pub use battle::{
    CAMP_X, EnemyKind, Fighter, OUTPOST_X, Projectile, ProjectileKind, Side, UnitStats, WAVES, Wave,
};
pub use forge::{
    BOARD_BOTTOM, DT, DropPort, DropZone, GROUND_Y, HEIGHT, Marble, MarbleStage, Piece, PieceKind,
    Point, Preview, RampTilt, TICKS_PER_SECOND, Trace, TraceTraits, Trait, Traits, WIDTH,
};
pub use game::{
    BuildError, Event, Game, ITEM_PRICE, Metrics, Phase, REROLL_PRICE, STARTING_GOLD, Speed,
};
