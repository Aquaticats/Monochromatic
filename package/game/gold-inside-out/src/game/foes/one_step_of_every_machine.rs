//! One step of every enemy machine and the plugin that adds the step to the game.
//!
//! What:
//!     `act` builds the field every machine reads,
//!     then for each machine in arrival order
//!     moves it,
//!     lets it pick a plane and a place,
//!     and fires its gun,
//!     beam,
//!     throw or blade;
//!     `plug` adds that step and the touching system to the fixed update.
//! Why:
//!     All machines think once per fixed step in the think set,
//!     after the view has moved and before the next step of the rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function plug(app); function act(commands, time, clock, nav, ...);
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/foes.rs` into this file:
///     every machine kind `FoeKind` and the machine `Foe`,
///     the field `Field` and mate `Mate`,
///     the drivers `drive`,
///     `sail`,
///     `hunt`,
///     `drift`,
///     `seek`,
///     the beam `shine` and the throw `throw`,
///     the helpers `perch`,
///     `turn_to`,
///     `gun_height`,
///     `foot`,
///     `f_at`,
///     `ease`,
///     `ease_angle`,
///     `around`,
///     the world resources `Clock`,
///     `Scroll`,
///     `Upgrades`,
///     `Tally`,
///     the messages `Fx`,
///     `Hit` and `Scar`,
///     the weapons `Gun`,
///     `Shot`,
///     `Sort`,
///     `bomb_spot`,
///     `hull_near`,
///     the arms `Aimed`,
///     `Gunner` and the thinking `Mark`,
///     `Moves`,
///     `Danger`,
///     and the tuning table `t`.
/// Why:
///     The one step of every machine is where all the kinds meet and choose what they do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foes from './index';
/// ```
use super::*;

/// What:
///     `plug(app)` adds the enemy's systems to the fixed update:
///     `act` followed by `touch`,
///     after the view has moved,
///     in the think step.
/// Why:
///     All machines think once per fixed step before the rules move anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plug(app: App): void;
/// ```
pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, (act, touch).chain().after(super::nav::look).in_set(Step::Think));
}

/// What:
///     `act` builds the field of one step and then moves and fires every machine in arrival order.
/// Why:
///     Every machine of a step reads the planes and mates from before any of them moved,
///     and the arrival order keeps the outcome from depending on memory layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function act(commands: Commands, time: Time, ...): void;
/// ```
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn act(
    mut commands: Commands,
    time: Res<Time>,
    (clock, nav): (Res<Clock>, Res<super::nav::Nav>),
    (scroll, up): (Res<Scroll>, Res<Upgrades>),
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    planes: Query<(Entity, &Plane, &Body), Without<Foe>>,
    shots: Query<(&Shot, &Body), (Without<Foe>, Without<Plane>)>,
    mut foes: Query<(Entity, &mut Foe, &mut Body), Without<Plane>>,
    mut tally: ResMut<Tally>,
    mut fx: MessageWriter<Fx>,
    mut hits: MessageWriter<Hit>,
    mut scars: MessageWriter<super::scars::Scar>,
) {
    let dt = time.delta_secs();
    let order = in_order(foes.iter().map(|(e, _, b)| return (e, b)));
    let mut field = Field {
        dt,
        clock: clock.0,
        nav: &nav,
        terrain: &terrain,
        sites: &sites,
        marks: think::marks(planes.iter(), &up),
        moves: Vec::new(),
        mates: order.iter().filter_map(|&e| return foes.get(e).ok()).map(|(_, f, b)| return Mate { id: b.id, kind: f.kind, at: b.pos, mark: f.mark }).collect(),
        shots: think::dangers(shots.iter(), true, Vec3::ZERO),
        bombs: Vec::new(),
        eye: Vec2::new(scroll.y, planes.iter().find(|(_, p, _)| return p.lead).map_or(20.0, |(_, _, b)| return b.pos.z)),
    };
    let mut falling: Vec<(u32, Vec3, f32)> = shots.iter().filter_map(|(s, b)| if let Sort::Bomb { blast, pull, .. } = s.sort { return Some((b.id, bomb_spot(&terrain, b.pos, s.vel, pull), blast)) } else { return None }).collect();
    falling.sort_unstable_by_key(|x| return x.0);
    field.bombs = falling.into_iter().map(|x| return (x.1, x.2)).collect();
    let coming = think::dangers(shots.iter(), false, Vec3::ZERO);
    field.moves = field.marks.iter().map(|m| return Moves::of(m, &coming, &terrain)).collect();
    for m in &mut field.marks {
        m.busy = field.mates.iter().filter(|o| return o.mark == m.id).count() as u32;
    }

    for e in order {
        let Ok((_, mut f, mut b)) = foes.get_mut(e) else { continue };
        b.prev = b.pos;
        f.flash = (f.flash - dt * 6.0).max(0.0);
        let far = b.pos.y - scroll.y;
        if !f.kind.moves() && !(-170.0..t::WAKE).contains(&far) {
            continue;
        }
        if !f.kind.flies() || far < 170.0 {
            f.age += dt;
        }
        f.cool = (f.cool - dt).max(0.0);
        let st = f.stats();
        let gun;
        match f.kind {
            FoeKind::Crystal { site } | FoeKind::Prism { site } => {
                let s = &terrain.sites[site];
                if !sites.standing(site) {
                    // The tower is falling under it.
                    fx.write(Fx::Boom { at: b.pos, size: st.size, vel: -Vec3::Z * 6.0 });
                    commands.entity(e).despawn();
                    continue;
                }
                b.pos = perch(s, f.kind) + Vec3::Z * (f.age * 1.7).sine() * 0.4;
                gun = b.pos;
                if matches!(f.kind, FoeKind::Crystal { .. }) {
                    f.yaw += dt * (0.7 + 2.0 * f.loaded());
                } else {
                    shine(&mut f, gun, &field, &planes, &mut fx, &mut hits, &mut scars, &mut tally);
                    f.yaw = (-f.aim.x).arctan2(f.aim.y);
                    continue;
                }
            }
            FoeKind::Tank => {
                drive(&mut f, &mut b, &field);
                gun = b.pos + gun_height(&f);
            }
            FoeKind::Golem => {
                drive(&mut f, &mut b, &field);
                gun = b.pos + gun_height(&f);
                throw(&mut commands, &mut f, gun, &field, &mut fx, &mut tally);
                continue;
            }
            FoeKind::Boat => {
                sail(&mut f, &mut b, &field);
                gun = b.pos + gun_height(&f);
            }
            FoeKind::Wraith | FoeKind::Scarab | FoeKind::Manta => {
                let id = b.id;
                hunt(&mut f, &mut b, id, &field, scroll.speed);
                gun = b.pos;
                if f.kind == FoeKind::Manta {
                    if f.cool <= 0.0
                        && field.on_screen(b.pos)
                        && let Some(m) = field.marks.iter().find(|m| return m.id == f.mark)
                        && (18.0..st.range).contains(&(b.pos.distance(m.at)))
                        && (b.pos.x - m.at.x).abs() < 46.0
                        && clear(&terrain, b.pos, m.at, 6.0)
                    {
                        f.cool = st.gap;
                        f.volleys += 1;
                        for k in 0..st.burst {
                            // One to each side, so they close in from two ways.
                            let side = if k == 0 { 1.0 } else { -1.0 };
                            let mut s = Foe::new(FoeKind::Seeker);
                            // It drops with the manta's own movement and then speeds up.
                            s.aim = Vec3::new(side * 0.8, -0.55, 0.2).normalize();
                            s.vel = f.vel + s.aim * t::SEEKER.speed * 0.35;
                            s.mark = f.mark;
                            s.yaw = (-s.aim.x).arctan2(s.aim.y);
                            commands.spawn((s, Body::at(b.pos + Vec3::new(side * st.size * 0.5, -2.0, -1.0))));
                            fx.write(Fx::Muzzle { at: b.pos + Vec3::X * side * 4.0, vel: f.vel, col: Vec3::new(0.5, 1.0, 0.35) });
                            tally.foe_shots += 1;
                        }
                    }
                    continue;
                }
            }
            FoeKind::Rival(kind) => {
                let id = b.id;
                hunt(&mut f, &mut b, id, &field, scroll.speed);
                let choice = field.duel(&f, kind, b.pos);
                match choice {
                    Some((m, way)) => (f.mark, f.aim) = (m.id, way),
                    None => f.aim = f.nose(),
                }
                if f.burst == 0 {
                    // With someone in front it glows for a moment before it lets go.
                    // A blade that has begun its swing goes through with it, whether you are still there or not.
                    let begun = kind.arm().arc(&Upgrades::default()).is_some() && f.charge > t::RIVAL_CHARGE * 0.4;
                    let go = (choice.is_some() || begun) && f.cool <= 0.0 && field.on_screen(b.pos);
                    f.charge = if go { f.charge + dt } else { (f.charge - dt * 2.0).max(0.0) };
                    if f.charge >= t::RIVAL_CHARGE {
                        (f.charge, f.burst) = (0.0, st.burst);
                    }
                }
                // Close to you, loaded, and no shot: it does not hang around, but breaks off for a new run.
                let close = field.marks.iter().any(|m| return m.at.distance(b.pos) < st.range * 1.3 + 12.0);
                f.stale = if f.burst > 0 || f.cool > 0.0 || f.charge > 0.0 { 0.0 } else { f.stale + dt * close as u32 as f32 };
                if f.stale > t::RIVAL_PATIENCE {
                    (f.stale, f.cool, f.side) = (0.0, t::RIVAL_BREAK, -f.side);
                }
                let fires = f.burst > 0 && f.cool <= 0.0;
                if !fires && !f.swing.on() {
                    continue;
                }
                let list: Vec<Aimed> = field.marks.iter().map(|m| return Aimed { who: m.who, at: m.at, vel: m.vel, size: t::PLANE_SIZE * 0.6, id: m.id, hull: m.hull }).collect();
                let arm = kind.arm();
                let mut g = Gunner {
                    terrain: &terrain,
                    sites: &sites,
                    list: &list,
                    at: b.pos,
                    vel: f.vel,
                    turn: f.turn(),
                    mid: f.nose(),
                    barrel: f.volleys,
                    id,
                    left: f.burst,
                    racks: 0,
                    weight: 1.0,
                    lead: false,
                    foe: true,
                    force: st.shot_damage / arm.harm(),
                    aim: Some(f.aim),
                    cone: st.cone,
                    level: [0; 3],
                    dt,
                    shots: Vec::new(),
                    hits: Vec::new(),
                    fx: Vec::new(),
                    scars: Vec::new(),
                    struck: false,
                    swing: None,
                };
                let spent = if fires {
                    tally.foe_shots += 1;
                    arm.fire(&mut g)
                } else {
                    default()
                };
                if let Some(s) = g.swing.take() {
                    f.swing = s;
                }
                if f.swing.on() {
                    f.swing.sweep(&mut g);
                }
                tally.foe_hits += g.struck as u32;
                for (s, at) in g.shots {
                    commands.spawn((s, Body::at(at)));
                }
                hits.write_batch(g.hits);
                fx.write_batch(g.fx);
                scars.write_batch(g.scars);
                if fires {
                    f.vel += spent.kick;
                    f.volleys += 1;
                    f.burst -= 1;
                    f.cool = if f.burst > 0 { spent.cool } else { st.gap };
                }
                continue;
            }
            FoeKind::Mine => {
                drift(&mut f, &mut b, &field);
                if field.marks.iter().any(|m| return m.at.distance(b.pos) < t::MINE_NEAR) {
                    fx.write(Fx::Boom { at: b.pos, size: t::MINE_BLAST * 0.75, vel: Vec3::ZERO });
                    f.hull = -1.0;
                }
                continue;
            }
            FoeKind::Seeker => {
                if seek(&mut f, &mut b, &field) {
                    fx.write(Fx::Boom { at: b.pos, size: 2.6, vel: f.vel * 0.4 });
                    if f.age < t::SEEKER_TIME {
                        tally.foe_blocked += 1;
                        scars.write(super::scars::Scar::Burn { at: b.pos, r: t::FOE_BURN.0, heat: t::FOE_BURN.1 });
                    }
                    commands.entity(e).despawn();
                }
                continue;
            }
        }
        // Guns that fire straight shots.
        let mut choice = field.aim(&f, gun, if f.kind == FoeKind::Scarab { st.burst } else { 1 });
        // On its way to a golden plane, a gun that is fixed to its nose waits a moment for it.
        let lured = |id: u32| return field.marks.iter().any(|m| return m.id == id && m.gold);
        if f.kind == FoeKind::Wraith && f.cool <= 0.0 && f.stale < t::GOLD_WAIT && lured(f.mark) && choice.as_ref().is_some_and(|c| return !c.0.gold) {
            f.stale += dt;
            choice = None;
        }
        let want = match &choice {
            Some((m, _, way)) => {
                f.mark = m.id;
                *way
            }
            None => match field.marks.iter().find(|m| return m.id == f.mark && m.gold).or_else(|| return field.near(gun)) {
                Some(m) => {
                    f.mark = m.id;
                    (m.at - gun).normalize_or(-Vec3::Y)
                }
                None => {
                    f.mark = 0;
                    continue;
                }
            },
        };
        let off;
        if f.kind == FoeKind::Wraith {
            // Its gun is fixed to its nose, which gives a little.
            (f.aim, off) = (want, if between(want, f.nose()) <= st.cone { 0.0 } else { 1.0 });
        } else {
            (f.aim, off) = turn_to(f.aim, want, (st.turn * dt).to_radians());
        }
        if f.cool > 0.0 || choice.is_none() || off > 0.03 || !field.on_screen(b.pos) {
            continue;
        }
        if f.burst == 0 {
            f.burst = st.burst;
        }
        let fan = f.kind == FoeKind::Scarab;
        let by = match f.kind {
            FoeKind::Tank => Gun::Tank,
            FoeKind::Boat => Gun::Boat,
            FoeKind::Wraith => Gun::Wraith,
            FoeKind::Scarab => Gun::Scarab,
            _ => Gun::Crystal,
        };
        let n = if fan { st.burst } else { 1 };
        for k in 0..n {
            let a = if fan { (k as f32 - (n - 1) as f32 * 0.5) * t::FAN.to_radians() } else { 0.0 };
            let dir = Quat::from_rotation_z(a) * f.aim;
            let from = gun + dir * st.size * if f.kind == (FoeKind::Wraith) || fan { 0.6 } else { 0.85 };
            commands.spawn((Shot { sort: Sort::Foe { by }, vel: dir * st.shot_speed + f.vel, damage: st.shot_damage, life: st.range * 1.25 / st.shot_speed, drop: 0.0, lead: false, foe: true }, Body::at(from)));
            fx.write(Fx::Muzzle { at: from, vel: f.vel, col: Vec3::new(1.4, 0.10, 0.06) });
            tally.foe_shots += 1;
        }
        f.burst = if fan { 0 } else { f.burst - 1 };
        f.stale = 0.0;
        f.cool = if f.burst > 0 { t::BURST_GAP } else { st.gap };
        if f.burst == 0 {
            f.volleys += 1;
        }
    }
}
