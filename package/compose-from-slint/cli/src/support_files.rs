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
    // The screen-reader semantics mapping of every Slint accessibility property and action.
    (
        "Accessibility.kt",
        include_str!("../support/Accessibility.kt"),
    ),
    // The helper functions Slint's builtin math, string and color functions become.
    ("Functions.kt", include_str!("../support/Functions.kt")),
    // The queue that runs changed callbacks later, with the value at the previous run.
    ("Changes.kt", include_str!("../support/Changes.kt")),
    // The enum classes the support item properties use.
    ("Enums.kt", include_str!("../support/Enums.kt")),
    // The Path state and view wrappers over the Compose path support.
    ("Paths.kt", include_str!("../support/Paths.kt")),
    // The RectangleState wrapper over the Compose drop-shadow modifier.
    (
        "DropShadowModifier.kt",
        include_str!("../support/DropShadowModifier.kt"),
    ),
    // The SVG path commands parser and child command geometry builder.
    (
        "SlintPathCommandsParser.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintPathCommandsParser.kt"
        ),
    ),
    // The Compose Path view that fits the viewbox and draws fills and strokes like Slint.
    (
        "SlintPath.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/SlintPath.kt"
        ),
    ),
    // The Compose drop-shadow modifier behind a rounded rectangle.
    (
        "DropShadow.kt",
        include_str!(
            "../../compose-support/support/src/main/kotlin/screensonce/runtime/DropShadow.kt"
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
    // What: `format!("package {kotlin_package}.support")` names the support package.
    // Why: generated windows `import <package>.support.*`, so both packages always agree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // body += `package ${kotlinPackage}.support\n\n`;
    // ```
    body.push_str(&format!("package {kotlin_package}.support\n\n"));
    // What: `source.strip_prefix("package screensonce.runtime\n\n")` removes the embedded placeholder.
    // Why: the source files in `support/` say where they belong; the caller's package replaces that line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = source.replace(/^package .*\n\n/, '');
    // ```
    // `unwrap_or` falls back to the whole source when the placeholder is absent.
    let rest = source
        .strip_prefix("package screensonce.runtime\n\n")
        .unwrap_or(source);
    // What: `body.push_str(rest)` appends the file's Kotlin text after the header.
    // Why: the output is the complete file the caller writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // body += rest;
    // ```
    body.push_str(rest);
    // What: `body` is the function's tail expression, the rendered file text.
    // Why: the caller puts it into the output pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return body;
    // ```
    return body;
}
