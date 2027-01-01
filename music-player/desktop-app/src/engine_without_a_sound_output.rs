//! A running engine with no sound output,
//! for a window test of the whole player.
//!
//! What:
//! `Engine::spawn_without_a_sound_output` starts the real engine worker with its cache under the test profile
//! and an output opener that refuses every time.
//! Why:
//! the binary's window tests need the real engine and its file watcher,
//! while the workstation and a rented machine have no sound server for a test to hold.

/// Import the engine whose constructor this file adds.
/// What:
///     `Engine` is the public handle that sends commands and owns the worker thread.
/// Why:
///     This file adds one constructor to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Engine } from './engine';
/// ```
use super::Engine;
/// Import the shared relay of updates.
/// What:
///     `UpdateRelay` carries each update from the worker to the caller's callback.
/// Why:
///     The engine constructor takes the relay already built.
use super::UpdateRelay;
/// Import the shared source of updates.
/// What:
///     `Update` is what the engine tells the window.
/// Why:
///     The opener takes the caller's callback,
/// which receives updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Update } from './command';
/// ```
use crate::command::Update;
/// Import the player's error type.
/// What:
///     `PlayerError::Audio` is how an output opener explains a refusal.
/// Why:
///     This helper's opener refuses with that error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from './error';
/// ```
use crate::error::PlayerError;
/// Import the cache handle.
/// What:
///     `CacheHandle::open_with_events` opens the engine's peak cache with a sink for its events.
/// Why:
///     The test's profile folder keeps the cache away from the person's saved levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from './peakcache';
/// ```
use crate::peakcache::CacheHandle;
/// A thread-priority step that does nothing,
/// for an engine whose output never opens.
/// What:
///     `leave_the_thread_as_it_is` is the callable half of the audio setup.
/// Why:
///     A test thread is never raised to a decode priority.
fn leave_the_thread_as_it_is() {}

/// What:
///     `refuse_to_open` answers every attempt to open a sound output with the test's error.
/// Why:
///     A window test has no sound server,
///     and the engine's opener takes a named function in place of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseToOpen(_worker: Thread): SoundOutput { throw new Error("no sound output in this test"); }
/// ```
fn refuse_to_open(
    _worker: std::thread::Thread
) -> Result<Box<dyn monochromatic_sound_engine::SoundOutput>, monochromatic_sound_engine::OutputError>
{
    return Err(monochromatic_sound_engine::OutputError::from(
        PlayerError::Audio("no sound output in this test".to_string()),
    ));
}

/// Methods of `Engine` that build a worker for a window test.
impl Engine {
    /// Start the real engine worker with its cache under the test profile and an output opener that always refuses.
    /// What:
    ///     `on_update` receives every update the worker emits.
    /// Why:
    ///     A window test wired to this engine exercises the real controller,
    /// file watcher and command channel without needing a sound server.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static spawnWithoutASoundOutput(onUpdate: (update: Update) => void): Engine
    /// ```
    #[doc(hidden)]
    pub fn spawn_without_a_sound_output<F>(on_update: F) -> Engine
    where
        F: Fn(Update) + Send + 'static,
    {
        let open: monochromatic_sound_engine::OpenSoundOutput = std::sync::Arc::new(refuse_to_open);
        let setup_audio: super::AudioSetup = (leave_the_thread_as_it_is, open);
        let updates: std::sync::Arc<UpdateRelay> =
            std::sync::Arc::new(UpdateRelay::new(Box::new(on_update)));
        let app_volume = crate::app_volume::AppVolumeTarget::full();
        let cache =
            CacheHandle::open_with_events(crate::peakcache_events::noop_keystore_notice_sink());
        return Engine::spawn_with_relay(cache, setup_audio, updates, app_volume, None, None);
    }
}
