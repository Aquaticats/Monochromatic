//! Which graphics card draws the game.
//! Usually the system's own choice.
//! When that card is short of free memory,
//! another one draws,
//! or the same one with smaller pictures.
//! Chosen once,
//! when the game starts.
//!
//! What:
//!     The card chooser:
//!     it reads every Vulkan device's kind,
//!     memory and ability to show a window on this screen,
//!     then picks one and says why in one line.
//! Why:
//!     The game takes a lot of graphics memory,
//!     and a card that is already full would stutter or fail to start,
//!     so the game picks another card or smaller pictures before the window opens.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Card = { name: string; sort: Sort; total: number; free: number | null; shows: boolean; usual: boolean };
//! function choose(cards: Card[]): Choice | null;
//! ```
/// What:
///     `Resource` is Bevy's trait for a value that is stored once in the game's world,
///     where any system can reach it.
///     Deriving it with `#[derive(Resource)]` is like a module-level singleton that Bevy owns.
/// Why:
///     `Wanted` must be a resource so Bevy can insert it in the app before the renderer starts,
///     and the derive needs the trait in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Resource {}
/// ```
use bevy::prelude::Resource;

/// What:
///     `Sort` names the kind of device that a graphics card is.
///     It is a Rust enum,
///     a type whose value is exactly one of its listed variants,
///     like a TypeScript union of string literals.
/// Why:
///     `choose` prefers a card with memory of its own over a built-in one,
///     and puts software drawing last however much memory is free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sort = 'Card' | 'BuiltIn' | 'Other' | 'Software';
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    /// A card with memory of its own.
    Card,
    /// Part of the processor.
    /// It shares the computer's memory.
    BuiltIn,
    /// A device that is neither a card nor built into the processor.
    Other,
    /// No card at all:
    /// the processor draws.
    Software,
}
/// A graphics card as it is at the start.
/// Memory is in megabytes.
///
/// What:
///     `Card` is a record of one Vulkan device:
///     its name,
///     its kind,
///     its total and free memory,
///     whether it can show a window on this screen,
///     and whether it is the one the system itself would take.
///     `u64` is the unsigned 64-bit integer,
///     a sibling of `usize` (address-sized) and `u32` (smaller).
/// Why:
///     The chooser compares cards by these numbers before any window exists,
///     and `line` prints them in the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Card = {
///   name: string;
///   sort: Sort;
///   total: number;
///   free: number | null;
///   shows: boolean;
///   usual: boolean;
/// };
/// ```
#[derive(Clone, PartialEq, Debug)]
pub struct Card {
    /// The name that the graphics driver reports for the card.
    pub name: String,
    /// Which kind of device it is.
    pub sort: Sort,
    /// Megabytes of memory on the card in total.
    pub total: u64,
    /// Nothing when the driver does not say.
    pub free: Option<u64>,
    /// It can put pictures into a window on this screen.
    pub shows: bool,
    /// The one that the system would take.
    pub usual: bool,
}
/// What:
///     `Why` says which rule picked the card.
///     Its variants are the possible reasons,
///     like a tag on a TypeScript union.
/// Why:
///     `line` writes the reason into the one-line report,
///     and `look` uses it to tell an explicitly requested card from a chosen one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Why = 'Usual' | 'Another' | 'Smaller' | 'BuiltIn' | 'Most';
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The usual card has room,
    /// or does not say how much it has.
    Usual,
    /// A different card with memory of its own had room for full pictures.
    Another,
    /// The usual card draws with pictures of half the size.
    Smaller,
    /// A built-in or other shared-memory device draws.
    BuiltIn,
    /// Nothing has room:
    /// the one with the most.
    Most,
}
/// What:
///     `Choice` is the result of `choose`:
///     which card to draw with,
///     whether to draw small pictures,
///     and the reason why.
/// Why:
///     `look` turns it into renderer settings and into the printed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Choice = { card: number; small: boolean; why: Why };
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Choice {
    /// Index into the list of cards that the chooser was given.
    /// `usize` is the address-sized unsigned integer,
    /// a sibling of `u32` and of `u64`,
    /// and it indexes a slice directly without a cast.
    pub card: usize,
    /// Draw with pictures of half the size.
    pub small: bool,
    /// The rule that picked this card.
    pub why: Why,
}

/// Megabytes that the game takes with its full pictures,
/// and with small ones,
/// with some to spare for everything else on the screen.
/// Measured:
/// 455 and 180 for the pictures and the land,
/// and about 95 bytes
/// for each pixel of the window,
/// which is 350 more for one of 2560 by 1440.
pub const FULL: u64 = 1200;
/// The pictures and the land of these.
pub const OWN: u64 = 455;
/// Megabytes that the game takes with small pictures and some to spare.
pub const SMALL: u64 = 800;

/// The card to draw with.
/// Nothing when no card is known to show a window:
/// then all stays as the system has it.
pub fn choose(cards: &[Card]) -> Option<Choice> {
    let room = |i: usize, need: u64| return cards[i].free.is_some_and(|f| return f >= need);
    let most = |sort: &dyn Fn(Sort) -> bool, need: u64| return (0..cards.len()).filter(|&i| return cards[i].shows && !cards[i].usual && sort(cards[i].sort) && room(i, need)).max_by_key(|&i| return (cards[i].free, std::cmp::Reverse(i)));
    let usual = (0..cards.len()).find(|&i| return cards[i].usual && cards[i].shows);
    if let Some(card) = usual
        && (cards[card].free.is_none() || room(card, FULL))
        && (cards[card].sort != Sort::Software || cards.iter().all(|c| return !c.shows || c.sort == Sort::Software))
    {
        return Some(Choice { card, small: false, why: Why::Usual });
    }
    if let Some(card) = most(&|s| return s == Sort::Card, FULL) {
        return Some(Choice { card, small: false, why: Why::Another });
    }
    if let Some(card) = usual.filter(|&i| return cards[i].sort != Sort::Software && room(i, SMALL)) {
        return Some(Choice { card, small: true, why: Why::Smaller });
    }
    if let Some(card) = most(&|s| matches!(s, Sort::BuiltIn | Sort::Other), SMALL) {
        return Some(Choice { card, small: !room(card, FULL), why: Why::BuiltIn });
    }
    // Drawing without a card is so slow that it comes last, however much memory there is.
    return (0..cards.len())
        .filter(|&i| return cards[i].shows)
        .max_by_key(|&i| return (cards[i].sort != Sort::Software, cards[i].free, cards[i].usual, std::cmp::Reverse(i)))
        .map(|card| return Choice { card, small: true, why: Why::Most })
}

/// What was found and chosen,
/// in one line.
pub fn line(cards: &[Card], c: &Choice) -> String {
    let gb = |m: u64| format!("{:.1}", m as f32 / 1024.0);
    let room = |k: &Card| match k.free {
        Some(f) => return format!("{} of {} GB free", gb(f), gb(k.total)),
        None => return format!("{} GB, free memory unknown", gb(k.total)),
    };
    let why = match c.why {
        Why::Usual if cards[c.card].free.is_none() => "your usual card",
        Why::Usual => "your usual card, with room enough",
        Why::Another => "your usual card is short of free memory",
        Why::Smaller => "with smaller pictures, because memory is short",
        Why::BuiltIn if c.small => "no card has room enough, so the built-in one draws, with smaller pictures",
        Why::BuiltIn => "no card has room enough, so the built-in one draws",
        Why::Most => "none has room enough, so the one with the most, with smaller pictures",
    };
    let rest: Vec<String> = cards.iter().enumerate().filter(|(i, _)| return *i != c.card).map(|(_, k)| format!("{} ({}{})", k.name, room(k), if k.shows { "" } else { ", cannot show a window here" })).collect();
    return format!("Graphics: {} ({}): {why}.{}", cards[c.card].name, room(&cards[c.card]), if rest.is_empty() { String::new() } else { format!(" Also here: {}.", rest.join(", ")) })
}

/// The name of the card that draws,
/// once it is chosen.
pub static CHOSEN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
/// Megabytes that were free on it before the game took any,
/// if the driver said so.
pub static LEFT: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();

/// What the player asks for with `--gpu`:
/// part of a card's name.
#[derive(Resource, Clone, Default)]
pub struct Wanted(/** Part of a card's name from `--gpu` or nothing when not asked. */ pub Option<String>);

/// What:
///     `pub use linux::prepare;` re-exports the Linux card chooser under the name `prepare`.
///     A `use` makes a name from another module available here,
///     and `pub` passes that name on so `start` can call `cards::prepare`.
///     The attribute above it compiles the line only on Linux.
/// Why:
///     Only the Linux build can inspect Vulkan devices and the Wayland screen;
///     other systems keep Bevy's own renderer setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { prepare } from './linux';
/// ```
#[cfg(target_os = "linux")]
pub use linux::prepare;

/// What:
///     `mod linux` is a private module that exists only in Linux builds.
///     It holds the Vulkan device probe and the Wayland screen check,
///     written inline between its braces.
/// Why:
///     `cards` also compiles for Android,
///     so the Linux-only system libraries and calls sit behind `#[cfg(target_os = "linux")]`,
///     away from the shared chooser above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The whole block below is compiled only when process.platform === 'linux'.
/// ```
#[cfg(target_os = "linux")]
mod linux {
    /// What:
    ///     `use super::*;` brings every name of the parent module `cards` into this module:
    ///     the types `Card`,
    ///     `Choice`,
    ///     `Sort` and `Why`,
    ///     the constants `FULL`,
    ///     `OWN` and `SMALL`,
    ///     and the functions `choose`,
    ///     `line` and `prepare`.
    /// Why:
    ///     This module is nested inside `cards.rs` and builds `Card` and `Choice` values;
    ///     the glob keeps those names short,
    ///     and `prepare` itself lives here and is re-exported above.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import * as parent from '../cards';
    /// ```
    use super::*;
    /// What:
    ///     `ash` is Rust bindings to the Vulkan graphics API,
    ///     and `vk` is a short name for its `vk` module of raw Vulkan types and functions.
    ///     Examples used below are `vk::PhysicalDevice`,
    ///     `vk::MemoryHeapFlags` and `vk::PhysicalDeviceMemoryProperties2`.
    /// Why:
    ///     wgpu does not expose the per-heap memory budget,
    ///     so `card` reaches the raw Vulkan calls through ash to read total and free memory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import * as vk from 'ash/vk';
    /// ```
    use ash::vk;
    /// What:
    ///     Five types that Bevy uses to describe a renderer built by hand:
    ///     `RenderDevice` is the Vulkan device,
    ///     `RenderQueue` the queue that sends work to it,
    ///     `RenderAdapterInfo` the card name and backend,
    ///     `RenderAdapter` the chosen graphics card,
    ///     and `RenderInstance` the Vulkan instance that owns them.
    /// Why:
    ///     `open` builds a `RenderCreation::manual(...)` from these
    ///     when the game picks a card other than Bevy's usual one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { RenderAdapter, RenderAdapterInfo, RenderDevice, RenderInstance, RenderQueue } from '@bevy/render/renderer';
    /// ```
    use bevy::render::renderer::{RenderAdapter, RenderAdapterInfo, RenderDevice, RenderInstance, RenderQueue};
    /// What:
    ///     Three Bevy renderer settings types:
    ///     `WgpuSettings` is the renderer configuration that the game asks for,
    ///     `RenderCreation` is the result that says whether Bevy chooses a card or uses a manual one,
    ///     and `WgpuFeatures` is a bit mask of optional GPU features.
    /// Why:
    ///     `prepare` receives the asked settings and returns a `RenderCreation`,
    ///     and `open` copies the asked features and limits into the manual device request.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { RenderCreation, WgpuFeatures, WgpuSettings } from '@bevy/render/settings';
    /// ```
    use bevy::render::settings::{RenderCreation, WgpuFeatures, WgpuSettings};
    /// What:
    ///     `block_on` runs an async task to completion on the current thread and returns its result.
    ///     It is a sibling of `futures::executor::block_on` and of `tokio::runtime::Runtime::block_on`.
    /// Why:
    ///     wgpu's adapter enumeration and device request are async,
    ///     and the game's startup code that chooses a card is a synchronous function.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const adapters = await instance.enumerateAdapters(wgpu.Backends.VULKAN);
    /// ```
    use bevy::tasks::block_on;
    /// What:
    ///     Three C language types for calling a C library:
    ///     `CStr` is a borrowed NUL-terminated C string,
    ///     a sibling of Rust's `String` and `&str` that adds a final zero byte,
    ///     `c_char` is a C character whose signedness depends on the platform,
    ///     and `c_void` is the opaque target of a C `void *` pointer.
    /// Why:
    ///     The Wayland library and the Vulkan extension lookups take C strings and return `void *` pointers,
    ///     and these are the types those functions are declared with.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type c_char = number; // one byte, signed or unsigned by platform
    /// type c_void = unknown; // opaque pointer target
    /// declare function dlopen(name: Uint8Array): unknown;
    /// ```
    use std::ffi::{CStr, c_char, c_void};

    /// What:
    ///     `type Vulkan = ...` is a type alias:
    ///     a short name for the type that marks wgpu's Vulkan backend.
    ///     Its siblings are wgpu's other backend marker types for Metal,
    ///     DirectX and OpenGL,
    ///     which the game does not request.
    /// Why:
    ///     `as_hal::<Vulkan>()` needs the marker type as a generic argument to reach the raw Vulkan handles,
    ///     and the alias keeps that long path from being repeated.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Vulkan = wgpu.hal.api.Vulkan;
    /// ```
    type Vulkan = wgpu::hal::api::Vulkan;

    /// How to ask for the renderer,
    /// and whether to use small pictures.
    /// Looks at the cards,
    /// chooses,
    /// and says so in one line.
    /// When anything about that fails,
    /// all stays as it would be without it.
    pub fn prepare(asked: WgpuSettings, wanted: &Wanted) -> (RenderCreation, bool) {
        let named = std::env::var_os("WGPU_ADAPTER_NAME").is_some_and(|v| return !v.is_empty());
        let vulkan = asked.backends.is_some_and(|b| return b.contains(wgpu::Backends::VULKAN));
        if named || !vulkan {
            // Somebody has chosen already.
            return (asked.into(), false);
        }
        match look(&asked, wanted) {
            Some((found, small)) => return (found.unwrap_or_else(|| return asked.into()), small),
            None => return (asked.into(), false),
        }
    }

    /// What:
    ///     `look` inspects every Vulkan adapter and picks the card to draw with.
    ///     It creates a Vulkan instance,
    ///     enumerates all adapters and asks wgpu which one it would choose by itself,
    ///     opens the Wayland screen,
    ///     and turns each adapter into a `Card`.
    ///     Then it matches the `--gpu` name from `wanted` or calls `choose`,
    ///     prints one line,
    ///     records the name and free memory in `CHOSEN` and `LEFT`,
    ///     and builds a manual renderer only when the chosen card is not the usual one.
    ///     It returns `None` when the screen cannot be opened,
    ///     when any adapter cannot be described,
    ///     or when no card can show a window.
    /// Why:
    ///     `prepare` keeps the startup path unchanged when this returns `None`,
    ///     so a driver that answers strangely falls back to Bevy's own choice instead of failing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function look(asked: WgpuSettings, wanted: Wanted): [RenderCreation | null, boolean] | null {
    ///   const instance = new wgpu.Instance({ backends: VULKAN });
    ///   const all = await instance.enumerateAdapters();
    ///   const usual = (await instance.requestAdapter()).rawPhysicalDevice();
    ///   const screen = Screen.open();
    ///   const cards = all.map((a) => card(a, usual, screen));
    ///   const choice = matchWantedName(wanted) ?? choose(cards);
    ///   print(line(cards, choice));
    ///   return choice.card === usual ? [null, choice.small] : [open(instance, all[choice.card]), choice.small];
    /// }
    /// ```
    fn look(asked: &WgpuSettings, wanted: &Wanted) -> Option<(Option<RenderCreation>, bool)> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::VULKAN, flags: asked.instance_flags, memory_budget_thresholds: asked.instance_memory_budget_thresholds, display: None, backend_options: default() });
        let all = block_on(instance.enumerate_adapters(wgpu::Backends::VULKAN));
        let usual = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { power_preference: asked.power_preference, ..default() })).ok()?;
        let handle = |a: &wgpu::Adapter| return unsafe { a.as_hal::<Vulkan>() }.map(|hal_adapter| return hal_adapter.raw_physical_device());
        let usual_card = handle(&usual)?;
        let screen = Screen::open()?;
        let cards: Vec<Card> = all.iter().filter_map(|a| return card(a, usual_card, &screen)).collect();
        if cards.len() != all.len() || cards.is_empty() {
            return None;
        }
        let part = wanted.0.as_ref().map(|w| return w.to_lowercase());
        let asked_for = part.and_then(|w| return (0..cards.len()).find(|&i| return cards[i].name.to_lowercase().contains(&w)));
        let choice = match asked_for {
            Some(card) => Choice { card, small: cards[card].free.is_some_and(|f| return f < FULL), why: Why::Usual },
            None => choose(&cards)?,
        };
        if asked_for.is_some() {
            println!("Graphics: {}, as you asked{}.", cards[choice.card].name, if choice.small { ", with smaller pictures, because memory is short" } else { "" });
        } else {
            println!("{}", line(&cards, &choice));
        }
        let _ = CHOSEN.set(cards[choice.card].name.clone());
        let _ = LEFT.set(cards[choice.card].free);
        if cards[choice.card].usual {
            return Some((None, choice.small));
        }
        let adapter = all.into_iter().nth(choice.card)?;
        return Some((Some(open(instance, adapter, asked)?), choice.small))
    }

    /// One card,
    /// with what it says about its memory right now.
    fn card(a: &wgpu::Adapter, usual: vk::PhysicalDevice, screen: &Screen) -> Option<Card> {
        let info = a.get_info();
        let raw = unsafe { a.as_hal::<Vulkan>() }?;
        let (phys, shared) = (raw.raw_physical_device(), raw.shared_instance());
        let vk = shared.raw_instance();
        // Without this extension nobody knows how much is free.
        let says = unsafe { vk.enumerate_device_extension_properties(phys) }.is_ok_and(|v| return v.iter().any(|e| return e.extension_name_as_c_str() == Ok(ash::ext::memory_budget::NAME)));
        let mut budget = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
        let mut memory = vk::PhysicalDeviceMemoryProperties2::default();
        if says {
            memory = memory.push_next(&mut budget);
        }
        unsafe { vk.get_physical_device_memory_properties2(phys, &mut memory) };
        let properties = memory.memory_properties;
        // The largest heap that is the card's own: some have a small second one.
        let heap = (0..properties.memory_heap_count as usize).filter(|&i| return properties.memory_heaps[i].flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL)).max_by_key(|&i| return properties.memory_heaps[i].size)?;
        let mb = |b: u64| return b / (1 << 20);
        return Some(Card {
            name: info.name,
            sort: match info.device_type {
                wgpu::DeviceType::DiscreteGpu => Sort::Card,
                wgpu::DeviceType::IntegratedGpu => Sort::BuiltIn,
                wgpu::DeviceType::Cpu => Sort::Software,
                _ => Sort::Other,
            },
            total: mb(properties.memory_heaps[heap].size),
            free: says.then(|| return mb(budget.heap_budget[heap].saturating_sub(budget.heap_usage[heap]))),
            shows: screen.shown_by(shared.entry(), vk, phys),
            usual: phys == usual,
        })
    }

    /// What Bevy does when it takes a card by itself,
    /// for this one.
    fn open(instance: wgpu::Instance, adapter: wgpu::Adapter, asked: &WgpuSettings) -> Option<RenderCreation> {
        let info = adapter.get_info();
        let mut features = adapter.features();
        if info.device_type == wgpu::DeviceType::DiscreteGpu {
            features.remove(WgpuFeatures::MAPPABLE_PRIMARY_BUFFERS);
        }
        if let Some(no) = asked.disabled_features {
            features.remove(no);
        }
        features |= asked.features;
        let mut limits = adapter.limits();
        if let Some(most) = asked.constrained_limits.as_ref() {
            limits = limits.or_worse_values_from(most);
        }
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: None,
            required_features: features,
            required_limits: limits,
            // The same promise that Bevy makes for the card it takes.
            experimental_features: unsafe { wgpu::ExperimentalFeatures::enabled() },
            memory_hints: asked.memory_hints.clone(),
            trace: wgpu::Trace::Off,
        }))
        .ok()?;
        return Some(RenderCreation::manual(RenderDevice::from(device), RenderQueue::new(queue), RenderAdapterInfo::new(info), RenderAdapter::new(adapter), RenderInstance::new(instance)))
    }
    /// What:
    ///     `fn default<T: Default>() -> T` returns `T::default()`,
    ///     the value a type gives when nothing else is said.
    ///     `<T: Default>` declares a generic type parameter `T` that must implement the `Default` trait,
    ///     like a TypeScript `<T extends Default>`.
    ///     `T::default()` calls the associated function `default` on that type.
    /// Why:
    ///     `look` fills only a few fields of `wgpu::InstanceDescriptor` with `..default()`,
    ///     and the struct literal needs this explicit function call to produce the rest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultOf<T extends { default(): T }>(): T { return T.default(); }
    /// ```
    fn default<T: Default>() -> T {
        return T::default()
    }

    /// The screen that the window will be on,
    /// chosen as the window's own code chooses it.
    /// There is no window
    /// yet,
    /// but a card can be asked whether it could show one here.
    enum Screen {
        /// A connection to the Wayland display that the window will use.
        Wayland { /** The pointer returned by `wl_display_connect`. */ display: *mut c_void, /** The `wl_display_disconnect` function that closes that pointer. */ close: unsafe extern "C" fn(*mut c_void), /** The loaded `libwayland-client.so.0` library kept alive while the pointers are used. */ _lib: libloading::Library },
    }
    /// What:
    ///     `impl Screen` is an inherent implementation block:
    ///     Rust puts a type's methods inside `impl Type { ... }`,
    ///     like methods of a TypeScript class.
    /// Why:
    ///     Both methods belong to the screen connection,
    ///     and `shown_by` uses the loaded library and display pointer that `open` holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class Screen {
    ///   static open(): Screen | null;
    ///   shownBy(entry: Entry, vk: Instance, phys: PhysicalDevice): boolean;
    /// }
    /// ```
    impl Screen {
        /// What:
        ///     `Screen::open` connects to the Wayland display before any window exists.
        ///     It checks the environment variables `WAYLAND_SOCKET` and `WAYLAND_DISPLAY`,
        ///     loads `libwayland-client.so.0` through `libloading`,
        ///     resolves `wl_display_connect` and `wl_display_disconnect`,
        ///     and calls connect through `patient`.
        ///     It returns `None` when the display is not Wayland,
        ///     when `WAYLAND_SOCKET` is set because that line can be used only once,
        ///     or when loading the library or connecting fails.
        /// Why:
        ///     `shown_by` must ask Vulkan whether a card can present to the same display the window will use,
        ///     and the window itself does not exist yet at this point.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// function open(): Screen | null {
        ///   if (env.WAYLAND_SOCKET || !env.WAYLAND_DISPLAY) return null;
        ///   const lib = dlopen('libwayland-client.so.0');
        ///   const display = patient(() => connect(null));
        ///   return display ? { display, close, lib } : null;
        /// }
        /// ```
        fn open() -> Option<Self> {
            let set = |n: &str| return std::env::var_os(n).is_some_and(|v| return !v.is_empty());
            if set("WAYLAND_SOCKET") {
                // That line can be used only once, and the window needs it.
                return None;
            }
            if !set("WAYLAND_DISPLAY") {
                return None;
            }
            // Safety: these are the documented functions of the system's own libraries.
            unsafe {
                let lib = libloading::Library::new("libwayland-client.so.0").ok()?;
                let connect = *lib.get::<unsafe extern "C" fn(*const c_char) -> *mut c_void>(b"wl_display_connect\0").ok()?;
                let close = *lib.get::<unsafe extern "C" fn(*mut c_void)>(b"wl_display_disconnect\0").ok()?;
                let display = patient(|| return connect(std::ptr::null()));
                return (!display.is_null()).then_some(Screen::Wayland { display, close, _lib: lib });
            }
        }
        /// What:
        ///     `Screen::shown_by` asks whether this card can present pictures to this screen.
        ///     It asks the Vulkan instance and physical device,
        ///     It needs the swapchain extension,
        ///     the instance function `vkGetPhysicalDeviceWaylandPresentationSupportKHR`,
        ///     and a yes from that function for the display's first queue family.
        /// Why:
        ///     A card that cannot show a window here is never chosen,
        ///     even when it has the most free memory.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// function shownBy(self: Screen, entry: Entry, vk: Instance, phys: PhysicalDevice): boolean {
        ///   if (!hasExtension(phys, 'VK_KHR_swapchain')) return false;
        ///   if (!hasInstanceProc(entry, 'vkGetPhysicalDeviceWaylandPresentationSupportKHR')) return false;
        ///   return presentSupport(phys, 0, self.display);
        /// }
        /// ```
        fn shown_by(&self, entry: &ash::Entry, vk: &ash::Instance, phys: vk::PhysicalDevice) -> bool {
            // The renderer uses the first family of queues, and it has to be able to put pictures into a window.
            unsafe {
                let has = |name: &CStr| return vk.enumerate_device_extension_properties(phys).is_ok_and(|v| return v.iter().any(|e| return e.extension_name_as_c_str() == Ok(name)));
                if !has(ash::khr::swapchain::NAME) {
                    return false;
                }
                let can = |name: &CStr| return entry.get_instance_proc_addr(vk.handle(), name.as_ptr()).is_some();
                match self {
                    Screen::Wayland { display, .. } => return can(c"vkGetPhysicalDeviceWaylandPresentationSupportKHR") && ash::khr::wayland_surface::Instance::new(entry, vk).get_physical_device_wayland_presentation_support(phys, 0, &mut *(*display).cast()),
                }
            }
        }
    }
    /// A display that is just starting over turns callers away for a moment.
    fn patient(connect: impl Fn() -> *mut c_void) -> *mut c_void {
        for _ in 0..3 {
            let display = connect();
            if !display.is_null() {
                return display;
            }
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
        return std::ptr::null_mut()
    }
    /// What:
    ///     `impl Drop for Screen` implements Rust's destructor trait:
    ///     the `drop` method runs by itself when a `Screen` value goes out of scope,
    ///     like a `finally` block attached to a value.
    /// Why:
    ///     The Wayland display connection is a resource outside Rust's memory,
    ///     and without this it would stay open until the whole process ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // class Screen { close() { closeDisplay(this.display); } } // called on disposal
    /// ```
    impl Drop for Screen {
        /// What:
        ///     `Screen::drop` calls the `wl_display_disconnect` function pointer that `open` loaded,
        ///     with the display pointer that `wl_display_connect` returned.
        /// Why:
        ///     Close the Wayland connection once the card checks are finished.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// function drop(self: Screen): void { self.close(self.display); }
        /// ```
        fn drop(&mut self) {
            // Safety: opened above, and closed only here.
            unsafe {
                match self {
                    Screen::Wayland { display, close, .. } => close(*display),
                }
            }
        }
    }
}
