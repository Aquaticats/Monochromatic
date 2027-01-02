//! One step of every shot in the air,
//! and what it meets.
//!
//! What:
//!     `moving_the_shots.rs` holds the system `move_shots`:
//!     it moves each shot one step,
//!     follows a missile after its mark,
//!     burns what a flame washes over,
//!     bursts a bomb or a shell,
//!     and glances a bullet off or sends a shell through what it hits.
//! Why:
//!     Both sides' shots move by one system in small steps,
//!     so a fast bullet cannot pass through what it should hit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function moveShots(commands, time, terrain, sites, shots, foes, planes, tally, hits, fx, scars, lights) { /* ... */ }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/weapons.rs` holds:
///     `Shot` and `Sort` for the shot that moves,
///     `glance`,
///     `pierce` and `flame_size` for what it does on its way,
///     and `hull_near` for whether it touches a plane.
/// Why:
///     The whole system is written in terms of one `Shot` and the parts beside this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as weapons from './index';
/// ```
use super::*;

/// What:
///     `fn move_shots` moves every shot one step and decides what it meets:
///     a flame burns what it washes over and lights the ground,
///     a bomb or a shell bursts on the ground or on a plane,
///     a bullet glances off or goes through,
///     a missile follows its mark,
///     and a golem's shell bursts when its fuse runs out or a plane is near.
/// Why:
///     Shots of both sides move in small steps,
///     so a fast bullet cannot pass through what it should hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveShots(commands, time, terrain, sites, shots, foes, planes, tally, hits, fx, scars, lights) { /* ... */ }
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn move_shots(
    mut commands: Commands,
    time: Res<Time>,
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    mut shots: Query<(Entity, &mut Shot, &mut Body), (Without<Foe>, Without<Plane>)>,
    foes: Query<(Entity, &Foe, &Body), Without<Shot>>,
    planes: Query<(Entity, &Plane, &Body), Without<Shot>>,
    mut tally: ResMut<Tally>,
    mut hits: MessageWriter<Hit>,
    mut fx: MessageWriter<Fx>,
    mut scars: MessageWriter<Scar>,
    mut lights: MessageWriter<Light>,
) {
    let dt = time.delta_secs();
    let foe_list = in_order(foes.iter().map(|(e, _, b)| return (e, b)));
    let plane_list = in_order(planes.iter().filter(|(_, p, _)| return p.flying()).map(|(e, _, b)| return (e, b)));
    'shots: for e in in_order(shots.iter().map(|(e, _, b)| return (e, b))) {
        let Ok((_, mut s, mut b)) = shots.get_mut(e) else { continue };
        b.prev = b.pos;
        s.life -= dt;
        s.vel.z -= s.drop * dt;
        if let Sort::Flame { age, .. } = &mut s.sort {
            *age += dt;
            s.vel *= 1.0 - t::FLAME_DRAG * dt;
        }
        if let Sort::Bomb { pull, .. } = s.sort {
            s.vel += pull.extend(0.0) * dt;
        }
        if s.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let (enemy, own_vel) = (s.foe, s.vel);
        if let Sort::Missile { mark, by, cone, fins, top, .. } = &mut s.sort {
            // Its target, as long as whoever fired it keeps that in front.
            let from = if enemy { foe_list.iter().find_map(|&who| return foes.get(who).ok().filter(|f| return f.2.id == *by).map(|f| return (f.2.pos, f.1.nose()))) } else { plane_list.iter().find_map(|&who| return planes.get(who).ok().filter(|p| return p.2.id == *by).map(|p| return (p.2.pos, Vec3::Y))) };
            let goal = if *mark == 0 {
                None
            } else if *mark >= SITES {
                let i = (*mark - SITES) as usize;
                sites.standing(i).then(|| return (Missiles::wall(&terrain.sites[i]), Vec3::ZERO))
            } else if enemy {
                plane_list.iter().find_map(|&who| return planes.get(who).ok().filter(|p| return p.2.id == *mark).map(|p| return (p.2.pos, p.1.air.vel)))
            } else {
                foe_list.iter().find_map(|&who| return foes.get(who).ok().filter(|f| return f.2.id == *mark).map(|f| return (f.2.pos, f.1.vel)))
            };
            let held = goal.zip(from).filter(|((to, _), (at, nose))| return between(*to - *at, *nose) <= *cone + 1.0);
            let mut way = own_vel.normalize_or(Vec3::Y);
            match held {
                Some(((to, own), _)) => way = turn_to(way, chase(b.pos, own_vel, to, own), (*fins * dt).to_radians()).0,
                // Lost for good: from here on it flies straight.
                None => *mark = 0,
            }
            let speed = own_vel.length();
            s.vel = way * (speed + ((*top - speed) * 2.6).clamp(-60.0, t::MISSILE_PUSH) * dt);
        }
        let to = b.pos + s.vel * dt;
        let own = !s.foe;
        let lead = s.lead;
        if let Sort::Shell { fuse, blast } = &mut s.sort {
            // Bursts when its time is up or a plane is close enough.
            *fuse -= dt;
            let reach = *blast;
            let near = plane_list.iter().any(|&who| return planes.get(who).expect("every plane in the air came from the planes query, so it is still there").2.pos.distance(to) < reach * 0.5);
            let land = to.z <= terrain.surface(to.truncate());
            if *fuse <= 0.0 || near || land {
                let mut hit = false;
                for &who in &plane_list {
                    let d = planes.get(who).expect("every plane in the air came from the planes query, so it is still there").2.pos.distance(to);
                    if d < reach {
                        hit = true;
                        hits.write(Hit::Plane { who, amount: s.damage * (1.0 - 0.6 * d / reach), cause: Cause::Shots });
                    }
                }
                if hit {
                    tally.foe_hits += 1;
                } else if land {
                    tally.foe_blocked += 1;
                }
                if land {
                    scars.write(Scar::Crater { at: to, r: 3.0, burn: 7.0 });
                }
                fx.write(Fx::Burst { at: to, size: reach });
                commands.entity(e).despawn();
                continue;
            }
            b.pos = to;
            continue;
        }
        if let Sort::Flame { age, burn, stay, hot, .. } = s.sort {
            let old = (age / t::FLAME_LIFE).min(1.0);
            let r = flame_size(age);
            let amount = s.damage * (1.0 - (1.0 - t::FLAME_COLD) * old);
            let light = |what: Lit| return Light { what, more: t::FLAME_STICK, stay, rate: burn, lead };
            let n = ((to - b.pos).length() / 2.0).ceil().max(1.0) as i32;
            let mut ends: Option<(Vec3, Vec3)> = None;
            for k in 1..=n {
                let p = b.prev.lerp(to, k as f32 / n as f32);
                if own {
                    let hit = foe_list.iter().map(|&who| return (who, foes.get(who).expect("every enemy came from the foes query, so it is still there"))).find(|(_, (_, f, fb))| return fb.pos.distance(p) < f.stats().size * f.stats().hit + r * 0.6);
                    if let Some((who, (_, f, _))) = hit {
                        tally.side(lead).hits += 1;
                        hits.write(Hit::Scorch { what: Lit::Foe(who), amount, lead });
                        lights.write(light(Lit::Foe(who)));
                        ends = Some((p, f.vel + s.vel * 0.1));
                        break;
                    }
                } else if let Some(&who) = plane_list.iter().find(|&&who| return planes.get(who).is_ok_and(|(_, pl, pb)| return hull_near(pl, pb.pos, p) || pb.pos.distance(p) < t::PLANE_SIZE * 0.45 + r * 0.6)) {
                    tally.foe_hits += 1;
                    hits.write(Hit::Scorch { what: Lit::Plane(who), amount, lead: false });
                    lights.write(light(Lit::Plane(who)));
                    ends = Some((p, planes.get(who).expect("every plane in the air came from the planes query, so it is still there").1.air.vel));
                    break;
                }
                let ground = terrain.surface(p.truncate());
                if p.z - r * 0.6 > ground {
                    continue;
                }
                if let Some(site) = terrain.site_at(p.truncate()).filter(|&i| return sites.standing(i) && terrain.sites[i].kind != Built::Pad) {
                    if own {
                        tally.side(lead).hits += 1;
                        hits.write(Hit::Scorch { what: Lit::Site(site), amount, lead });
                        lights.write(light(Lit::Site(site)));
                    }
                    ends = Some((p, Vec3::new(s.vel.x * 0.1, 0.0, 9.0)));
                    break;
                }
                // It washes over the ground, and stays where it comes down. Water puts it out.
                let down = p.z <= ground;
                if ground > WATER {
                    let more = t::FLAME_LIGHTS * if down { 1.5 } else { (to - b.prev).length() / n as f32 / super::blaze::CELL };
                    lights.write(Light { more, ..light(Lit::Ground(p.truncate())) });
                }
                if down {
                    ends = Some((p.with_z(ground), if ground > WATER { s.vel.with_z(0.0) * 0.12 } else { Vec3::Z * 12.0 }));
                    break;
                }
            }
            if let Some((at, vel)) = ends {
                fx.write(Fx::Lick { at, vel, size: r, hot });
                commands.entity(e).despawn();
            } else {
                b.pos = to;
            }
            continue;
        }
        // Small steps, so fast shots cannot pass through anything.
        let n = ((to - b.pos).length() / 1.6).ceil().max(1.0) as i32;
        for k in 1..=n {
            let p = b.prev.lerp(to, k as f32 / n as f32);
            let blast = match s.sort {
                Sort::Bomb { blast, .. } | Sort::Missile { blast, .. } => Some(blast),
                Sort::Ball { blast, .. } if blast > 0.0 && own => Some(blast),
                _ => None,
            };
            if own {
                for &who in &foe_list {
                    let (_, f, fb) = foes.get(who).expect("every enemy came from the foes query, so it is still there");
                    let st = f.stats();
                    let reach = st.size * st.hit + 1.2;
                    if fb.pos.distance_squared(p) < reach * reach && !matches!(s.sort, Sort::Bolt { last, .. } if last == fb.id) && !matches!(s.sort, Sort::Slug { met, .. } if met.contains(&fb.id)) {
                        if !matches!(s.sort, Sort::Bomb { .. }) {
                            tally.side(lead).hits += 1;
                        }
                        match blast {
                            Some(radius) => {
                                hits.write(Hit::Blast { at: p, radius, amount: s.damage, lead });
                                if matches!(s.sort, Sort::Ball { .. }) {
                                    fx.write(Fx::Pop { at: p, size: radius });
                                } else {
                                    fx.write(Fx::Boom { at: p, size: radius * 0.55, vel: f.vel * 0.5 });
                                    scars.write(Scar::Burn { at: p, r: radius * t::BLAST_BURN, heat: 0.9 });
                                }
                            }
                            None => {
                                hits.write(Hit::Foe { who, amount: s.damage, at: p, lead });
                                fx.write(Fx::Spark { at: p, col: Vec3::new(1.0, 0.7, 0.3) });
                            }
                        }
                        if pierce(&mut s, fb.id) {
                            fx.write(Fx::Pierce { at: p, way: s.vel, foe: false });
                            continue;
                        }
                        // Bullets glance off armour, and fly on from there.
                        let out = (p - fb.pos).normalize_or(-Vec3::Y);
                        if glance(&mut s, out, f.vel, fb.id) {
                            b.pos = p;
                            fx.write(Fx::Glance { at: p, way: s.vel });
                            continue 'shots;
                        }
                        commands.entity(e).despawn();
                        continue 'shots;
                    }
                }
            } else {
                for &who in &plane_list {
                    let (_, pl, pb) = planes.get(who).expect("every plane in the air came from the planes query, so it is still there");
                    if hull_near(pl, pb.pos, p) && !matches!(s.sort, Sort::Slug { met, .. } if met.contains(&pb.id)) {
                        tally.foe_hits += 1;
                        hits.write(Hit::Plane { who, amount: s.damage, cause: Cause::Shots });
                        fx.write(Fx::Spark { at: p, col: Vec3::new(1.0, 0.35, 0.6) });
                        if let Some(size) = blast {
                            fx.write(Fx::Burst { at: p, size });
                        }
                        if pierce(&mut s, pb.id) {
                            fx.write(Fx::Pierce { at: p, way: s.vel, foe: true });
                            continue;
                        }
                        commands.entity(e).despawn();
                        continue 'shots;
                    }
                }
            }
            let ground = terrain.surface(p.truncate());
            if p.z <= ground {
                let wet = ground <= WATER;
                if let Sort::Slug { met, .. } = s.sort
                    && let Some(i) = terrain.site_at(p.truncate()).filter(|&i| return sites.standing(i) && terrain.sites[i].kind != Built::Pad && p.z > terrain.sites[i].base + 1.0)
                {
                    // Into the wall, and out on the other side.
                    let id = SITES + i as u32;
                    if met.contains(&id) {
                        continue;
                    }
                    if own {
                        tally.side(lead).hits += 1;
                        hits.write(Hit::Site { site: i, amount: s.damage, at: p, way: s.vel.normalize_or(Vec3::Y), lead });
                    }
                    fx.write(Fx::Pierce { at: p, way: s.vel, foe: !own });
                    if pierce(&mut s, id) {
                        continue;
                    }
                    commands.entity(e).despawn();
                    continue 'shots;
                }
                match blast {
                    Some(radius) if !own => {
                        tally.foe_blocked += 1;
                        fx.write(Fx::Burst { at: p, size: radius });
                        if !wet {
                            scars.write(Scar::Burn { at: p, r: radius * t::BLAST_BURN, heat: 0.8 });
                        }
                    }
                    Some(radius) => {
                        let built = terrain.site_at(p.truncate()).is_some_and(|i| return sites.standing(i) && terrain.sites[i].kind != Built::Pad);
                        if built && !matches!(s.sort, Sort::Bomb { .. }) {
                            tally.side(lead).hits += 1;
                        }
                        hits.write(Hit::Blast { at: p, radius, amount: s.damage, lead });
                        if matches!(s.sort, Sort::Ball { .. }) {
                            fx.write(Fx::Pop { at: p, size: radius });
                            scars.write(Scar::Burn { at: p, r: radius * 0.6, heat: 0.6 });
                        } else {
                            fx.write(Fx::Boom { at: p, size: radius * 0.62, vel: s.vel.with_z(0.0) * 0.15 });
                            scars.write(Scar::Crater { at: p, r: radius * t::BOMB_CRATER, burn: radius * t::BLAST_BURN });
                        }
                        if wet {
                            fx.write(Fx::Splash { at: p, size: radius * 0.5 });
                        }
                    }
                    None if own => {
                        if let Some(site) = terrain.site_at(p.truncate()).filter(|&i| return sites.standing(i) && terrain.sites[i].kind != Built::Pad) {
                            tally.side(lead).hits += 1;
                            hits.write(Hit::Site { site, amount: s.damage, at: p, way: s.vel.normalize_or(Vec3::Y), lead });
                            fx.write(Fx::Spark { at: p, col: Vec3::new(1.0, 0.75, 0.4) });
                        } else if wet {
                            fx.write(Fx::Splash { at: p, size: 1.2 });
                        } else {
                            fx.write(Fx::Dust { at: p });
                            scars.write(if matches!(s.sort, Sort::Slug { .. }) { Scar::Crater { at: p, r: 3.4, burn: 7.0 } } else { Scar::Burn { at: p, r: t::BOLT_BURN.0, heat: t::BOLT_BURN.1 } });
                        }
                        let out = terrain.slope(p.truncate());
                        if (!wet || s.vel.z.abs() < s.vel.length() * t::SKIP) && glance(&mut s, out, Vec3::ZERO, 0) {
                            b.pos = b.prev.lerp(to, (k - 1) as f32 / n as f32);
                            b.pos.z = b.pos.z.max(terrain.surface(b.pos.truncate()) + 0.2);
                            fx.write(Fx::Glance { at: p, way: s.vel });
                            continue 'shots;
                        }
                    }
                    None => {
                        tally.foe_blocked += 1;
                        fx.write(Fx::Spark { at: p, col: Vec3::new(1.0, 0.3, 0.6) });
                        if !wet {
                            scars.write(Scar::Burn { at: p, r: t::FOE_BURN.0, heat: t::FOE_BURN.1 });
                        }
                    }
                }
                commands.entity(e).despawn();
                continue 'shots;
            }
        }
        b.pos = to;
    }
}
