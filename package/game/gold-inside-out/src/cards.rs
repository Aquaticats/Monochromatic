//! Which graphics card draws the game.
//! Usually the system's own choice.
//! When that card is short of free
//! memory,
//! another one draws,
//! or the same one with smaller pictures.
//! Chosen once,
//! when the game starts.
use bevy::prelude::Resource;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    /// A card with memory of its own.
    Card,
    /// Part of the processor.
    /// It shares the computer's memory.
    BuiltIn,
    Other,
    /// No card at all:
    /// the processor draws.
    Software,
}
/// A graphics card as it is at the start.
/// Memory is in megabytes.
#[derive(Clone, PartialEq, Debug)]
pub struct Card {
    pub name: String,
    pub sort: Sort,
    pub total: u64,
    /// Nothing when the driver does not say.
    pub free: Option<u64>,
    /// It can put pictures into a window on this screen.
    pub shows: bool,
    /// The one that the system would take.
    pub usual: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The usual card has room,
    /// or does not say how much it has.
    Usual,
    Another,
    Smaller,
    BuiltIn,
    /// Nothing has room:
    /// the one with the most.
    Most,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Choice {
    pub card: usize,
    /// Draw with pictures of half the size.
    pub small: bool,
    pub why: Why,
}

/// Megabytes that the game takes with its full pictures,
/// and with small ones,
/// with some to spare for
/// everything else on the screen.
/// Measured:
/// 455 and 180 for the pictures and the land,
/// and about 95 bytes
/// for each pixel of the window,
/// which is 350 more for one of 2560 by 1440.
pub const FULL: u64 = 1200;
/// The pictures and the land of these.
pub const OWN: u64 = 455;
pub const SMALL: u64 = 800;

/// The card to draw with.
/// Nothing when no card is known to show a window:
/// then all stays as the system
/// has it.
pub fn choose(cards: &[Card]) -> Option<Choice> {
    let room = |i: usize, need: u64| cards[i].free.is_some_and(|f| f >= need);
    let most = |sort: &dyn Fn(Sort) -> bool, need: u64| (0..cards.len()).filter(|&i| cards[i].shows && !cards[i].usual && sort(cards[i].sort) && room(i, need)).max_by_key(|&i| (cards[i].free, std::cmp::Reverse(i)));
    let usual = (0..cards.len()).find(|&i| cards[i].usual && cards[i].shows);
    if let Some(card) = usual
        && (cards[card].free.is_none() || room(card, FULL))
        && (cards[card].sort != Sort::Software || cards.iter().all(|c| !c.shows || c.sort == Sort::Software))
    {
        return Some(Choice { card, small: false, why: Why::Usual });
    }
    if let Some(card) = most(&|s| s == Sort::Card, FULL) {
        return Some(Choice { card, small: false, why: Why::Another });
    }
    if let Some(card) = usual.filter(|&i| cards[i].sort != Sort::Software && room(i, SMALL)) {
        return Some(Choice { card, small: true, why: Why::Smaller });
    }
    if let Some(card) = most(&|s| matches!(s, Sort::BuiltIn | Sort::Other), SMALL) {
        return Some(Choice { card, small: !room(card, FULL), why: Why::BuiltIn });
    }
    // Drawing without a card is so slow that it comes last, however much memory there is.
    (0..cards.len())
        .filter(|&i| cards[i].shows)
        .max_by_key(|&i| (cards[i].sort != Sort::Software, cards[i].free, cards[i].usual, std::cmp::Reverse(i)))
        .map(|card| Choice { card, small: true, why: Why::Most })
}

/// What was found and chosen,
/// in one line.
pub fn line(cards: &[Card], c: &Choice) -> String {
    let gb = |m: u64| format!("{:.1}", m as f32 / 1024.0);
    let room = |k: &Card| match k.free {
        Some(f) => format!("{} of {} GB free", gb(f), gb(k.total)),
        None => format!("{} GB, free memory unknown", gb(k.total)),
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
    let rest: Vec<String> = cards.iter().enumerate().filter(|(i, _)| *i != c.card).map(|(_, k)| format!("{} ({}{})", k.name, room(k), if k.shows { "" } else { ", cannot show a window here" })).collect();
    format!("Graphics: {} ({}): {why}.{}", cards[c.card].name, room(&cards[c.card]), if rest.is_empty() { String::new() } else { format!(" Also here: {}.", rest.join(", ")) })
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
pub struct Wanted(pub Option<String>);

#[cfg(target_os = "linux")]
pub use linux::prepare;

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use ash::vk;
    use bevy::render::renderer::{RenderAdapter, RenderAdapterInfo, RenderDevice, RenderInstance, RenderQueue};
    use bevy::render::settings::{RenderCreation, WgpuFeatures, WgpuSettings};
    use bevy::tasks::block_on;
    use std::ffi::{CStr, c_char, c_int, c_void};

    type Vulkan = wgpu::hal::api::Vulkan;

    /// How to ask for the renderer,
    /// and whether to use small pictures.
    /// Looks at the cards,
    /// chooses,
    /// and
    /// says so in one line.
    /// When anything about that fails,
    /// all stays as it would be without it.
    pub fn prepare(asked: WgpuSettings, wanted: &Wanted) -> (RenderCreation, bool) {
        let named = std::env::var_os("WGPU_ADAPTER_NAME").is_some_and(|v| !v.is_empty());
        let vulkan = asked.backends.is_some_and(|b| b.contains(wgpu::Backends::VULKAN));
        if named || !vulkan {
            // Somebody has chosen already.
            return (asked.into(), false);
        }
        match look(&asked, wanted) {
            Some((found, small)) => (found.unwrap_or_else(|| asked.into()), small),
            None => (asked.into(), false),
        }
    }

    fn look(asked: &WgpuSettings, wanted: &Wanted) -> Option<(Option<RenderCreation>, bool)> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::VULKAN, flags: asked.instance_flags, memory_budget_thresholds: asked.instance_memory_budget_thresholds, display: None, backend_options: default() });
        let all = block_on(instance.enumerate_adapters(wgpu::Backends::VULKAN));
        let usual = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { power_preference: asked.power_preference, ..default() })).ok()?;
        let handle = |a: &wgpu::Adapter| unsafe { a.as_hal::<Vulkan>() }.map(|a| a.raw_physical_device());
        let usual = handle(&usual)?;
        let screen = Screen::open()?;
        let cards: Vec<Card> = all.iter().filter_map(|a| card(a, usual, &screen)).collect();
        if cards.len() != all.len() || cards.is_empty() {
            return None;
        }
        let part = wanted.0.as_ref().map(|w| w.to_lowercase());
        let asked_for = part.and_then(|w| (0..cards.len()).find(|&i| cards[i].name.to_lowercase().contains(&w)));
        let choice = match asked_for {
            Some(card) => Choice { card, small: cards[card].free.is_some_and(|f| f < FULL), why: Why::Usual },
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
        Some((Some(open(instance, adapter, asked)?), choice.small))
    }

    /// One card,
    /// with what it says about its memory right now.
    fn card(a: &wgpu::Adapter, usual: vk::PhysicalDevice, screen: &Screen) -> Option<Card> {
        let info = a.get_info();
        let raw = unsafe { a.as_hal::<Vulkan>() }?;
        let (phys, shared) = (raw.raw_physical_device(), raw.shared_instance());
        let vk = shared.raw_instance();
        // Without this extension nobody knows how much is free.
        let says = unsafe { vk.enumerate_device_extension_properties(phys) }.is_ok_and(|v| v.iter().any(|e| e.extension_name_as_c_str() == Ok(ash::ext::memory_budget::NAME)));
        let mut budget = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
        let mut memory = vk::PhysicalDeviceMemoryProperties2::default();
        if says {
            memory = memory.push_next(&mut budget);
        }
        unsafe { vk.get_physical_device_memory_properties2(phys, &mut memory) };
        let memory = memory.memory_properties;
        // The largest heap that is the card's own: some have a small second one.
        let heap = (0..memory.memory_heap_count as usize).filter(|&i| memory.memory_heaps[i].flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL)).max_by_key(|&i| memory.memory_heaps[i].size)?;
        let mb = |b: u64| b / (1 << 20);
        Some(Card {
            name: info.name,
            sort: match info.device_type {
                wgpu::DeviceType::DiscreteGpu => Sort::Card,
                wgpu::DeviceType::IntegratedGpu => Sort::BuiltIn,
                wgpu::DeviceType::Cpu => Sort::Software,
                _ => Sort::Other,
            },
            total: mb(memory.memory_heaps[heap].size),
            free: says.then(|| mb(budget.heap_budget[heap].saturating_sub(budget.heap_usage[heap]))),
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
        Some(RenderCreation::manual(RenderDevice::from(device), RenderQueue::new(queue), RenderAdapterInfo::new(info), RenderAdapter::new(adapter), RenderInstance::new(instance)))
    }
    fn default<T: Default>() -> T {
        T::default()
    }

    /// The screen that the window will be on,
    /// chosen as the window's own code chooses it.
    /// There is no window
    /// yet,
    /// but a card can be asked whether it could show one here.
    enum Screen {
        Wayland { display: *mut c_void, close: unsafe extern "C" fn(*mut c_void), _lib: libloading::Library },
        X11 { display: *mut c_void, visual: u64, close: unsafe extern "C" fn(*mut c_void) -> c_int, _lib: libloading::Library },
    }
    impl Screen {
        fn open() -> Option<Self> {
            let set = |n: &str| std::env::var_os(n).is_some_and(|v| !v.is_empty());
            if set("WAYLAND_SOCKET") {
                // That line can be used only once, and the window needs it.
                return None;
            }
            // Safety: these are the documented functions of the system's own libraries.
            unsafe {
                if set("WAYLAND_DISPLAY") {
                    let lib = libloading::Library::new("libwayland-client.so.0").ok()?;
                    let connect = *lib.get::<unsafe extern "C" fn(*const c_char) -> *mut c_void>(b"wl_display_connect\0").ok()?;
                    let close = *lib.get::<unsafe extern "C" fn(*mut c_void)>(b"wl_display_disconnect\0").ok()?;
                    let display = patient(|| connect(std::ptr::null()));
                    return (!display.is_null()).then_some(Screen::Wayland { display, close, _lib: lib });
                }
                if !set("DISPLAY") {
                    return None;
                }
                let lib = libloading::Library::new("libX11.so.6").ok()?;
                let connect = *lib.get::<unsafe extern "C" fn(*const c_char) -> *mut c_void>(b"XOpenDisplay\0").ok()?;
                let close = *lib.get::<unsafe extern "C" fn(*mut c_void) -> c_int>(b"XCloseDisplay\0").ok()?;
                let screen = *lib.get::<unsafe extern "C" fn(*mut c_void) -> c_int>(b"XDefaultScreen\0").ok()?;
                let visual = *lib.get::<unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void>(b"XDefaultVisual\0").ok()?;
                let number = *lib.get::<unsafe extern "C" fn(*mut c_void) -> std::ffi::c_ulong>(b"XVisualIDFromVisual\0").ok()?;
                let display = patient(|| connect(std::ptr::null()));
                if display.is_null() {
                    return None;
                }
                let visual = number(visual(display, screen(display)));
                Some(Screen::X11 { display, visual: visual as u64, close, _lib: lib })
            }
        }
        fn shown_by(&self, entry: &ash::Entry, vk: &ash::Instance, phys: vk::PhysicalDevice) -> bool {
            // The renderer uses the first family of queues, and it has to be able to put pictures into a window.
            unsafe {
                let has = |name: &CStr| vk.enumerate_device_extension_properties(phys).is_ok_and(|v| v.iter().any(|e| e.extension_name_as_c_str() == Ok(name)));
                if !has(ash::khr::swapchain::NAME) {
                    return false;
                }
                let can = |name: &CStr| entry.get_instance_proc_addr(vk.handle(), name.as_ptr()).is_some();
                match self {
                    Screen::Wayland { display, .. } => can(c"vkGetPhysicalDeviceWaylandPresentationSupportKHR") && ash::khr::wayland_surface::Instance::new(entry, vk).get_physical_device_wayland_presentation_support(phys, 0, &mut *(*display).cast()),
                    Screen::X11 { display, visual, .. } => can(c"vkGetPhysicalDeviceXlibPresentationSupportKHR") && ash::khr::xlib_surface::Instance::new(entry, vk).get_physical_device_xlib_presentation_support(phys, 0, &mut *(*display).cast(), *visual as vk::VisualID),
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
        std::ptr::null_mut()
    }
    impl Drop for Screen {
        fn drop(&mut self) {
            // Safety: opened above, and closed only here.
            unsafe {
                match self {
                    Screen::Wayland { display, close, .. } => close(*display),
                    Screen::X11 { display, close, .. } => {
                        close(*display);
                    }
                }
            }
        }
    }
}
