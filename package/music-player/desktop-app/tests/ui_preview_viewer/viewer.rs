//! What:
//!     `viewer.rs` draws or shows one exported `.slint` window with the same Slint fork the desktop player is built with.
//! Why:
//!     The player's markup uses the fork's `font-variations` property (D218),
//!     while the released `slint-viewer` 1.19.1 rejects it.
//!     Building this viewer from the package's `slint-interpreter` and `i-slint-compiler` dev-dependencies
//!     takes their revision from `rust-catalog.toml`'s `[catalogs.slint-fork]` table,
//!     the same one place the player's own Cargo.lock revision comes from.

/// Import the error macro and the context trait.
/// What:
///     `anyhow` turns many error types into one boxed error value;
///     `bail!` returns an error at once and `Context` adds a sentence to a failed result.
/// Why:
///     The viewer reports a human-readable reason when parsing,
/// compiling or writing fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("...");
/// ```
use anyhow::{
    Context,
    Result,
    bail,
};
/// Import the derive parser of `clap`.
/// What:
///     `clap` is the Rust command-line parser the player already uses;
///     `Parser` lets a struct's fields declare the accepted flags and positional arguments.
/// Why:
///     The viewer accepts the same option names the preview headers and the screenshot task use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from "commander";
/// ```
use clap::Parser;
/// Import the compiler's component selection,
/// source path,
/// and first-poll helper.
/// What:
///     `i_slint_compiler` is Slint's markup compiler.
///     `ComponentSelection` chooses which exported component to compile,
///     `SourcePath` names the project root,
///     and `poll_ready` drives the compiler future once.
/// Why:
///     The viewer picks `--component` by name and reads the project file from `--project-root`
///     from the same fork revision as the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentSelection, SourcePath, pollReady } from "i-slint-compiler";
/// ```
use i_slint_compiler::ComponentSelection;
/// Import the compiler's source path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string path
/// ```
use i_slint_compiler::source_path::SourcePath;
/// Import the in-memory minimal software window and its repaint-buffer mode.
/// What:
///     `MinimalSoftwareWindow` is a window adapter that draws through Slint's software renderer into a pixel buffer;
///     `RepaintBufferType::NewBuffer` asks for a fresh buffer on each draw.
/// Why:
///     The screenshot option needs a headless window with a working `take_snapshot` on every CI machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MinimalSoftwareWindow, RepaintBufferType } from "slint/platform/software_renderer";
/// ```
use slint::platform::software_renderer::{
    MinimalSoftwareWindow,
    RepaintBufferType,
};
/// Import the Slint platform trait,
/// error type,
/// and window adapter trait.
/// What:
///     `Platform` is the interface Slint asks for windows;
///     `WindowAdapter` is the window's interface;
///     `PlatformError` is the error those calls return.
/// Why:
///     The screenshot path installs a headless software-rendered platform of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Platform, PlatformError, WindowAdapter } from "slint/platform";
/// ```
use slint::platform::{
    Platform,
    PlatformError,
    WindowAdapter,
};
/// Import the interpreter compiler,
/// component handle trait,
/// and backend selector.
/// What:
///     `Compiler` compiles `.slint` markup at run time,
///     `ComponentHandle` gives `show`,
/// `run` and `window`,
///     and `BackendSelector` selects the windowing backend for an interactive preview.
/// Why:
///     The viewer has no generated Rust for the preview files;
/// it instantiates their markup through the interpreter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Compiler, ComponentHandle, BackendSelector } from "slint-interpreter";
/// ```
use slint_interpreter::{
    BackendSelector,
    Compiler,
    ComponentHandle,
};
/// Import `OsString` for command-line words.
/// What:
///     `OsString` is an owned platform-native command-line string;
///     `String` is its UTF-8 sibling.
/// Why:
///     `clap` accepts native argument words from the program's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string
/// ```
use std::ffi::OsString;
/// Import owned filesystem paths.
/// What:
///     `PathBuf` owns a path;
/// `&Path` borrows one.
/// Why:
///     Parsed option values live for the whole `run` call and are passed on to the compiler and image writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import counted shared pointers.
/// What:
///     `Rc` shares an object between several owners on one thread;
///     its siblings `Box` owns one value and `Arc` shares across threads.
/// Why:
///     Slint's platform and the viewer both need the same headless software window on one thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shared object reference
/// ```
use std::rc::Rc;

/// The command line of the preview viewer.
/// What:
///     `Arguments` records the project root,
/// component name,
/// screenshot path,
/// picture size and markup path.
/// Why:
///     `clap` turns these fields into the flags documented in the preview headers and the screenshot task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arguments = {
///   projectRoot?: string;
///   component?: string;
///   screenshot?: string;
///   size?: string;
///   path: string;
/// };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "ui_preview",
    about = "Draw or show one window of a .slint file with the player's Slint copy"
)]
struct Arguments {
    /// What:
    /// the folder holding `slint-project.json`.
    /// Why:
    /// the project file names the Slint edition,
    /// fonts and style the markup expects.
    #[arg(long)]
    project_root: Option<PathBuf>,
    /// What:
    /// the exported component to draw or show.
    /// Why:
    /// a preview file exports many windows by name.
    #[arg(long)]
    component: Option<String>,
    /// What:
    /// the PNG file to write and exit.
    /// Why:
    /// the screenshot task and agents need a picture with no display server.
    #[arg(long)]
    screenshot: Option<PathBuf>,
    /// What:
    /// the requested picture size as `WIDTHxHEIGHT` in logical pixels.
    /// Why:
    /// the screenshot target lets callers choose a window width and height.
    #[arg(long, requires = "screenshot")]
    size: Option<String>,
    /// What:
    /// the `.slint` file or project file to compile.
    /// Why:
    /// the markup and project entry point determine the window content.
    path: PathBuf,
}

/// Run the viewer from an argument iterator.
/// What:
///     `run_from_arguments` parses the command line with `clap` and carries out its request.
/// Why:
///     The example's `main` and the integration test reach the same command-line path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runFromArguments(args: string[]): void {
///   run(Arguments.parse(args));
/// }
/// ```
pub fn run_from_arguments<I, T>(arguments: I) -> Result<()>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    // What: `Arguments::parse_from` turns the argument words into the fields of `Arguments`.
    // Why: The same parser serves the example binary and the test's forwarded words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = Arguments.parse(args);
    // ```
    let parsed: Arguments = Arguments::parse_from(arguments);
    // What: Hand the parsed arguments to the run function and return its result.
    // Why: `run` chooses the screenshot or interactive path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return run(parsed);
    // ```
    return run(parsed);
}

/// Carry out one parsed viewer request.
/// What:
///     `run` compiles the markup,
/// then either draws a PNG or shows the selected window.
/// Why:
///     Both paths share the compiler setup and component lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(args: Arguments): void {
///   if (args.screenshot !== undefined) renderScreenshot(args);
///   else showWindow(args);
/// }
/// ```
fn run(arguments: Arguments) -> Result<()> {
    // What: Choose the screenshot path only when `--screenshot` was given.
    // Why: Without it the user wants an interactive window driven by the normal backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (arguments.screenshot !== undefined) return renderScreenshot(arguments);
    // ```
    if arguments.screenshot.is_some() {
        return render_screenshot(&arguments);
    }
    // What: Show the window interactively when no screenshot was requested.
    // Why: People open preview windows with the same viewer command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return show_window(&arguments);
    // ```
    return show_window(&arguments);
}

/// Compile the markup named by the arguments.
/// What:
///     `compile` sets the project root and component selection,
/// compiles the file at first poll,
///     prints every diagnostic,
/// and refuses errors.
/// Why:
///     The project root supplies the edition and bundled font;
/// diagnostics belong on stderr;
/// an error stops before drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compile(args: Arguments): CompilationResult {
///   const compiler = new Compiler();
///   if (args.projectRoot) compiler.setProjectRoot(args.projectRoot);
///   compiler.config.componentsToGenerate = args.component ? Named(args.component) : LastExported;
///   const result = pollReady(compiler.buildFromPath(args.path));
///   result.printDiagnostics();
///   if (result.hasErrors()) throw new Error("Slint compilation failed");
///   return result;
/// }
/// ```
fn compile(arguments: &Arguments) -> Result<slint_interpreter::CompilationResult> {
    // What: Start a fresh run-time Slint compiler.
    // Why: Each viewer run compiles from the requested file and does not share stale compilation state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compiler = new Compiler();
    // ```
    let mut compiler: Compiler = Compiler::new();
    // What: Set the compiler's project root when `--project-root` was passed.
    // Why: Slint reads slint-project.json from that root for the edition, bundled font and style.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (arguments.projectRoot !== undefined) compiler.setProjectRoot(SourcePath.new(arguments.projectRoot));
    // ```
    if let Some(root) = &arguments.project_root {
        // What: Wrap the root path in Slint's SourcePath type.
        // Why: The compiler API takes a SourcePath rather than a plain PathBuf.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sourceRoot = SourcePath.new(root);
        // ```
        let source_root: SourcePath = SourcePath::new(root);
        // What: Install the project root on the compiler.
        // Why: The build call then applies the project file's settings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compiler.setProjectRoot(sourceRoot);
        // ```
        compiler.set_project_root(Some(source_root), i_slint_core::InternalToken);
    }
    // What: Choose the exported component requested by `--component`, or the last exported one otherwise.
    // Why: Preview files export many windows and the command selects one by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selection = arguments.component !== undefined ? ComponentSelection.Named(arguments.component) : ComponentSelection.LastExported;
    // ```
    let selection: ComponentSelection = match &arguments.component {
        Some(name) => ComponentSelection::Named(name.clone()),
        None => ComponentSelection::LastExported,
    };
    // What: Write Slint's preview configuration through the interpreter's internal handle.
    // Why: `is_preview` matches the released viewer's preview compile mode and `components_to_generate` selects the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = compiler.compilerConfiguration();
    // config.componentsToGenerate = selection;
    // config.isPreview = true;
    // ```
    let configuration = compiler.compiler_configuration(i_slint_core::InternalToken);
    // What: Keep only the selected exported component in the generated unit.
    // Why: Compiling every exported component of a large preview file is unnecessary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.componentsToGenerate = selection;
    // ```
    configuration.components_to_generate = selection;
    // What: Mark the compile as a preview compile.
    // Why: The released viewer sets this mode for preview markup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // configuration.isPreview = true;
    // ```
    configuration.is_preview = true;
    // What: Drive the compiler future to completion with the first-poll helper.
    // Why: The interpreter compiles synchronously unless a custom file loader waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = pollReady(compiler.buildFromPath(arguments.path));
    // ```
    let result = i_slint_compiler::poll_ready(compiler.build_from_path(&arguments.path));
    // What: Print warnings and errors in the compiler's usual format.
    // Why: The caller sees why markup failed to compile.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result.printDiagnostics();
    // ```
    result.print_diagnostics();
    // What: Refuse to continue when compilation reported an error.
    // Why: No window or picture can be made from a failed compile.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result.hasErrors()) throw new Error("Slint compilation failed");
    // ```
    if result.has_errors() {
        bail!("Slint compilation failed");
    }
    // What: Return the compiled result.
    // Why: The caller looks up the selected component and instantiates it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return Ok(result);
}

/// Pick the compiled component named by the arguments.
/// What:
///     `selected_component` borrows the definition for `--component`,
/// or takes the only compiled component.
/// Why:
///     The compile step kept one selected component,
/// and a missing name needs a clear error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedComponent(result, args) { ... }
/// ```
fn selected_component(
    result: &slint_interpreter::CompilationResult,
    arguments: &Arguments,
) -> Result<slint_interpreter::ComponentDefinition> {
    // What: Look the component up by name when one was requested.
    // Why: The preview headers name the exported window on the command line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (arguments.component !== undefined) return result.component(arguments.component);
    // ```
    if let Some(name) = &arguments.component {
        // What: Return the named definition or a sentence naming the file and requested component.
        // Why: A typo in `--component` should say what was not found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return result.component(name) ?? throw new Error(...);
        // ```
        return result
            .component(name)
            .with_context(|| format!("component `{name}` is not in {}", arguments.path.display()));
    }
    // What: Take the one component the compiler was asked to generate.
    // Why: Without `--component` the compiler kept only the last exported component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const definition = result.components().next();
    // ```
    let definition = result.components().next();
    // What: Return the definition or fail naming the markup file.
    // Why: A file with no exported window cannot be drawn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return definition ?? throw new Error(...);
    // ```
    return definition.with_context(|| {
        return format!(
            "no exported component was compiled from {}",
            arguments.path.display()
        );
    });
}

/// Parse a `WIDTHxHEIGHT` text into logical pixel dimensions.
/// What:
///     `parse_size` splits on `x` or `X`,
/// parses two positive `u32` values,
/// and returns them as a pair.
/// Why:
///     The screenshot task passes its chosen width and height in that form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSize(text: string): [number, number] { ... }
/// ```
fn parse_size(text: &str) -> Result<(u32, u32)> {
    // What: Split the text around the dimension separator.
    // Why: A missing separator needs a sentence naming the expected form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = text.split(/[xX]/);
    // ```
    let parts = text
        .split_once(['x', 'X'])
        .with_context(|| format!("`--size` must be WIDTHxHEIGHT, not `{text}`"));
    // What: Check that the split succeeded.
    // Why: `with_context` keeps the failure until we use the pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [widthText, heightText] = parts;
    // ```
    let (width_text, height_text) = parts?;
    // What: Parse the width as an unsigned 32-bit integer.
    // Why: Window dimensions are non-negative integers and `u32` matches Slint's logical size fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const width = Number.parseInt(widthText, 10);
    // ```
    let width: u32 = width_text
        .trim()
        .parse()
        .with_context(|| format!("`--size` width `{width_text}` is not a whole number"))?;
    // What: Parse the height as an unsigned 32-bit integer.
    // Why: The height has the same constraint as the width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const height = Number.parseInt(heightText, 10);
    // ```
    let height: u32 = height_text
        .trim()
        .parse()
        .with_context(|| format!("`--size` height `{height_text}` is not a whole number"))?;
    // What: Refuse a zero width or height.
    // Why: Slint cannot take a snapshot of a window with an empty side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (width === 0 || height === 0) throw new Error(...);
    // ```
    if width == 0 || height == 0 {
        bail!("`--size` needs a positive width and height, not `{text}`");
    }
    // What: Return the two dimensions as a pair.
    // Why: The screenshot platform sets them on the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [width, height];
    // ```
    return Ok((width, height));
}

/// The headless platform that gives Slint one software-rendered window.
/// What:
///     `ScreenshotPlatform` holds the one `MinimalSoftwareWindow` every window request receives.
/// Why:
///     Slint needs a platform before a component can be created,
/// and `take_snapshot` draws into this window's buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScreenshotPlatform implements Platform {
///   constructor(private window: MinimalSoftwareWindow) {}
///   createWindowAdapter() { return this.window; }
/// }
/// ```
struct ScreenshotPlatform {
    /// The one headless software window.
    window: Rc<MinimalSoftwareWindow>,
}

/// Give Slint the shared headless software window.
/// What:
///     `impl Platform for ScreenshotPlatform` implements the required `create_window_adapter` method.
/// Why:
///     Slint calls it once for the screenshot component's window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createWindowAdapter(): WindowAdapter { return this.window; }
/// ```
impl Platform for ScreenshotPlatform {
    /// Hand out the shared software window.
    /// What:
    ///     `create_window_adapter` clones the `Rc` and returns it as the trait object Slint wants.
    /// Why:
    ///     `take_snapshot` later reaches the same window through the component.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.window;
    /// ```
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        // What: Clone the counted pointer and wrap it in the success variant.
        // Why: Cloning an `Rc` adds an owner without copying the window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.window;
        // ```
        return Ok(self.window.clone());
    }
}

/// Draw the selected component into a PNG file.
/// What:
///     `render_screenshot` installs the headless platform,
/// compiles markup,
/// creates the selected component,
///     sizes and shows its window,
/// takes a snapshot,
/// and writes a PNG.
/// Why:
///     The screenshot task and agents need a rendered picture without a display server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderScreenshot(args: Arguments): void { ... }
/// ```
fn render_screenshot(arguments: &Arguments) -> Result<()> {
    // What: Require `--size` when writing a screenshot.
    // Why: The headless software window has no preferred size of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sizeText = arguments.size ?? throw new Error("--screenshot needs --size");
    // ```
    let size_text = arguments
        .size
        .as_deref()
        .context("`--screenshot` needs `--size WIDTHxHEIGHT`")?;
    // What: Parse the requested picture size.
    // Why: The window must be given those logical dimensions before the snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [width, height] = parseSize(sizeText);
    // ```
    let (width, height): (u32, u32) = parse_size(size_text)?;
    // What: Create the minimal software window with a fresh repaint buffer.
    // Why: A fresh buffer keeps one picture's pixels out of the next draw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = MinimalSoftwareWindow.new(RepaintBufferType.NewBuffer);
    // ```
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    // What: Wrap the software window in the platform record.
    // Why: Slint needs a `Platform` object to install, which wraps the window in `Box`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const platform = new ScreenshotPlatform(window);
    // ```
    let platform = ScreenshotPlatform {
        window: window.clone(),
    };
    // What: Install the platform as this thread's Slint platform, converting its error to `anyhow`.
    // Why: Slint looks up a platform once per thread before creating a component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setPlatform(platform);
    // ```
    slint::platform::set_platform(Box::new(platform))
        .context("installing the screenshot platform failed")?;
    // What: Compile and select the component after the platform is installed.
    // Why: Component creation needs the platform present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = compile(arguments);
    // ```
    let result = compile(arguments)?;
    // What: Look up the component definition.
    // Why: The definition is the factory for the window instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const definition = selectedComponent(result, arguments);
    // ```
    let definition = selected_component(&result, arguments)?;
    // What: Create the dynamic component instance.
    // Why: Showing and snapshotting operate on an instance, not the definition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const component = definition.create();
    // ```
    let component = definition
        .create()
        .context("creating the selected component failed")?;
    // What: Set the requested logical size on the component's window.
    // Why: The screenshot target's width and height are the picture's dimensions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // component.window().setSize(new LogicalSize(width, height));
    // ```
    // What: Convert the parsed whole-pixel dimensions to the `f32` logical pixels Slint takes.
    // Why: `LogicalSize::new` accepts fractional logical pixels, so the cast widens each integer to a float.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // component.window().setSize(new LogicalSize(width, height));
    // ```
    let logical_width: f32 = width as f32;
    let logical_height: f32 = height as f32;
    component
        .window()
        .set_size(slint::LogicalSize::new(logical_width, logical_height));
    // What: Show the component so its window and init bindings run.
    // Why: `take_snapshot` draws a shown window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // component.show();
    // ```
    component
        .show()
        .context("showing the screenshot component failed")?;
    // What: Advance Slint's timers and animations once before taking the picture.
    // Why: Startup bindings settle before the drawn frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // updateTimersAndAnimations();
    // ```
    slint::platform::update_timers_and_animations();
    // What: Render the shown window into an RGBA pixel buffer.
    // Why: The PNG encoder needs the drawn pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const picture = component.window().takeSnapshot();
    // ```
    let picture = component
        .window()
        .take_snapshot()
        .context("taking the window snapshot failed")?;
    // What: Name the output picture path from the arguments.
    // Why: The option is present on this branch but `anyhow` needs it unwrapped without a panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = arguments.screenshot;
    // ```
    let output = arguments
        .screenshot
        .as_ref()
        .context("`--screenshot` needs an output path")?;
    // What: Encode the RGBA buffer as a PNG at the output path.
    // Why: The screenshot task and people open that file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // saveBufferWithFormat(output, picture.bytes, picture.width, picture.height, Rgba8, Png);
    // ```
    image::save_buffer_with_format(
        output,
        picture.as_bytes(),
        picture.width(),
        picture.height(),
        image::ExtendedColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .with_context(|| format!("writing the screenshot to {}", output.display()))?;
    // What: Return success after the PNG was written.
    // Why: The caller's command ends with status zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// Show the selected component in an interactive window.
/// What:
///     `show_window` compiles the markup,
/// selects the backend,
/// creates the component,
/// and runs its event loop.
/// Why:
///     People open the preview windows with the same command instead of a screenshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showWindow(args: Arguments): void { ... }
/// ```
fn show_window(arguments: &Arguments) -> Result<()> {
    // What: Compile the requested markup before choosing a window backend.
    // Why: A compile error should not open a window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = compile(arguments);
    // ```
    let result = compile(arguments)?;
    // What: Look up the selected component definition.
    // Why: The definition builds the window instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const definition = selectedComponent(result, arguments);
    // ```
    let definition = selected_component(&result, arguments)?;
    // What: Select Slint's default windowing backend.
    // Why: Interactive previews need the winit window the app's Slint copy provides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // BackendSelector.new().select();
    // ```
    BackendSelector::new()
        .select()
        .context("selecting the Slint window backend failed")?;
    // What: Create the component instance on the selected backend.
    // Why: `run` operates on an instance and creates its native window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const component = definition.create();
    // ```
    let component = definition
        .create()
        .context("creating the selected component failed")?;
    // What: Run the component's event loop until the window closes.
    // Why: That is what shows and drives an interactive preview.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // component.run();
    // ```
    component
        .run()
        .context("running the preview window failed")?;
    // What: Return success after the window closes.
    // Why: The caller's command ends with status zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
