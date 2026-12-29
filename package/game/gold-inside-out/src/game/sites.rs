//! The enemy's buildings:
//! damage,
//! the fall,
//! and the gold inside.
use super::scars::Scar;
use super::*;
use crate::tuning as t;
use crate::world::buildings::Site;

#[derive(Clone, Copy, Debug)]
pub struct Live {
    pub hull: f32,
    pub flash: f32,
    /// How much of it is built,
    /// 0 to 1.
    /// Only the towers that a yard raises start from nothing.
    pub built: f32,
    /// Progress of the fall,
    /// 0 to 1.
    pub fall: Option<f32>,
    /// Embers in the ruin.
    pub heat: f32,
    /// For a pad:
    /// one of your planes landed here.
    /// No other ever can.
    pub mine: bool,
    /// For a pad:
    /// that plane has left again,
    /// and the pad is shut for good.
    pub used: bool,
    /// How brightly its lamps burn right now.
    pub power: f32,
    pub burns: super::blaze::Burns,
}

#[derive(Resource, Default)]
pub struct Sites {
    pub list: Vec<Live>,
}
impl Sites {
    pub fn new(sites: &[Site]) -> Self {
        let list = sites.iter().enumerate().map(|(i, s)| Live { hull: t::site_stats(s.kind).hull, flash: 0.0, built: if s.kind == crate::world::buildings::Kind::Turret { 0.0 } else { 1.0 }, fall: None, heat: 0.0, mine: i == 0, used: false, power: if s.kind == crate::world::buildings::Kind::Pad && i != 0 { 0.0 } else { 1.0 }, burns: default() }).collect();
        Sites { list }
    }
    pub fn standing(&self, i: usize) -> bool {
        self.list[i].fall.is_none() && self.list[i].built >= 1.0
    }
    /// Pads that nobody can land on any more:
    /// each one takes one landing.
    pub fn closed(&self) -> Vec<usize> {
        (0..self.list.len()).filter(|&i| self.list[i].mine).collect()
    }
    /// How many pads can still be landed on.
    pub fn open_pads(&self, terrain: &Terrain) -> usize {
        (0..self.list.len()).filter(|&i| terrain.sites[i].kind == crate::world::buildings::Kind::Pad && !self.list[i].mine).count()
    }
}

pub fn plug(app: &mut App) {
    app.init_resource::<Sites>().add_systems(FixedUpdate, (harm, fall).chain().after(super::planes::come_back).in_set(Step::Settle));
}

fn harm(
    mut hits: MessageReader<Hit>,
    mut sites: ResMut<Sites>,
    mut terrain: ResMut<Terrain>,
    mut wallet: ResMut<Wallet>,
    mut goals: ResMut<Goals>,
    mut tally: ResMut<Tally>,
    mut fx: MessageWriter<Fx>,
    mut scars: MessageWriter<Scar>,
) {
    let mut deal: Vec<(usize, f32, Vec3, bool)> = Vec::new();
    let mut fire: Vec<(usize, f32, Vec3, bool)> = Vec::new();
    for h in hits.read() {
        match *h {
            Hit::Site { site, amount, way, lead, .. } => deal.push((site, amount, way, lead)),
            Hit::Scorch { what: super::blaze::Lit::Site(site), amount, lead } => fire.push((site, amount, Vec3::Z, lead)),
            Hit::Blast { at, radius, amount, lead } => {
                for (i, s) in terrain.sites.iter().enumerate() {
                    // Distance from the blast to the walls.
                    let l = s.to_local(at.truncate());
                    let d = match s.kind {
                        crate::world::buildings::Kind::Wall => Vec2::new((l.x.abs() - s.r).max(0.0), (l.y.abs() - 3.0).max(0.0)).length(),
                        _ => (l.length() - s.r * 0.95).max(0.0),
                    };
                    if d < radius && at.z < s.base + s.tall + radius * 0.6 {
                        let way = (s.pos - at.truncate()).normalize_or_zero().extend(0.35);
                        deal.push((i, amount * (1.0 - 0.6 * d / radius), way, lead));
                    }
                }
            }
            _ => {}
        }
    }
    let hard = deal.len();
    for (n, (i, amount, way, lead)) in deal.into_iter().chain(fire).enumerate() {
        let live = &mut sites.list[i];
        if live.fall.is_some() || live.built < 1.0 || live.hull.is_infinite() {
            continue;
        }
        live.hull -= amount;
        if n < hard {
            live.flash = 1.0;
        }
        if live.hull > 0.0 {
            continue;
        }
        live.hull = 0.0;
        live.fall = Some(0.0);
        live.heat = 1.0;
        tally.side(lead).buildings += 1;
        let s = terrain.sites[i];
        let stats = t::site_stats(s.kind);
        wallet.gold += stats.gold;
        wallet.earned += stats.gold;
        if stats.goal {
            goals.wrecked += 1;
            if goals.wrecked == goals.needed {
                fx.write(Fx::Say("Enough is in ruins. Park every plane on a pad to win.".into()));
            }
        }
        terrain.start_fall(i);
        scars.write(Scar::Ash { site: i });
        fx.write(Fx::Collapse { site: i, way });
        if stats.gold > 0 {
            fx.write(Fx::Coins { at: s.pos.extend(s.base + s.tall * 0.5), gold: stats.gold });
        }
    }
}

fn fall(time: Res<Time>, mut sites: ResMut<Sites>, mut terrain: ResMut<Terrain>, clock: Res<Clock>) {
    let dt = time.delta_secs();
    for (i, s) in sites.list.iter_mut().enumerate() {
        s.flash = (s.flash - dt * 7.0).max(0.0);
        let want = if terrain.sites[i].kind == crate::world::buildings::Kind::Pad { (s.mine && !s.used) as u32 as f32 } else { 1.0 };
        s.power += (want - s.power).clamp(-dt * 1.6, dt * 1.6);
        if s.built > 0.0 && s.built < 1.0 {
            s.built = (s.built + dt / t::RISE_TIME).min(1.0);
            if s.built >= 1.0 || clock.0 % 3 == 0 {
                terrain.set_rise(i, s.built);
            }
        }
        let Some(k) = s.fall else { continue };
        if k < 1.0 {
            let n = (k + dt / t::FALL_TIME).min(1.0);
            s.fall = Some(n);
            // Changing the map costs a little, so every other step is enough.
            if n >= 1.0 || clock.0 % 2 == 0 {
                terrain.set_fall(i, n);
            }
        } else {
            s.heat = (s.heat - dt * 0.022).max(0.0);
        }
    }
}
