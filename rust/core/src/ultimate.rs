use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(u8)]
pub enum Ultimate {
    Beam,
    Jaunt,
    Slam,
    Frost,
    Dome,
    Venom,
}
