//! The enemy's buildings:
//! damage,
//! the fall,
//! and the gold inside.
/// Import the mark a fallen building leaves on the land.
/// What:
///     `Scar` is one mark of the fight,
///     such as a burn on the ground or the dead ground around a fallen building.
/// Why:
///     A building that comes down asks for its dead ground to be laid out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scar } from './scars';
/// ```
use super::scars::Scar;
/// Import everything the game's rules share.
/// What:
///     This brings the shared types of the game module into scope,
///     such as `App`,
///     `FixedUpdate`,
///     `Step`,
///     `ResMut`,
///     `MessageReader`,
///     `MessageWriter`,
///     `Hit`,
///     `Fx`,
///     `Wallet`,
///     `Goals`,
///     `Tally`,
///     `Clock` and `default`.
/// Why:
///     A building that falls pays into the `Wallet`,
/// counts for the `Goals` and the `Tally`,
///     and is shown as an `Fx`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from './mod';
/// ```
use super::*;
/// Import every number of the game under its short name.
/// What:
///     `t` is the tuning module,
///     which holds the hulls and gold of the buildings and the times of their rise and fall in one place.
/// Why:
///     The damage and the fall of a building use those numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// Import one building as the level placed it.
/// What:
///     `Site` is a building's place in the valley:
///     its kind,
///     where it stands,
///     how wide and tall it is,
///     and the ground under it.
/// Why:
///     The buildings' state is kept in the same order as the level's sites,
///     so the state and the shape are looked up side by side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Site } from '../world/buildings';
/// ```
use crate::world::buildings::Site;

/// What has become of one building.
/// What:
///     `struct Live` is the state of one building of the valley:
///     its hull,
///     the flash of a hit,
///     how far it is built,
///     how far it has fallen,
///     and the pad and fire it carries.
/// Why:
///     The level's `Site` values never change,
///     and everything the fight does to a building is kept here instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Live = {
///   hull: number;
///   flash: number;
///   built: number;
///   fall: number | undefined;
///   heat: number;
///   mine: boolean;
///   used: boolean;
///   power: number;
///   burns: Burns;
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Live {
    /// How much harm it can still take,
    /// in the same units as a weapon's harm,
    /// and endless for a pad.
    pub hull: f32,
    /// Brightness of the flash of a fresh hit,
    /// from 0 to 1,
    /// falling to 0 over a moment.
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
    /// The fire that burns on the building after a flame touched it.
    pub burns: super::blaze::Burns,
}

/// What has become of every building of the valley.
/// What:
///     `struct Sites` is a Bevy resource that holds one `Live` value per building,
///     in the order the level's sites stand in.
/// Why:
///     Every rule that hurts or reads a building reaches the whole list from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sites = { list: Live[] };
/// ```
#[derive(Resource, Default)]
pub struct Sites {
    /// One value per building,
    /// in the level's site order.
    pub list: Vec<Live>,
}
/// Starting and reading the state of the buildings.
/// What:
///     The `impl Sites` block builds the list from the level's sites
///     and answers which buildings still stand and which pads are open.
/// Why:
///     These are the questions the weapons and the game's ending ask most often.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Sites {
///   export function create(sites: Site[]): Sites;
///   export function standing(s: Sites, i: number): boolean;
///   export function closed(s: Sites): number[];
///   export function openPads(s: Sites, terrain: Terrain): number;
/// }
/// ```
impl Sites {
    /// The state of every building at the start of a game.
    /// What:
    ///     `fn new` gives each building its full hull,
    ///     makes every tower start unbuilt,
    ///     and makes every pad but the one you start from unpowered.
    ///     The first site is your own pad,
    ///     which is the only one that starts taken.
    /// Why:
    ///     A new game starts with the pad you begin on already yours,
    ///     and with the enemy's towers still to rise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newSites(sites: Site[]): Sites {
    ///   return { list: sites.map((s, i) => ({ hull: siteStats(s.kind).hull, flash: 0, built: s.kind === Turret ? 0 : 1, fall: undefined, heat: 0, mine: i === 0, used: false, power: s.kind === Pad && i !== 0 ? 0 : 1, burns: defaultBurns() })) };
    /// }
    /// ```
    pub fn new(sites: &[Site]) -> Self {
        let list = sites.iter().enumerate().map(|(i, s)| return Live { hull: t::site_stats(s.kind).hull, flash: 0.0, built: if s.kind == crate::world::buildings::Kind::Turret { 0.0 } else { 1.0 }, fall: None, heat: 0.0, mine: i == 0, used: false, power: if s.kind == crate::world::buildings::Kind::Pad && i != 0 { 0.0 } else { 1.0 }, burns: default() }).collect();
        return Sites { list }
    }
    /// Is building `i` still standing?
    /// What:
    ///     `fn standing` returns true when the building has not started to fall and is built all the way.
    /// Why:
    ///     A tower that is still rising cannot be wrecked,
    ///     and a fallen building can be hurt no more.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standing(s: Sites, i: number): boolean {
    ///   return s.list[i].fall === undefined && s.list[i].built >= 1;
    /// }
    /// ```
    pub fn standing(&self, i: usize) -> bool {
        return self.list[i].fall.is_none() && self.list[i].built >= 1.0
    }
    /// Pads that nobody can land on any more:
    /// each one takes one landing.
    /// What:
    ///     `fn closed` returns the numbers of the pads that one of your planes has already taken.
    /// Why:
    ///     The display and the menu need the list of shut pads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// closed(s: Sites): number[] {
    ///   return s.list.map((live, i) => (live.mine ? i : -1)).filter(i => i >= 0);
    /// }
    /// ```
    pub fn closed(&self) -> Vec<usize> {
        return (0..self.list.len()).filter(|&i| return self.list[i].mine).collect()
    }
    /// How many pads can still be landed on.
    /// What:
    ///     `fn open_pads` counts the pads in the level that no plane has taken yet.
    /// Why:
    ///     The top of the screen says how many pads are open,
    ///     and the game is lost when none is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openPads(s: Sites, terrain: Terrain): number {
    ///   return terrain.sites.filter((site, i) => site.kind === Pad && !s.list[i].mine).length;
    /// }
    /// ```
    pub fn open_pads(&self, terrain: &Terrain) -> usize {
        return (0..self.list.len()).filter(|&i| return terrain.sites[i].kind == crate::world::buildings::Kind::Pad && !self.list[i].mine).count()
    }
}

/// Adds the damage and the fall of buildings to the game.
/// What:
///     `fn plug` creates the `Sites` resource and adds the `harm` and `fall` systems in that order to the settle step.
/// Why:
///     The game's plugin calls every module's `plug` once,
///     and a building must be hurt before the step that starts its fall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plug(app: App): void {
///   app.initResource(Sites);
///   app.addSystems(FixedUpdate, chain(harm, fall), Step.Settle);
/// }
/// ```
pub fn plug(app: &mut App) {
    app.init_resource::<Sites>().add_systems(FixedUpdate, (harm, fall).chain().after(super::planes::come_back).in_set(Step::Settle));
}

/// Takes the hits of one step and hurts the buildings they reach,
/// paying gold for each that falls.
/// What:
///     `fn harm` is a Bevy system that reads the `Hit` messages,
///     turns blasts into damage on every building inside their radius,
///     takes hull off,
///     and starts the fall of each building whose hull runs out.
/// Why:
///     All the weapons and bombs send the same kind of hit,
///     and this is the one place that decides what a building loses and what it pays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function harm(hits: MessageReader<Hit>, sites: ResMut<Sites>, terrain: ResMut<Terrain>, wallet: ResMut<Wallet>, goals: ResMut<Goals>, tally: ResMut<Tally>, fx: MessageWriter<Fx>, scars: MessageWriter<Scar>): void
/// ```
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
        // What: `match *h` switches on the shape of the `Hit` enum,
        //       and the arm `Hit::Site { site, amount, way, lead, .. }` names the fields this case reads,
        //       with `..` standing for the fields it ignores.
        // Why:  A direct hit on a building, a flame on it and a blast around it are the three ways a building is hurt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (h.kind) {
        //   case 'Site': deal.push([h.site, h.amount, h.way, h.lead]); break;
        //   case 'Scorch': if (h.what.kind === 'Site') fire.push([h.what.site, h.amount, Vec3.Z, h.lead]); break;
        //   case 'Blast': /* hurt every building inside the radius */ break;
        // }
        // ```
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

/// Steps the fall of every fallen building,
/// the building of every tower,
/// and the light and flash of every building.
/// What:
///     `fn fall` is a Bevy system that runs once per step.
///     `clock.0` is the number of the step since the game began.
/// Why:
///     The fall and the rise are shown as slow changes of the land,
///     and changing the map costs a little work,
///     so the land is updated every other step at most.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fall(time: Res<Time>, sites: ResMut<Sites>, terrain: ResMut<Terrain>, clock: Res<Clock>): void
/// ```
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
        // What: `let Some(k) = s.fall else { continue }` takes the progress out of the `Option`,
        //       and skips the building when it has not started to fall.
        // Why:  `None` means the building still stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const k = s.fall;
        // if (k === undefined) continue;
        // ```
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
