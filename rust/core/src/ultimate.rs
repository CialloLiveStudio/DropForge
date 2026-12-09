use crate::*;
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
impl Ultimate {
    pub fn hero_kind(self) -> Kind {
        use Kind::*;
        match self {
            Self::Beam => HeroSniper,
            Self::Jaunt => HeroBerserker,
            Self::Slam => HeroDemolisher,
            Self::Frost => HeroFrost,
            Self::Dome => HeroPaladin,
            Self::Venom => HeroAlchemist,
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Zone {
    pub owner: u32,
    pub kind: Ultimate,
    pub star: u8,
    pub origin: f32,
    pub x: f32,
    pub radius: f32,
    pub left: u16,
    pub duration: u16,
    pub absorb: f32,
}
impl Battle {
    pub fn merge_target(&self, kind: Ultimate) -> Option<usize> {
        let heroes = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.star > 0 && u.hp > 0.);
        let capped = heroes.clone().count() >= 4;
        heroes
            .clone()
            .filter(|(_, u)| u.star < 3 && (capped || u.ultimate == kind))
            .min_by(|(_, a), (_, b)| {
                (a.ultimate != kind, a.star)
                    .cmp(&(b.ultimate != kind, b.star))
                    .then(a.hp.total_cmp(&b.hp))
                    .then(a.id.cmp(&b.id))
            })
            .or_else(|| {
                if capped {
                    heroes.min_by(|(_, a), (_, b)| a.energy.total_cmp(&b.energy))
                } else {
                    None
                }
            })
            .map(|(i, _)| i)
    }
    pub(crate) fn arrival_target(&self, kind: Ultimate, critical: bool) -> Option<usize> {
        if critical
            && let Some(i) = self
                .units
                .iter()
                .position(|u| u.ultimate == kind && u.star > 0 && u.hp > 0.)
        {
            return Some(i);
        }
        self.merge_target(kind)
    }
    pub(crate) fn meteor_landing(&mut self, x: f32, tier: u8, heavy: bool) {
        let screen = crate::field_x(x);
        if screen < 240. && !heavy {
            return;
        }
        let (radius, damage, stun) = if screen > 480. {
            (82., 68., 90)
        } else {
            (64., 40., 60)
        };
        let scale = if heavy { 2. } else { 1. };
        let radius = radius * scale;
        let damage = damage * scale;
        self.meteor_impact = true;
        self.blast(x, radius, damage * f32::from(tier.max(1)), 0);
        for e in self
            .units
            .iter_mut()
            .filter(|e| !e.ally && (e.x - x).abs() <= radius)
        {
            e.stun = e.stun.max(stun);
            e.x = (e.x + 18. * scale).min(OUTPOST);
        }
    }
    pub(crate) fn resolve_arrivals(&mut self) {
        let mut i = 0;
        while i < self.arrivals.len() {
            self.arrivals[i].fall -= 1;
            if self.arrivals[i].fall > 0 {
                i += 1;
                continue;
            }
            let mut arrival = self.arrivals.remove(i);
            if arrival.zone_drop {
                if crate::field_x(arrival.x) < 240. {
                    arrival.shield = 120;
                }
                self.meteor_landing(arrival.x, arrival.tier, arrival.heavy_landing);
                if arrival.drop == DropKind::Super {
                    arrival.frenzy = 300;
                }
            }
            if arrival.star == 0 {
                if self.regular_count() >= 10 {
                    if let Some(target) = self.merge_regular(arrival.kind, arrival.shield) {
                        self.merges.push((arrival.x, target));
                    }
                } else {
                    self.units.push(arrival);
                }
                continue;
            }
            let critical = arrival.critical_arrival;
            let landed = if let Some(j) = self.arrival_target(arrival.ultimate, critical) {
                let u = &mut self.units[j];
                self.merges.push((arrival.x, u.x));
                u.shield = u.shield.max(arrival.shield);
                if u.star < 3 {
                    let old = u.star;
                    u.star = (old + if critical { 2 } else { 1 }).min(3);
                    let ranks = [0., 1., 1.5, 2.15];
                    let scale = ranks[u.star as usize] / ranks[old as usize];
                    u.atk *= scale;
                    u.max_hp *= scale;
                    u.hp = u.max_hp;
                    u.ascension = 60;
                    u.overcharged = false;
                    self.star_ups += u32::from(u.star - old);
                } else {
                    u.energy = 100.;
                    u.ascension = 60;
                    u.overcharged = true;
                    self.banner = (self.banner + 1).min(20);
                    for h in self.units.iter_mut().filter(|h| h.star > 0 && h.hp > 0.) {
                        h.hp = (h.hp + h.max_hp * 0.35).min(h.max_hp);
                    }
                }
                j
            } else {
                arrival.critical_arrival = false;
                self.units.push(arrival);
                self.units.len() - 1
            };
            if critical {
                self.cast_on_landing(landed);
            }
        }
    }
    pub(crate) fn cast_on_landing(&mut self, i: usize) {
        let aim = if self.units[i].ultimate == Ultimate::Dome {
            self.clash()
        } else {
            self.densest()
        };
        let hero = &mut self.units[i];
        hero.aim = aim;
        hero.charge = 0;
        hero.energy = 0.;
        self.cast(i);
    }
    pub(crate) fn hero_step(&mut self, i: usize) -> bool {
        let u = &mut self.units[i];
        if u.frozen > 0 {
            u.frozen -= 1;
            return true;
        }
        if u.star == 0 || u.hp <= 0. || u.fall > 0 || u.stun > 0 {
            return false;
        }
        u.ascension = u.ascension.saturating_sub(1);
        if self
            .zones
            .iter()
            .any(|z| z.kind == Ultimate::Jaunt && z.owner == u.id)
        {
            return true;
        }
        if u.charge > 0 {
            u.charge -= 1;
            if u.charge == 0 {
                u.energy = 0.;
                self.cast(i);
            }
            return true;
        }
        u.energy = (u.energy + 0.12).min(100.);
        if u.energy < 100. {
            return false;
        }
        let aim = if u.ultimate == Ultimate::Dome {
            self.clash()
        } else {
            self.densest()
        };
        let u = &mut self.units[i];
        u.aim = aim;
        u.charge = 21;
        true
    }
    fn cast(&mut self, i: usize) {
        use Ultimate::*;
        let u = &self.units[i];
        let star = u.star;
        let rank = f32::from(star);
        let (radius, duration) = match u.ultimate {
            Beam => (OUTPOST - CAMP, 25),
            Jaunt => (
                if star == 3 {
                    OUTPOST - CAMP
                } else {
                    100. + rank * 35.
                },
                30,
            ),
            Slam => (60. + rank * 28., 36),
            Frost => (63. + rank * 24., 96 + 36 * u16::from(star)),
            Dome => (52. + rank * 21., 150 + 48 * u16::from(star)),
            Venom => (52. + rank * 21., 132 + 42 * u16::from(star)),
        };
        let z = Zone {
            owner: u.id,
            kind: u.ultimate,
            star,
            origin: u.x,
            x: u.aim,
            radius,
            left: duration,
            duration,
            absorb: 100. * rank,
        };
        self.casts += 1;
        for e in self
            .units
            .iter_mut()
            .filter(|e| !e.ally && (e.x - z.x).abs() <= radius)
        {
            match z.kind {
                Beam => e.hp -= 55. * rank,
                Slam => {
                    e.hp -= 46. * rank;
                    e.x = (e.x + 16. * rank).min(OUTPOST);
                    e.stun = e.stun.max(25 * star as u16);
                }
                _ => continue,
            }
            e.hit_flash = 6;
        }
        self.zones.push(z);
    }
    pub(crate) fn step_zones(&mut self) {
        use Ultimate::*;
        for z in &mut self.zones {
            let age = z.duration - z.left;
            for u in self
                .units
                .iter_mut()
                .filter(|u| u.hp > 0. && (u.x - z.x).abs() <= z.radius)
            {
                let rank = f32::from(z.star);
                match z.kind {
                    Frost if !u.ally => {
                        u.frozen = 2;
                        if z.left == 1 && z.star == 3 {
                            u.hp -= 92.;
                            u.hit_flash = 6;
                        }
                    }
                    Dome if u.ally && age.is_multiple_of(12) => {
                        u.hp = (u.hp + 2. * rank).min(u.max_hp)
                    }
                    Venom if !u.ally => {
                        u.etched = 10;
                        if age.is_multiple_of(6) {
                            u.hp -= 3. * rank;
                            u.hit_flash = 2;
                        }
                    }
                    Jaunt
                        if !u.ally && age.is_multiple_of(6) && age / 6 < 2 + u16::from(z.star) =>
                    {
                        u.hp -= 16. * rank;
                        u.hit_flash = 5;
                    }
                    _ => {}
                }
            }
            z.left -= 1;
        }
        self.zones.retain(|z| z.left > 0);
    }
}
