//! What:
//!     Opens the graphics card the window is drawn on.
//! Why:
//!     Slint 1.19.1 asks a card for everything it can do.
//!     With a card that has memory of its own,
//!     wgpu then warns that this slows it down
//!     (`MAPPABLE_PRIMARY_BUFFERS`).
//!     This window needs none of the extras,
//!     so it opens the card without them,
//!     as the IDE of this repository does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const openGraphicsCard = async (): Promise<GraphicsCard> => ...;
//! ```

/// What:
///     `WGPUConfiguration::Manual` hands Slint a card that is open already,
///     and `wgpu` is the library that talks to graphics cards,
///     in the version Slint uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gpu = navigator.gpu; // the same library's API in a browser
/// ```
use slint::wgpu_30::{
    WGPUConfiguration,
    wgpu,
};
/// What:
///     A `Future` is a `Promise` that only goes on when someone polls it.
///     `pin!` keeps it in one place in memory while it is polled,
///     `Context` is what it is polled with,
///     and `Waker::noop` is one that wakes nobody.
/// Why:
///     On a desktop wgpu has its answers ready at once,
///     so waiting needs no library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `await`
/// ```
use std::{
    future::Future,
    pin::pin,
    task::{
        Context,
        Poll,
        Waker,
    },
};

/// The variable that picks a card by a part of its name,
/// which every wgpu program listens to.
const NAME_VARIABLE: &str = "WGPU_ADAPTER_NAME";

/// What:
///     Waits for a promise.
///     `F: Future` says that `F` is any kind of promise,
///     and `F::Output` is what it answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await promise;
/// ```
fn wait_for<F: Future>(promise: F) -> F::Output {
    let mut waiting = pin!(promise);
    let mut context: Context<'_> = Context::from_waker(Waker::noop());
    loop {
        // `if let` takes the answer out when there is one.
        if let Poll::Ready(answer) = waiting.as_mut().poll(&mut context) {
            return answer;
        }
        std::thread::yield_now();
    }
}

/// What:
///     The order in which cards are tried:
///     the system's own,
///     with programs that only imitate a card last.
///     The answer is the positions of the cards.
///     `wanted` keeps only cards whose name has this text in it.
/// Why:
///     The system names the card first that the screen hangs on.
///     Copying every picture from another card would cost more than drawing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const orderOf = ({ cards, wanted }: Args): number[] => ...;
/// ```
fn order_of(
    cards: &[(String, wgpu::DeviceType)],
    wanted: Option<&str>,
) -> Vec<usize> {
    let part: String = wanted.unwrap_or_default().to_lowercase();
    let mut order: Vec<usize> = Vec::new();
    // Cards that are only the processor come last.
    let mut software: Vec<usize> = Vec::new();
    for (position, (name, kind)) in cards.iter().enumerate() {
        // Every text contains the empty one.
        if !name.to_lowercase().contains(&part) {
            continue;
        }
        if *kind == wgpu::DeviceType::Cpu {
            software.push(position);
        } else {
            order.push(position);
        }
    }
    order.extend(software);
    return order;
}

/// What:
///     Opens the first card that answers,
///     and describes it to Slint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openGraphicsCard = async (): Promise<Configuration> => ...; // throws when there is no card
/// ```
pub fn open_graphics_card() -> anyhow::Result<WGPUConfiguration> {
    let mut description = wgpu::InstanceDescriptor::new_without_display_handle();
    description.backends = wgpu::Backends::VULKAN;
    let instance: wgpu::Instance = wgpu::Instance::new(description);
    let adapters: Vec<wgpu::Adapter> =
        wait_for(instance.enumerate_adapters(wgpu::Backends::VULKAN));
    let mut cards: Vec<(String, wgpu::DeviceType)> = Vec::new();
    for adapter in &adapters {
        let facts: wgpu::AdapterInfo = adapter.get_info();
        cards.push((facts.name, facts.device_type));
    }
    // `var` reads an environment variable; `ok` turns "not set" into `None`.
    let wanted: Option<String> = std::env::var(NAME_VARIABLE).ok();
    for position in order_of(&cards, wanted.as_deref()) {
        let adapter: wgpu::Adapter = adapters[position].clone();
        let request: wgpu::DeviceDescriptor<'_> = wgpu::DeviceDescriptor {
            label: Some("system monitor"),
            // The usual limits, with pictures as large as the card can: a window can be wider than 2,048 dots.
            required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            // `..` takes everything else from the defaults, which ask for no extras.
            ..wgpu::DeviceDescriptor::default()
        };
        match wait_for(adapter.request_device(&request)) {
            Ok((device, queue)) => {
                tracing::info!(card = cards[position].0, "the window is drawn on this card");
                // What: `Box::leak` keeps one more handle of each until the program ends.
                // Why: Slint lets go of the last ones while the thread's own values are being cleaned up,
                //      and wgpu reads one of those values when a device goes away. The IDE does the same.
                Box::leak(Box::new((
                    instance.clone(),
                    adapter.clone(),
                    device.clone(),
                    queue.clone(),
                )));
                return Ok(WGPUConfiguration::Manual {
                    instance,
                    adapter,
                    device,
                    queue,
                });
            }
            Err(error) => {
                tracing::warn!(card = cards[position].0, %error, "a graphics card could not be opened");
            }
        }
    }
    // `bail!` leaves the function with an error.
    anyhow::bail!("No graphics card with a Vulkan driver answered. Cards found: {cards:?}");
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "gpu_device_tests.rs"]
mod tests;
