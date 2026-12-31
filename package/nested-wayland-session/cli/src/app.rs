//! Program orchestration:
//!  build the event loop,
//!  wire every source,
//!  spawn the client,
//! and run until it exits.
//!
//! `run` is the whole-program entry the binary calls.
//!  It stays deliberately thin:
//!  each subsystem (backend,
//!  state,
//!  child,
//!  rendering,
//!  per-event handling) lives in its own module,
//!  and this file only connects them and owns the event loop.

/// What:
///      Grouped `use` of the shared-memory import trait,
///  the winit event enum,
///  the event loop,
///  and the display.
/// Why:
///       `run` and `handle_winit_event` reference these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ImportMemWl, WinitEvent, EventLoop, Display } from "smithay";
/// ```
use smithay::{
    backend::{
        renderer::ImportMemWl,
        winit::WinitEvent,
    },
    reexports::{
        calloop::EventLoop,
        wayland_server::Display,
    },
};

/// What:
///      `use anyhow::{Context, Result};`.
///  Error helpers.
/// Why:
///       `run` returns `Result<i32>` and annotates setup failures.
use anyhow::{
    Context,
    Result,
};

/// What:
///      Grouped `use` of our own modules' items.
/// Why:
///       `run` calls into backend,
///  child,
///  state,
///  and the xdg-shell reconfigure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { initBackend } from "./backend"; import { spawnChild, ... } from "./child"; ...
/// ```
use crate::{
    appearance_portal::{
        AppearancePortal,
        PortalStart,
    },
    backend::init_backend,
    backend_headless::init_headless_backend,
    backend_select::{
        BackendKind,
        ParentEnvironment,
        select_backend,
    },
    child::{
        register_exit_poll,
        spawn_child,
    },
    cli::Config,
    control,
    launcher_listen::LauncherLog,
    lazy_error_text::failed_error,
    plasma_services::PlasmaServices,
    private_bus::PrivateBus,
    render::redraw,
    state::Compositor,
    systemd::Isolation,
};

/// Shares the one private bus between the portal,
///  the listener,
///  and the compositor state.
use std::sync::{
    Arc,
    Mutex,
};

/// Records which backend the session runs on.
use tracing::info;

/// Build everything,
///  spawn the hosted client,
///  and run the event loop to completion.
///
/// What:
///      `pub fn run(config: Config) -> Result<i32>`.
///  Consumes the parsed config,
///           returns the hosted client's exit code (or an error if setup failed).
/// Why:
///       The single top-level function the binary invokes;
///  returning the code lets `main` propagate it to the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(config: Config): number { ... }
/// ```
///
/// @example
/// ```ts
/// const code = run(parseArgs(argv));
/// ```
pub fn run(config: Config) -> Result<i32> {
    // What:     Resolve the chosen input method's programs before any display or event loop.
    // Why:      A missing fcitx or Pinyin fails with one sentence and starts nothing,
    //           not even a window or a backend.
    let input_method_programs = match config.input_method {
        Some(choice) => Some((
            choice,
            crate::input_method_environment::find_programs(choice).map_err(anyhow::Error::msg)?,
        )),
        None => None,
    };

    // What:     `let mut event_loop: EventLoop<Compositor> = EventLoop::try_new()
    //           .context("creating the calloop event loop")?;`. Creates the loop whose
    //           shared data type is `Compositor`. `mut` because sources are registered
    //           against it. `.context(msg)?` turns a failure into a clean error.
    // Why:      The single event loop drives Wayland clients, winit, the child poll, and
    //           (later) the control socket.
    let mut event_loop: EventLoop<'static, Compositor> =
        EventLoop::try_new().context("creating the calloop event loop")?;

    // What:     `let display: Display<Compositor> = Display::new().context(...)?;`. Creates
    //           the wayland-server display, parameterised by our state type.
    // Why:      Owns all client connections and protocol globals.
    let display: Display<Compositor> = Display::new().context("creating the Wayland display")?;

    // What:     `let display_handle = display.handle();`. A cheap clone of the display's
    //           control handle, taken before the display is moved into the state.
    // Why:      Backend init needs it to register the output and dmabuf globals.
    let display_handle = display.handle();

    // What:     `select_backend(config.headless, ..)` picks the backend: the nested winit window,
    //           unless `--headless` was given. Nested builds the winit backend and returns its
    //           event source; headless builds the surfaceless renderer and has no such source.
    // Why:      Set up the GPU rendering path before constructing the state. A missing parent
    //           display never selects headless; the nested start then fails naming the flag.
    let choice = select_backend(config.headless, ParentEnvironment::from_process());
    if choice.ignored_parent_display {
        info!("headless: a parent display is set and stays unused; no window appears on it");
    }
    let (pieces, winit) = match choice.kind {
        BackendKind::NestedWinit => {
            let (pieces, winit) = init_backend(&display_handle, &config)?;
            (pieces, Some(winit))
        }
        BackendKind::Headless => (init_headless_backend(&display_handle, &config)?, None),
    };

    // What:     `let mut state = Compositor::new(&mut event_loop, display, pieces);`.
    //           Construct the full state, consuming the display and backend pieces.
    // Why:      Produce the value the event loop carries.
    let mut state = Compositor::new(&mut event_loop, display, pieces)?;

    // What:     `let shm_formats = state.backend.renderer().shm_formats();`. Ask the GLES
    //           renderer which shared-memory formats it supports (method from the
    //           `ImportMemWl` trait). Borrows the backend only for this statement.
    // Why:      Advertise exactly those formats so any shm client (e.g. a cursor theme)
    //           uses a format the renderer can upload.
    let shm_formats = state.backend.renderer().shm_formats();

    // What:     `state.shm_state.update_formats(shm_formats);`. Store the format list.
    // Why:      Complete the shm advertisement.
    state.shm_state.update_formats(shm_formats);

    // What:     `let loop_handle = event_loop.handle();`. A handle for registering more
    //           sources.
    // Why:      Used to insert the winit source and the exit poll.
    let loop_handle = event_loop.handle();

    // What:     `loop_handle.insert_source(winit, |event, _, state| { handle_winit_event(
    //           event, state); }).map_err(|err| anyhow::anyhow!(...))?;`. Registers the
    //           winit event source. The closure receives each `WinitEvent`, ignored
    //           metadata (`_`), and `&mut Compositor`. `.map_err(...)?` converts a
    //           registration error into `anyhow`.
    // Why:      Route resize / redraw / close events into the compositor.
    if let Some(winit_source) = winit {
        let inserted = loop_handle.insert_source(winit_source, on_winit_event);
        failed_error(inserted, "registering the winit source failed")?;
    }

    // What:     `if let Some(socket_path) = &config.control_socket { control::start(
    //           &loop_handle, socket_path)?; }`. When a control socket was requested, bind
    //           it and spawn the control thread; `?` propagates a bind failure.
    // Why:      Enable the screenshot/input/resize control API only when asked.
    if let Some(socket_path) = &config.control_socket {
        control::start(&loop_handle, socket_path)?;
    }

    // What:     `register_exit_poll(&loop_handle);`. Insert the periodic child-exit poll.
    // Why:      Stop the loop when the hosted client exits.
    register_exit_poll(&loop_handle);

    // What:     Make the private HOME and XDG folders before the bus starts.
    // Why:      D-Bus activation needs the service entry to carry those folders.
    let mut input_method_environment = match input_method_programs.as_ref() {
        Some((input_choice, _programs)) => {
            let runtime_directory = std::env::var_os("XDG_RUNTIME_DIR")
                .map(std::path::PathBuf::from)
                .context(
                    "XDG_RUNTIME_DIR is not set; the input method's private folders need the per-user runtime directory",
                )?;
            Some(
                crate::input_method_environment::create_environment(
                    &runtime_directory,
                    *input_choice,
                )
                .map_err(anyhow::Error::msg)?,
            )
        }
        None => None,
    };

    // What:     `let private_bus = if ... { Some(Arc::new(PrivateBus::start()?)) } else { None };`.
    //           Starts one private session bus when either option needs one.
    // Why:      The appearance portal and the taskbar listener share this bus,
    //           so the compositor starts only one `dbus-daemon`.
    let private_bus = if let (Some((_choice, programs)), Some(environment)) = (
        input_method_programs.as_ref(),
        input_method_environment.as_ref(),
    ) {
        let exec_line = crate::input_method::fcitx_service_exec(environment, programs);
        Some(Arc::new(
            PrivateBus::start_with_fcitx_service(&exec_line)
                .context("starting the private session bus for the input method")?,
        ))
    } else if config.color_scheme.is_some()
        || config.accent_color.is_some()
        || config.launcher_log
        || config.accessibility
        || config.screen_reader.is_some()
        || config.notifications.serves_notifications()
    {
        Some(Arc::new(
            PrivateBus::start().context("starting the private session bus")?,
        ))
    } else {
        None
    };

    // Serve deterministic appearance on that bus only when `--color-scheme` or `--accent-color` was requested.
    let appearance_portal = if config.color_scheme.is_some() || config.accent_color.is_some() {
        let bus = private_bus
            .as_ref()
            .map(Arc::clone)
            .context("the private session bus is missing for the appearance portal")?;
        Some(
            AppearancePortal::serve(PortalStart {
                color_scheme: config.color_scheme,
                accent_color: config.accent_color,
                bus,
            })
            .context("starting isolated nested appearance")?,
        )
    } else {
        None
    };

    // Serve the fake notification and job services only when `--notifications` asked for them.
    let notifications = match private_bus.as_ref() {
        Some(bus) => PlasmaServices::start(config.notifications, Arc::clone(bus), state.start_time)
            .context("starting the private notification services")?,
        None => None,
    };

    // The listener records taskbar progress for as long as the bus runs, so every bus has one.
    let launcher = match private_bus.as_ref() {
        Some(bus) => Some(
            LauncherLog::start(bus, state.start_time)
                .context("starting the taskbar progress listener")?,
        ),
        None => None,
    };

    // What:     `.as_ref()` borrows the optional bus; `.map(...)` reads its address when
    //           present; `.to_owned()` copies that borrowed text into an owned `String`.
    // Why:      The bus moves into the state next, and the child spawn below borrows the
    //           whole state mutably, so the address must not keep borrowing the bus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const privateBusAddress = privateBus?.address();
    // ```
    let private_bus_address = private_bus.as_ref().map(address_of_bus);

    // Keep the portal, bus, and listener reachable from control commands for the whole session.
    let wants_accessibility = config.accessibility || config.screen_reader.is_some();
    state.a11y = match (wants_accessibility, private_bus.as_ref()) {
        (true, Some(bus)) => Some(Arc::new(Mutex::new(
            crate::a11y_service::A11yService::start(Arc::clone(bus))
                .context("starting the private accessibility bus")?,
        ))),
        _ => None,
    };
    // What:     `state.a11y.as_ref().map(...)` reads the private accessibility bus address into
    //           an owned `String`.
    // Why:      The hosted client receives it as `AT_SPI_BUS_ADDRESS`,
    //  and the borrow ends before `spawn_child` takes the state mutably.
    let accessibility_bus_address = state.a11y.as_ref().map(accessibility_address_of);
    state.accessibility_bus_address = accessibility_bus_address.clone();

    state.appearance_portal = appearance_portal;
    state.notifications = notifications;
    state.private_bus = private_bus;
    state.launcher = launcher;

    // What:     Register the text-input-v3 globals and start fcitx beside the hosted program.
    // Why:      The globals must exist before fcitx connects, and the private bus and folders
    //           keep the owner's fcitx session untouched.
    if let Some((input_choice, programs)) = input_method_programs.as_ref() {
        state.enable_input_method();
        let bus = state
            .private_bus
            .as_ref()
            .context("the private session bus is missing for the input method")?;
        let environment = input_method_environment
            .take()
            .context("the private input method environment is missing")?;
        let socket_name = state.socket_name.to_string_lossy().into_owned();
        let session = crate::input_method::start(
            *input_choice,
            programs,
            environment,
            bus,
            &socket_name,
            &mut state.display_handle,
        )
        .context("starting the input method")?;
        state.input_method = Some(session);
    }

    if config.screen_reader.is_some() {
        let accessibility = state
            .a11y
            .as_ref()
            .cloned()
            .context("the accessibility service is missing for the screen reader")?;
        let session_bus = state
            .private_bus
            .as_ref()
            .cloned()
            .context("the private session bus is missing for the screen reader")?;
        let runtime_directory = std::env::var_os("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .context(
                "XDG_RUNTIME_DIR is not set; the screen reader needs the per-user runtime directory",
            )?;
        let wayland_socket = runtime_directory.join(&state.socket_name);
        let start = crate::screen_reader::ScreenReaderStart {
            runtime_directory: &runtime_directory,
            wayland_socket: &wayland_socket,
            session_bus_directory: session_bus.directory(),
            session_bus_address: session_bus.address(),
            accessibility,
            settings_file: config.screen_reader_settings.as_deref(),
            audible_voice: config.screen_reader_audible_voice,
        };
        state.screen_reader = Some(
            crate::screen_reader::ScreenReader::start(start)
                .context("starting the Orca screen reader")?,
        );
        crate::control_speech::register(&loop_handle);
        if let Some(port) = config.at_driver_port {
            state.at_driver = Some(
                crate::at_driver::AtDriver::start(&loop_handle, port)
                    .context("starting the AT Driver endpoint")?,
            );
        }
    }

    // What:     `let isolation = Isolation { enabled: config.isolate, cpu_quota_percent:
    //           config.app_cpu_quota, cpu_weight: config.app_cpu_weight };`. Assemble the
    //           CPU-isolation settings from the parsed config.
    // Why:      Passed to `spawn_child`, which isolates the app under systemd or degrades.
    // What:     Announce the configured key repeat pair to every client that will connect.
    // Why:      Wayland clients generate key repeat themselves from `wl_keyboard.repeat_info`.
    if (config.repeat_rate, config.repeat_delay) != state.repeat_info {
        if let Some(keyboard) = state.seat.get_keyboard() {
            keyboard.change_repeat_info(config.repeat_rate, config.repeat_delay);
        }
        state.repeat_info = (config.repeat_rate, config.repeat_delay);
    }

    // Launch client on nested Wayland socket and private appearance and accessibility buses when configured.
    // A screen reader session queues the child for the startup timer instead,
    // because Orca's Gdk startup needs the compositor event loop running.
    let isolation = Isolation {
        enabled: config.isolate,
        cpu_quota_percent: config.app_cpu_quota,
        cpu_weight: config.app_cpu_weight,
        memory_max: config.app_memory_max.clone(),
        tasks_max: config.app_tasks_max,
    };
    if config.screen_reader.is_some() || config.input_method.is_some() {
        state.pending_hosted_child = Some(crate::screen_reader_startup::PendingHostedChild {
            command: config.child_command.clone(),
            isolation,
            session_bus_address: private_bus_address,
            accessibility_bus_address,
        });
        if config.screen_reader.is_some() {
            crate::screen_reader_startup::register(&loop_handle);
        } else {
            crate::input_method_startup::register(&loop_handle);
        }
    } else {
        spawn_child(
            &mut state,
            &config.child_command,
            &isolation,
            private_bus_address.as_deref(),
            accessibility_bus_address.as_deref(),
        )?;
    }

    // What:     Register the fallback pacing timer, lending the loop handle and the state.
    // Why:      A locked or hidden parent window stops delivering redraws; the hosted client
    //           must keep receiving frame callbacks so screenshots show its current frame.
    crate::frame_pacing::register(&loop_handle, &mut state);

    // What:     `state.backend.window().request_redraw();`. Kick off the first frame.
    // Why:      Rendering is self-sustaining after the first request, but something has
    //           to request the initial one.
    state.backend.window().request_redraw();

    // What: Run the event loop and flush protocol replies after each dispatch cycle.
    // Why: Registry, configure, clipboard, and input delivery must not wait for GPU redraws.
    let outcome = event_loop.run(None, &mut state, flush_after_dispatch);

    // What:     Return the failure an event-source callback stored, before the loop's own result.
    // Why:      A callback that failed stopped the loop on purpose, so its error is the cause.
    if let Some(error) = state.fatal_error.take() {
        return Err(error);
    }
    outcome.context("event loop failed")?;

    // What:     `Ok(state.child_exit_code.unwrap_or(0))`. Return the recorded child code,
    //           or 0 if the loop stopped for another reason. Tail expression.
    // Why:      Propagate the hosted app's exit status as our own.
    return Ok(state.child_exit_code.unwrap_or(0));
}

/// Dispatch one winit event:
///  resize the output,
///  redraw,
///  or stop on close.
///
/// What:
///      `fn on_winit_event(event: WinitEvent, _metadata: &mut (), state: &mut Compositor)`.
///  The event-loop callback of the winit source.
///  The unit-typed `_metadata` is the source's per-event metadata slot,
///  which the winit source leaves empty.
/// Why:
///       The loop takes a callable with this signature;
///  naming the function replaces a closure that only forwarded to `handle_winit_event`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onWinitEvent(event, _metadata, state) { handleWinitEvent(event, state); }
/// ```
fn on_winit_event(
    event: WinitEvent,
    _metadata: &mut (),
    state: &mut Compositor,
) {
    handle_winit_event(event, state);
}

/// What:
///      `fn address_of_bus(bus: &Arc<PrivateBus>) -> String`.
///  The private bus's address as an owned `String`.
/// Why:
///       `Option::map` takes it by path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addressOfBus = (bus: PrivateBus): string => bus.address();
/// ```
fn address_of_bus(bus: &Arc<PrivateBus>) -> String {
    return bus.address().to_owned();
}

/// What:
///      `fn accessibility_address_of(service: &Arc<Mutex<A11yService>>) -> String`.
///  The private accessibility bus address as an owned `String`.
/// Why:
///       `Option::map` takes it by path instead of a closure;
///  the shared service is locked for this one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accessibilityAddressOf = (service: A11yService): string => service.accessibilityAddress();
/// ```
fn accessibility_address_of(service: &Arc<Mutex<crate::a11y_service::A11yService>>) -> String {
    let guard = service
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    return guard.accessibility_address().to_owned();
}

/// What:
///      `fn flush_after_dispatch(current: &mut Compositor)`.
///  Flush protocol replies after one event-loop dispatch cycle.
/// Why:
///       `EventLoop::run` takes it by path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flushAfterDispatch(current: Compositor) { finishDispatch(current.displayHandle); }
/// ```
fn flush_after_dispatch(current: &mut Compositor) {
    crate::protocol_flush::finish_dispatch(&mut current.display_handle);
}

/// What:
///      `fn handle_winit_event(event: WinitEvent, state: &mut Compositor)`.
///  Private per-event handler.
/// Why:
///       Keep the event match out of `run` so `run` reads as pure orchestration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleWinitEvent(event, state) { ... }
/// ```
fn handle_winit_event(
    event: WinitEvent,
    state: &mut Compositor,
) {
    // What:     `match event { ... }`. Match the winit event enum. Only the variants the
    //           fixture cares about are handled; `_ => {}` ignores the rest (including
    //           `Input`, since the fixture injects its own input via the control API).
    // Why:      React to the parent window being resized or closed, and to redraw ticks.
    match event {
        WinitEvent::Resized {
            size,
            ..
        } => {
            // What:     `WinitEvent::Resized { size, .. }` binds the new framebuffer size and
            //           ignores the other field (`..`), the parent output's scale.
            // Why:      The parent changed the nested window's size. `parent_resized` keeps
            //           the logical size through the parent's rounding and follows a real
            //           change at the current nested scale. The parent's own scale is never
            //           adopted, so the nested scale stays what `--scale` and `scale` set.
            crate::screen::parent_resized(state, size);
        }
        WinitEvent::Redraw => {
            // What:     `redraw(state)`. Composite and present one frame; a failure ends the session.
            // Why:      A redraw was requested (by us or the parent).
            if let Err(error) = redraw(state) {
                state.fail(error);
            }
        }
        WinitEvent::CloseRequested => {
            // What:     Ask the child module what closing the window should do and follow
            //           the answer: request graceful client shutdown while a child lives,
            //           otherwise stop the loop.
            // Why:      Stopping the loop with a live child dropped its handle without
            //           killing it, leaving the hosted app and its wrapper running.
            match crate::child::window_close_action(state.child.is_some()) {
                crate::child::WindowCloseAction::RequestShutdown => {
                    crate::child::request_hosted_client_shutdown(state);
                }
                crate::child::WindowCloseAction::StopLoop => {
                    state.loop_signal.stop();
                }
            }
        }
        _ => {}
    }
}
