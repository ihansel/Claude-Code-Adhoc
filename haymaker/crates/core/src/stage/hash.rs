//! Whether two fights are the same fight.

use super::*;

impl World {
    /// A quick fingerprint of what can be seen of the fight. For every field there
    /// is, see [`World::digest`].
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64 ^ self.tick;
        let mut put = |v: u32| h = (h ^ v as u64).wrapping_mul(0x100_0000_01b3);
        for a in &self.actors {
            for v in [a.x, a.y, a.z, a.vx, a.vy, a.hp, a.ct, a.meter] {
                put(v.to_bits());
            }
            put(a.clip as u32);
            put(a.id);
        }
        for t in self.things.iter().chain(&self.props) {
            put(t.x.to_bits());
            put(t.y.to_bits());
        }
        put(self.cam.to_bits());
        put(self.run.works.ran.to_bits());
        put(self.run.works.slide.to_bits());
        put(self.run.sea.night + self.run.sea.ship.as_ref().map_or(0, |s| s.t * 1000 + s.n as u32));
        if let Some(t) = &self.run.tether {
            put(t.x.to_bits());
            put(t.taut.to_bits());
        }
        h
    }
}
