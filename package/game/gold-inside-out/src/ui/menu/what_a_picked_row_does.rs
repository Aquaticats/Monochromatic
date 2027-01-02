//! Carrying out the actions the player picked.
//!
//! What:
//!     `what_a_picked_row_does.rs` holds the `SIZES` array of fixed land-detail scales
//!     and `act`,
//!     which takes the queued actions from `Desk.todo` and changes the world:
//!     changes the mode,
//!     opens pages,
//!     sends orders,
//!     switches settings,
//!     and edits the loading plan.
//! Why:
//!     All the effects of a press happen here in one place,
//!     in the order they were pressed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const SIZES = [0.3, 0.4, 0.5, 0.67, 0.8, 1.0, 1.25, 1.5];
//! function act(world: World): void;
//! ```
/// What:
///     `use super::*;` brings three names from the parent `src/ui/menu.rs`:
///     `Act`,
///     `Desk` and `Order`.
/// Why:
///     `act` takes each `Act` from `Desk.todo`,
///     and sends `Order`s to the rules or changes the world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Act, Desk, Order } from './index';
/// ```
use super::*;

/// What:
///     `const SIZES: [f32; 8]` holds the fixed land-detail scales the Size setting steps through
///     after the automatic choice:
///     0.3,
///     0.4,
///     0.5,
///     0.67,
///     0.8,
///     1.0,
///     1.25 and 1.5.
/// Why:
///     The Size row picks the fixed scale nearest the current one and steps from there,
///     so every press of left or right lands on a named size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIZES = [0.3, 0.4, 0.5, 0.67, 0.8, 1.0, 1.25, 1.5];
/// ```
const SIZES: [f32; 8] = [0.3, 0.4, 0.5, 0.67, 0.8, 1.0, 1.25, 1.5];

/// Carry out what was pressed.
pub(super) fn act(world: &mut World) {
    let todo = std::mem::take(&mut world.resource_mut::<Desk>().todo);
    for (a, dir) in todo {
        match a {
            Act::Start => {
                if world.resource::<Goals>().seconds > 0.0 {
                    new_run(world);
                }
                world.resource_mut::<NextState<Mode>>().set(Mode::Fly);
            }
            Act::GoOn => world.resource_mut::<NextState<Mode>>().set(Mode::Fly),
            Act::Open(p) => {
                let mut d = world.resource_mut::<Desk>();
                d.pages.push(p);
                d.pick = 0;
            }
            Act::Back => {
                let mut d = world.resource_mut::<Desk>();
                d.from = d.pages.pop();
                d.pick = usize::MAX;
            }
            Act::ToTitle => world.resource_mut::<NextState<Mode>>().set(Mode::Title),
            Act::Quit => {
                world.write_message(AppExit::Success);
            }
            Act::Order(o) => {
                world.write_message(o);
            }
            Act::Auto => {
                let mut auto = world.resource_mut::<Auto>();
                auto.0 = !auto.0;
            }
            Act::Role(i) => {
                let list = here(world);
                let n = list.len();
                let (up, gold) = (*world.resource::<Upgrades>(), world.resource::<Wallet>().gold);
                let out = world.query::<&Plane>().iter(world).filter(|p| return p.status != Status::Lost).count() > 1;
                let plan = &mut world.resource_mut::<Desk>().plan;
                let (first, second) = (plan.first, plan.second);
                let role = if plan.first == i { 0 } else if plan.second == Some(i) { 1 } else { 2 };
                // You fly it, it flies along, or it stays here.
                let turned = (role + if dir < 0 { 2 } else { 1 }) % 3;
                let next = if turned == 1 && out { if dir < 0 { 0 } else { 2 } } else { turned };
                match next {
                    0 => {
                        if plan.second == Some(i) {
                            plan.second = Some(plan.first).filter(|_| return !out);
                        }
                        plan.first = i;
                    }
                    1 => {
                        if plan.first == i {
                            // Somebody has to be the one you fly.
                            plan.first = plan.second.or((0..n).find(|&k| return k != i)).unwrap_or(i);
                        }
                        plan.second = Some(i).filter(|&slot| return slot != plan.first);
                    }
                    _ => {
                        if plan.first == i {
                            plan.first = plan.second.or((0..n).find(|&k| return k != i)).unwrap_or(i);
                        }
                        if plan.second == Some(i) || plan.second == Some(plan.first) {
                            plan.second = None;
                        }
                    }
                }
                // What stays here is not bought anything. What flies now gets what the gold is good for.
                let flew = |k: usize| return first == k || second == Some(k);
                let flies = |k: usize| return plan.first == k || plan.second == Some(k);
                for (k, p) in list.iter().enumerate() {
                    if !flies(k) {
                        plan.loads[k] = p.load();
                    }
                }
                for k in (0..n).filter(|&k| return flies(k) && !flew(k)).collect::<Vec<_>>() {
                    let rest = gold.saturating_sub(plan.cost(&list));
                    plan.loads[k] = fill(&list, &[k], &up, rest, 1.0)[k];
                }
            }
            Act::Part(who, i) => {
                let list = here(world);
                let (up, gold) = (*world.resource::<Upgrades>(), world.resource::<Wallet>().gold);
                let mut desk = world.resource_mut::<Desk>();
                let Some(p) = list.get(who) else { continue };
                let mut most_load = Load::most(p.kind, &up);
                let most = *part(&mut most_load, i);
                let now = *part(&mut desk.plan.loads[who], i);
                let step = if i == 2 { 1 } else { (most / 20).max(1) };
                let want = match (desk.set, dir) {
                    (Some((_, k)), 0) => (k * most as f32).round() as u32,
                    // A press of the main key fills it.
                    (_, 1) if !desk.held.is_normal() => most,
                    (_, d) if d < 0 => (now.max(1) - 1) / step * step,
                    _ => (now / step + 1) * step,
                };
                desk.plan.set(&list, &up, gold, who, i, want);
            }
            Act::Leave(other) => {
                let list = here(world);
                let plan = world.resource::<Desk>().plan.clone();
                let mut orders: Vec<Order> = list.iter().zip(&plan.loads).enumerate().filter(|(_, (p, l))| return p.load() != **l).map(|(i, (_, l))| return Order::Load { slot: i as u8, load: *l }).collect();
                let fuel = |i: usize| return plan.loads.get(i).is_some_and(|l| return l.fuel > 0);
                if !other && !fuel(plan.first) {
                    continue;
                }
                orders.push(if other { Order::FlyOther } else { Order::TakeOff { first: plan.first as u8, second: plan.second.filter(|&i| return fuel(i)).map(|i| return i as u8) } });
                for o in orders {
                    world.write_message(o);
                }
            }
            Act::Size => {
                let mut q = world.resource_mut::<Quality>();
                // Automatic comes before the fixed sizes.
                let now = if q.auto { 0 } else { 1 + SIZES.iter().enumerate().min_by(|candidate, other| return (candidate.1 - q.scale).abs().total_cmp(&(other.1 - q.scale).abs())).expect("the Size setting always has a fixed size to step from").0 as i32 };
                let next = (now + dir).rem_euclid(SIZES.len() as i32 + 1) as usize;
                q.auto = next == 0;
                q.scale = if next == 0 { Quality::default().scale } else { SIZES[next - 1] };
            }
            Act::Reflections => {
                let mut q = world.resource_mut::<Quality>();
                q.reflections = q.reflections.turned(if dir < 0 { -1 } else { 1 });
            }
            Act::Smooth => {
                let mut q = world.resource_mut::<Quality>();
                q.smooth_edges = !q.smooth_edges;
            }
            Act::Steady => {
                let mut q = world.resource_mut::<Quality>();
                q.steady = !q.steady;
            }
            Act::Glow => {
                let mut q = world.resource_mut::<Quality>();
                q.glow = q.glow.turned(if dir < 0 { -1 } else { 1 });
            }
            Act::Full => {
                let mut f = world.resource_mut::<Full>();
                f.0 = !f.0;
            }
        }
    }
}
