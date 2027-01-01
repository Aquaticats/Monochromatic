//! Starting one project window:
//!  logging,
//!  the project and its language worker,
//!  the window with every binding,
//!  and the event loop until the window closes.

/// Inspection-only hint and diagnostic injection from a JSON file;
///  debug builds only.
#[cfg(debug_assertions)]
use super::inspect;
/// The window,
///  the shared state,
///  and the modules whose bindings are installed at startup.
use super::{
    AppWindow,
    State,
    bind_appearance,
    bind_keys,
    bind_pointer,
    bind_viewport,
    find,
    frame_trace,
    language,
    minimap,
    navigation,
    reload,
    render,
};
/// Source-open errors identify their input instead of exposing an unlabelled I/O failure.
use anyhow::Context;
/// The Language module's handle,
///  and its startup rule.
use ide_app::language::{
    LanguageWorker,
    enter_project_directory,
};
/// The log filter,
///  the subscriber with the helix-lsp bridge,
///  and the writer thread.
use ide_app::logging::{
    self,
    background,
};
/// Explicit startup paths retain one canonical project boundary.
use ide_app::{
    cli::Options,
    workspace::Workspace,
};
/// Toolkit handles bridge owned Rust state to the window.
use slint::{
    ComponentHandle,
    SharedString,
};
/// Callbacks need the same document without cross-thread Arc/Mutex overhead.
use std::{
    cell::RefCell,
    path::Path,
    rc::Rc,
};

/// What:
///  What a person reads when no Wayland desktop is offered.
/// Why:
///  The window speaks Wayland alone,
///  so the program names what it needs and ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_WAYLAND = 'Monochromatic IDE needs a Wayland desktop. It cannot open its window on X11 or without one.';
/// ```
const NO_WAYLAND: &str = "Monochromatic IDE needs a Wayland desktop. \
It cannot open its window on X11 or without one.";

/// What:
///  Success when this window may start language servers,
///  otherwise the reason it starts none.
///       `anyhow::Result<()>` is success without a value,
///  or an error.
/// Why:
///  A debug build started with `IDE_INSPECT_ANNOTATIONS` shows that file's hints and diagnostics.
///  A worker without servers still publishes "no problems" for the displayed text,
///  which would replace the file's diagnostics,
///  so such a window runs without the worker;
///  asking for a language feature explains why.
///      Release builds do not read the variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serversWanted(): void { if (DEBUG && process.env.IDE_INSPECT_ANNOTATIONS) throw new Error('...'); }
/// ```
fn servers_wanted() -> anyhow::Result<()> {
    // `var_os` reads the variable without requiring UTF-8; `is_some` asks whether it is set.
    #[cfg(debug_assertions)]
    if std::env::var_os("IDE_INSPECT_ANNOTATIONS").is_some() {
        anyhow::bail!(
            "this window shows the annotations of IDE_INSPECT_ANNOTATIONS and starts no language server"
        );
    }
    // `Ok(())` reports success without a payload.
    return Ok(());
}

/// What:
///  Start the language worker for a project whose directory is already entered.
///  `Result<LanguageWorker>` is the started handle or the error that keeps language support unavailable.
/// Why:
///  The worker builds the language registry and asks the toolchain,
///  which is more than the first picture needs;
///  the window calls this after its first frame begins instead of before its window exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startLanguageWorker(root: string): LanguageWorker // throws
/// ```
fn start_language_worker(root: &Path) -> anyhow::Result<LanguageWorker> {
    servers_wanted()?;
    return LanguageWorker::new(root);
}

/// Run one project window after display-independent argument parsing has completed.
pub fn run(options: Options) -> anyhow::Result<()> {
    // What: `var_os` reads one variable as an owned OS string, or `None` when it is unset;
    //       `is_some_and` with that closure treats an empty value as unset too.
    // Why: A Wayland desktop offers its display through `WAYLAND_DISPLAY` or `WAYLAND_SOCKET`,
    //      and winit treats neither an absent nor an empty one as a display.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasWayland =
    //   (process.env.WAYLAND_DISPLAY ?? '') !== '' || (process.env.WAYLAND_SOCKET ?? '') !== '';
    // ```
    let has_wayland_display: bool =
        std::env::var_os("WAYLAND_DISPLAY").is_some_and(|value| return !value.is_empty());
    let has_wayland_socket: bool =
        std::env::var_os("WAYLAND_SOCKET").is_some_and(|value| return !value.is_empty());
    if !has_wayland_display && !has_wayland_socket {
        // What: `bail!` ends this function at once with the error message.
        // Why: The window speaks Wayland alone, so a start without it must say what it needs and end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('Monochromatic IDE needs a Wayland desktop. ...');
        // ```
        anyhow::bail!(NO_WAYLAND);
    }
    // What: The writer thread owns standard output, where the log has always gone. `_log_flush` is
    //       bound first, so it is dropped last, after every other value of this function, and waits
    //       briefly for the queued records.
    // Why: The window must never wait for a slow reader of its log, and the shutdown records written
    //      after the window closed must still reach the output (`src/logging/background.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using logFlush = startLogWriter(process.stdout); installLog(filterFromEnv(''), logFlush.writer);
    // ```
    let (log_writer, _log_flush) =
        background::background(std::io::stdout()).context("Cannot start the log writer thread")?;
    // Warnings and errors unless `RUST_LOG` asks for more; helix-lsp's healthy-server records are re-labelled.
    logging::install(logging::filter(""), log_writer, None)?;
    let workspace = Workspace::new(&options.project)?;
    // Helix roots every server at the working directory it reads first, so the project root
    // becomes the working directory before any thread starts or any Helix call is made.
    // What: `enter_project_directory` changes the working directory and keeps its error instead of ending the start.
    // Why: The deferred language start returns that error after the first picture,
    //      so a folder that cannot be entered leaves the window usable and language features give the reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const enteringProjectDirectory = enterProjectDirectory(root);
    // ```
    let entering_project_directory = enter_project_directory(workspace.root());
    let project_root = workspace.root().to_path_buf();
    // Resolve initial-file paths relative to the explicit root, never the caller's ambient cwd.
    let file_path = if let Some(file) = options.file {
        Some(workspace.resolve(&file)?)
    } else {
        None
    };
    // What: if let extracts a present command-line argument without unwrap.
    // Why: A project without an initial file starts empty rather than displaying fabricated source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (path !== undefined) { source = readFile(path); }
    // ```
    let (source, label) = if let Some(path) = &file_path {
        // What: the startup read calls the same owner as every reload, so one wording covers both.
        // Why: A failed open must not silently substitute the fixture,
        //      and the same file must not be described two ways.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [text] = readSourceRegular(path);
        // ```
        let (text, _handle) = ide_app::file_reload::read_source_regular(path)?;
        (text, path.display().to_string())
    } else {
        (String::new(), String::new())
    };
    // What: `RuntimeSource::Embedded(&...)` lends the table compiled into this executable to the
    //       process-wide language runtime; `&` borrows it, and it lives as long as the program.
    // Why: Highlighting reads only these files, never Helix's runtime directories, and it must be
    //      chosen before the reload worker (bound below) prepares the first file. Both calls come
    //      after logging starts so their records are kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runtime.install({ kind: 'embedded', runtime: EMBEDDED_RUNTIME });
    // ```
    ide_app::runtime::install(ide_app::runtime::RuntimeSource::Embedded(
        &crate::embedded_runtime::EMBEDDED_RUNTIME,
    ));
    // Renew this build's parser cache folder, then remove other builds' folders unused for 30 days.
    ide_app::runtime::tidy_cache(&crate::embedded_runtime::EMBEDDED_RUNTIME);
    // The app id must be stamped by the backend before the window below exists.
    crate::launcher::install_backend()?;
    let window = AppWindow::new()?;
    // The launcher has opened the device and recorded its texture size: the window is never larger than that.
    window.set_texture_limit(
        i32::try_from(ide_app::shaped_text::texture_dimension()).unwrap_or(i32::MAX),
    );
    window.set_source_available(file_path.is_some());
    let state = Rc::new(RefCell::new(State::new(&source, file_path)));
    window.set_file_label(SharedString::from(label));
    bind_pointer(&window, &state);
    bind_viewport(&window, &state);
    minimap::bind(&window, &state);
    frame_trace::bind(&window, &state);
    bind_keys(&window, &state);
    // Retain the timer until window shutdown; its Drop also closes and joins the worker.
    let _reload_timer = reload::bind(&window, &state)?;
    bind_appearance(&window, &state);
    // Retain the timer until window shutdown; its Drop also closes and joins the find worker.
    let _find_timer = find::bind(&window, &state)?;
    let (_navigation_timer, navigation_state) =
        navigation::bind_shared(&window, &state, workspace)?;
    // What: `language_root` is the root the deferred worker starts in after the first frame begins,
    //       and `entering_project_directory` is the result of making it the working directory.
    // Why: Building the language registry and asking the toolchain does more than the first picture needs;
    //      the deferred start answers with the directory's error first, as language features used to explain it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const languageRoot = projectRoot;
    // const languageBinding = language.bindAfterFirstFrame(window, state, navigation, root, () => {
    //   enteringProjectDirectory?.throw();
    //   return startLanguageWorker(languageRoot);
    // });
    // ```
    let language_root = project_root.clone();
    let language_binding = language::bind_after_first_frame(
        &window,
        &state,
        &navigation_state,
        &project_root,
        move || {
            entering_project_directory?;
            return start_language_worker(&language_root);
        },
    );
    render(&window, &state);
    // Debug builds started with `IDE_INSPECT_ANNOTATIONS` show that file's hints and diagnostics; see `inspect`.
    // The timer of delayed arrivals, when the file asks for any, lives until the window closes.
    #[cfg(debug_assertions)]
    let _inspection = inspect::inject(&window, &state)?;
    if state.borrow().file_path.is_none() {
        window.invoke_focus_tree();
    }
    window.run()?;
    // The window is gone; stopping servers may take up to about a second without freezing it.
    language_binding.close();
    // What: Ok(()) reports success without a payload; Err would carry a failure.
    // Why: Clean window closure is not a process error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
