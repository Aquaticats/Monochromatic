//! Longbow:
//! one big cannon.
//! It loads for a long time,
//! and its shell goes through everything in line.
use super::*;

pub struct Cannon;
impl Cannon {
    fn muzzle_of(turn: Quat, at: Vec3) -> Vec3 {
        at + turn * (Vec3::new(0.0, 0.97, -0.065) * t::PLANE_SIZE)
    }
    /// Everything that a shell fired this way would go through,
    /// and what that is worth:
    /// the harm that
    /// counts,
    /// times how much each thing matters.
    /// The shell loses force with each.
    fn through(l: &Look, gun: &Gun, way: Vec3, damage: f32, keep: f32) -> f32 {
        let vel = way * gun.speed + gun.own;
        let speed = vel.length();
        // How far it gets, and the walls on its way.
        let (mut far, mut last) = (0.0, usize::MAX);
        let mut met: Vec<(f32, f32, f32)> = Vec::new();
        while far < gun.range {
            far += 4.0;
            let p = gun.at + vel / speed * far;
            if p.z > l.terrain.surface(p.truncate()) {
                continue;
            }
            match l.terrain.site_at(p.truncate()) {
                Some(i) if l.sites.standing(i) && l.terrain.sites[i].kind != Built::Pad && p.z > l.terrain.sites[i].base + 1.0 => {
                    if i != last {
                        last = i;
                        met.push((far, l.sites.list[i].hull - l.sites.list[i].burns.rest(), if l.site(i) { l.wants(i) * 0.8 } else { 0.0 }));
                    }
                }
                _ => break,
            }
        }
        for f in l.foes.iter().filter(|f| !f.doomed) {
            let time = f.at.distance(gun.at) / gun.speed;
            if time * speed > far {
                continue;
            }
            // Where it will be then, and how far it can slip away until then. Only a sure hit counts.
            let st = f.kind.stats();
            let slip = 0.5 * st.speed / st.lag.max(0.1) * time * time * 0.2;
            let off = (f.at + f.vel * time - gun.at - vel * time).cross(way).length();
            if (f.at - gun.at).dot(way) > 4.0 && off + slip < f.size * 0.92 {
                met.push((time * speed, f.hull - l.coming(f.at, f.vel, f.size), value(f)));
            }
        }
        met.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut force, mut sum) = (damage, 0.0);
        for (_, hull, worth) in met {
            if hull > 0.0 {
                // To finish something counts more than to scratch it.
                sum += worth * if force >= hull { 1.0 } else { 0.62 * force / hull };
            }
            force *= keep;
        }
        sum
    }
}
impl Arm for Cannon {
    fn name(&self) -> &'static str {
        "Long gun"
    }
    fn note(&self) -> &'static str {
        "One heavy shell at a time, and it goes through everything in line"
    }
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        [("Harder core", "The shell keeps more of its force behind each thing it pierces"), ("Bigger shell", "More harm, and a harder kick"), ("Faster loading", "Less time between two shells")]
    }
    fn order(&self) -> [u8; 3] {
        [2, 1, 0]
    }
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [hard, big, fast] = g.level;
        let from = Self::muzzle_of(g.turn, g.at);
        let way = Gun { at: from, own: g.vel, speed: t::SLUG_SPEED, drop: 0.0, drag: 0.0, range: t::SLUG_RANGE, mid: g.mid, half: g.cone }.point(g.aim, g.list);
        g.shoot(from, way * t::SLUG_SPEED, Sort::Slug { keep: t::SLUG_KEEP[hard], big: big as u8, met: [0; 2] }, t::SLUG_DAMAGE[big], t::SLUG_RANGE / t::SLUG_SPEED, 0.0);
        g.fx.push(Fx::Cannon { at: from, way, vel: g.vel, big: 1.0 + big as f32 * 0.22, foe: g.foe });
        // Seven hundred kilos of gun jump back, and the plane with them.
        Spent { cool: t::SLUG_GAP[fast], shots: 1, kick: -way * t::SLUG_KICK * (1.0 + 0.12 * big as f32) / g.weight, ..default() }
    }
    fn muzzle(&self, turn: Quat, at: Vec3) -> Vec3 {
        Self::muzzle_of(turn, at)
    }
    fn harm(&self) -> f32 {
        t::SLUG_DAMAGE[0]
    }
    fn cone(&self, _: &Upgrades) -> f32 {
        t::LONGBOW.aim.0
    }
    fn sight(&self, _: &Upgrades) -> Option<(f32, f32, f32)> {
        Some((t::SLUG_SPEED, 0.0, t::SLUG_RANGE))
    }
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        (10.0, 205.0)
    }
    fn power(&self, up: &Upgrades) -> f32 {
        let [_, big, fast] = up.of(Kind::Longbow);
        t::SLUG_DAMAGE[big] / t::SLUG_GAP[fast]
    }
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        line_up(l.at, x, self.cone(l.up))
    }
    fn pick(&self, l: &Look) -> Option<Vec3> {
        // Loading takes long: think about where to point it only when it is loaded.
        if !l.p.gun_ready() {
            return None;
        }
        let [hard, big, _] = l.up.of(Kind::Longbow);
        let gun = Gun { at: Self::muzzle_of(l.p.turn(), l.at), ..l.gun(t::SLUG_SPEED, 0.0, t::SLUG_RANGE, self.cone(l.up)) };
        let mut ways: Vec<Vec3> = l.foes.iter().filter(|f| f.at.y > l.at.y + 4.0 && !f.doomed && !matches!(f.kind, FoeKind::Mine)).map(|f| gun.lead(f.at, f.vel).0).filter(|w| gun.reaches(*w)).collect();
        for i in (0..l.terrain.sites.len()).filter(|&i| (0.0..t::SLUG_RANGE).contains(&(l.terrain.sites[i].pos.y - l.at.y)) && l.site(i)) {
            ways.extend(gun.at_site(l.terrain, l.sites, i).map(|x| x.0));
        }
        let mut best = (if l.thrifty { 0.9 } else { 0.42 }, None);
        for w in ways {
            let sum = Self::through(l, &gun, w, t::SLUG_DAMAGE[big], t::SLUG_KEEP[hard]);
            if sum > best.0 {
                best = (sum, Some(w));
            }
        }
        best.1
    }
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, _: [usize; 3]) -> f32 {
        cover(at - from, t::SLUG_RANGE, size, cone)
    }
}
