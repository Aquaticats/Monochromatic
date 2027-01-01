//! The Kotlin support files copied into every output,
//! embedded at build time.
//!
//! What:
//! the module lists the support files by name and returns their text with the caller's Kotlin
//! package substituted,
//! each carrying the generated-file licence notice.
//! Why:
//! the files live beside the generator (`support/`),
//! so the generator and its runtime always fit
//! together and an app has no second version to keep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function supportFiles(kotlinPackage: string): [string, string][]
//! ```

// What: `use crate::GENERATED_FILE_LICENSE_TEXT` imports the licence notice every generated file carries.
// Why: a support file that travels into an app must name the licence and the output exception (D213).
//
// In TS you'd write (pseudocode):
// ```ts
// import { GENERATED_FILE_LICENSE_TEXT } from './lib';
// ```
use crate::GENERATED_FILE_LICENSE_TEXT;

// What: `pub const SUPPORT_FILES` lists each support file with its source text, embedded at compile time.
// Why: `include_str!` puts the Kotlin source inside the binary, so the installed generator carries its own
// runtime with no data folder to find at run time.
//
// In TS you'd write (pseudocode):
// ```ts
// const SUPPORT_FILES = [['Props.kt', readIncludedFile('../support/Props.kt')], ...];
// ```
pub const SUPPORT_FILES: &[(&str, &str)] = &[
    // What: `("Props.kt", include_str!("../support/Props.kt"))` embeds one Kotlin file under its file name.
    // Why: `Props.kt` holds the property, callback and state-holder types every generated file uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['Props.kt', propsSource]
    // ```
    ("Props.kt", include_str!("../support/Props.kt")),
    // The element item classes and their fields: Rectangle, Text, Image, TouchArea.
    ("Items.kt", include_str!("../support/Items.kt")),
    // The Compose drawing of each item kind and the screen-reader mapping.
    ("Drawing.kt", include_str!("../support/Drawing.kt")),
    // The helper functions Slint's builtin math, string and color functions become.
    ("Functions.kt", include_str!("../support/Functions.kt")),
    // The enum classes the support item properties use.
    ("Enums.kt", include_str!("../support/Enums.kt")),
    // What: `("AnimationSupport.kt", include_str!("../support/AnimationSupport.kt"))` embeds the dependency
    // tracker that starts animations when a read prop changes.
    // Why: generated `Prop` reads must notice writes at the write instant, so the adapter lives beside `Props.kt`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['AnimationSupport.kt', animationSupportSource]
    // ```
    (
        "AnimationSupport.kt",
        include_str!("../support/AnimationSupport.kt"),
    ),
    // What: `("Timers.kt", include_str!("../support/Timers.kt"))` embeds the `Timer` element state and effect.
    // Why: generated trees call the effect for each written `Timer` element, and its state holds `interval` and
    // `running`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['Timers.kt', timersSource]
    // ```
    ("Timers.kt", include_str!("../support/Timers.kt")),
    // What: `("SlintMotion.kt", include_str!("../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintMotion.kt"))`
    // copies the shared animation engine into every output.
    // Why: generated screens and the support tests share one clock, easing, interpolation and state-machine runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['SlintMotion.kt', readIncludedFile('../../compose-support/.../SlintMotion.kt')]
    // ```
    (
        "SlintMotion.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintMotion.kt"
        ),
    ),
    // What: `("SlintTimerRuntime.kt", include_str!("../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintTimerRuntime.kt"))`
    // copies the frame-clock timer loop into every output.
    // Why: `TimerEffect` in `Timers.kt` delegates to this loop, which cancels with composition and pauses off-screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['SlintTimerRuntime.kt', readIncludedFile('../../compose-support/.../SlintTimerRuntime.kt')]
    // ```
    (
        "SlintTimerRuntime.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintTimerRuntime.kt"
        ),
    ),
];

// What: `pub fn files(kotlin_package: &str) -> Vec<(String, String)>` returns each support file as
// `("support/<name>", text)` with its package line and licence notice set for this output.
// Why: the command line writes them beside the window file, and every window of an app shares them.
//
// In TS you'd write (pseudocode):
// ```ts
// export function files(kotlinPackage: string): [string, string][] {
//   return SUPPORT_FILES.map(([name, source]) => [`support/${name}`, render(name, source, kotlinPackage)]);
// }
// ```
pub fn files(kotlin_package: &str) -> Vec<(String, String)> {
    // What: `let mut out: Vec<(String, String)> = Vec::new()` collects one pair per support file.
    // Why: the result is returned in a fixed order the tests can compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out: [string, string][] = [];
    // ```
    let mut out: Vec<(String, String)> = Vec::new();
    // `for (name, source) in SUPPORT_FILES` walks each embedded file.
    for (name, source) in SUPPORT_FILES {
        // What: `let text = render(source, kotlin_package)` fills the licence and package line in.
        // Why: one helper keeps every support file's header identical.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = render(source, kotlinPackage);
        // ```
        let text = render(source, kotlin_package);
        // What: `format!("support/{name}")` names the file's path inside the output folder.
        // Why: the plan copies support files into a `support` folder beside the window file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.push([`support/${name}`, text]);
        // ```
        out.push((format!("support/{name}"), text));
    }
    // What: `out` is the function's tail expression, returned to the caller.
    // Why: the caller writes each pair to the output folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}

// What: `fn render(source: &str, kotlin_package: &str) -> String` puts the licence notice and the
// caller's `package` line at the top of one support file.
// Why: a support file's package must match the generated window's package, and its notice must travel
// with it (D213).
//
// In TS you'd write (pseudocode):
// ```ts
// function render(source: string, kotlinPackage: string): string {
//   return GENERATED_FILE_LICENSE_TEXT + `package ${kotlinPackage}.support\n\n` + bodyWithoutPackageLine(source);
// }
// ```
fn render(
    source: &str,
    kotlin_package: &str,
) -> String {
    // What: `let mut body = String::new()` collects the output text: licence, package line, then source.
    // Why: the support files in `support/` carry a placeholder package line that is replaced here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let body = '';
    // ```
    let mut body = String::new();
    // The licence notice comes first, as a comment block.
    body.push_str(GENERATED_FILE_LICENSE_TEXT);
    // What: `body.push('\n')` separates the notice from the package line.
    // Why: Kotlin reads the notice as comments, and an empty line keeps the header readable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // body += '\n';
    // ```
    body.push('\n');
    // What: `source.replacen("package screensonce.runtime", packageLine, 1)` rewrites the placeholder package.
    // Why: copied support files may put a file comment before the package line, so only the declaration text changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rewritten = source.replace('package screensonce.runtime', `package ${kotlinPackage}.support`);
    // ```
    let package_line = format!("package {kotlin_package}.support");
    let rewritten = source.replacen("package screensonce.runtime", &package_line, 1);
    // What: `body.push_str(&rewritten)` appends the file's Kotlin text after the header.
    // Why: the output is the complete file the caller writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // body += rewritten;
    // ```
    body.push_str(&rewritten);
    // What: `body` is the function's tail expression, the rendered file text.
    // Why: the caller puts it into the output pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return body;
    // ```
    return body;
}
