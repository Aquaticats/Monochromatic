//! Turns the early document's typed components into Kotlin source text.
//!
//! What:
//! `write` renders one composable and one state class per written component,
//! a property type that holds a value or a binding,
//! and returns every produced file as `(relative path, text)` or the refusal lines.
//! Why:
//! the early document keeps written component,
//! property,
//! callback and element names and resolved expressions,
//! so the writer spells them as Compose code without compiler-generated names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function write(components: Component[], options: GeneratorOptions): [string, string][]
//! ```

/// What:
/// `mod writer_state;` declares the sibling file holding the `Writer` state and its refusal recorder.
/// Why:
/// every writer module shares one state record without importing the module index back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './writer_state';
/// ```
mod writer_state;

/// What:
/// `mod names;` declares the sibling module that turns written names into Kotlin identifiers.
/// Why:
/// component,
/// property and enum names share one naming rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './names';
/// ```
mod names;

/// What:
/// `mod types;` declares the sibling module that maps Slint types to Kotlin types and defaults.
/// Why:
/// properties,
/// callbacks and casts need the same type spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './types';
/// ```
mod types;

/// What:
/// `mod expressions;` declares the sibling module that renders early expressions as Kotlin text.
/// Why:
/// bindings,
/// conditions,
/// arithmetic and callbacks are most of the generated code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './expressions';
/// ```
mod expressions;

/// What:
/// `mod values;` declares the sibling module that resolves property references.
/// Why:
/// property reads and writes stay beside each other and away from the main expression match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './values';
/// ```
mod values;

/// What:
/// `mod bodies;` declares the sibling module that writes functions,
/// handlers,
/// init callbacks and changed callbacks.
/// Why:
/// every body shape shares one statement writer and one set of local and parameter names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './bodies';
/// ```
mod bodies;

/// What:
/// `mod literals;` declares the sibling module of string,
/// number and operator spelling helpers.
/// Why:
/// expressions,
/// values and the tree share one escaping and operator rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './literals';
/// ```
mod literals;

/// What:
/// `mod tree;` declares the sibling module that renders element trees as composable calls.
/// Why:
/// placing and drawing written children is separate from the state class bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './tree';
/// ```
mod tree;

/// What:
/// `mod component;` declares the sibling module that writes one component's state class and composable.
/// Why:
/// fields,
/// bindings,
/// elements and the tree stay together per component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './component';
/// ```
mod component;

/// What:
/// `mod scope_instances;` declares the sibling module that emits repeated and conditional scope holders.
/// Why:
/// the layout cells and composables must share the same row state objects across composition and size reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './scopeInstances';
/// ```
mod scope_instances;

/// What:
/// `mod two_way;` declares the sibling module that writes `<=>` links in a state init.
/// Why:
/// linking two properties is separate from installing ordinary bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './two_way';
/// ```
mod two_way;

/// What:
/// `mod element;` declares the sibling module that collects an element's state field and renders its composable call.
/// Why:
/// the component writer asks one place for the Kotlin field and call of each written element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './element';
/// ```
mod element;

/// What:
/// `mod animation;` declares the sibling module that writes animations,
/// state selections and transitions.
/// Why:
/// animation sets and state overrides stay together and away from the plain binding loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './animation';
/// ```
mod animation;

/// What:
/// `mod element_sizes_and_addresses;` declares the sibling file with element addresses,
/// binding classification and layout Cell argument helpers.
/// Why:
/// every writer module shares the same address key and cell constraints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './element_sizes_and_addresses';
/// ```
mod element_sizes_and_addresses;

/// What:
/// `use self::writer_state::Writer;` imports the generation run's state record.
/// Why:
/// `write` constructs one writer and asks it to emit every selected component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from './writer_state';
/// ```
use self::writer_state::Writer;

/// What:
/// `use self::element_sizes_and_addresses::element_ptr;` imports the element address helper.
/// Why:
/// `write` records each global object by its root element address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from './element_sizes_and_addresses';
/// ```
use self::element_sizes_and_addresses::element_ptr;

/// What:
/// `use crate::GeneratorOptions;` imports the command line's option record.
/// Why:
/// the writer needs the Kotlin package name and the requested component name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GeneratorOptions } from '../lib';
/// ```
use crate::GeneratorOptions;

/// What:
/// `use crate::GENERATED_FILE_LICENSE_TEXT;` imports the licence notice every generated file carries.
/// Why:
/// each generated file starts with the GPL notice and the output exception of D213.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GENERATED_FILE_LICENSE_TEXT } from '../lib';
/// ```
use crate::GENERATED_FILE_LICENSE_TEXT;

/// What:
/// `use i_slint_compiler::object_tree::Component;` imports one written component's early record.
/// Why:
/// the writer emits each selected component from its tree and bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Component } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::Component;

/// What:
/// `use std::collections::BTreeMap;` imports the sorted map type.
/// Why:
/// generated enum declarations come out in a stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map, sorted for stable output.
/// ```
use std::collections::BTreeMap;

// What: `use std::fmt::Write;` brings `writeln!` for building strings.
// Why: the writer appends Kotlin lines into `String` buffers with formatting.
//
// In TS you'd write (pseudocode):
// ```ts
// // template literals
// ```

/// What:
/// `use std::rc::Rc;` imports the shared-pointer type compiler components live in.
/// Why:
/// element and component records are shared by pointer and identified by address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `pub fn write(components: &[Rc<Component>], options: &GeneratorOptions)` produces one Kotlin
/// file for each selected component,
/// global,
/// enum and struct,
/// plus the support files,
/// or the joined refusals.
/// Why:
/// screens that share a component or global each reach the same written component,
/// so each declaration
/// must live in one file of its own for the package to compile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function write(components: Component[], options: GeneratorOptions): [string, string][] {
///   const writer = new Writer(options);
///   const files = [];
///   for (const component of components) {
///     const body = writer.emitOne(component);
///     files.push([`${component.id}.kt`, kotlinFile(options, body)]);
///   }
///   for (const [name, declaration] of [...writer.enums, ...writer.structs]) {
///     files.push([`${name}.kt`, kotlinFile(options, declaration)]);
///   }
///   if (writer.refusals.length) throw new Error(writer.refusals.join('\n'));
///   return [...files, ...supportFiles(options.kotlinPackage)];
/// }
/// ```
pub fn write(
    components: &[Rc<Component>],
    options: &GeneratorOptions,
) -> Result<Vec<(String, String)>, String> {
    // Set up the writer's state.
    let mut writer = Writer {
        refusals: Vec::new(),
        enums: BTreeMap::new(),
        structs: BTreeMap::new(),
        global_objects: BTreeMap::new(),
        current_location: format!(
            "{}: the component's default value",
            options.slint_file.display()
        ),
        current_scope: 0,
        in_composable: false,
        deferred_places: false,
        root_component: components.first().map(|component| {
            return Rc::as_ptr(component) as usize;
        }),
        current_parameters: Vec::new(),
        current_slot: None,
        components_with_children: crate::children_slots::components_that_receive_children(
            components,
        ),
    };
    // Record the Kotlin object name of every selected global before rendering any expression.
    for component in components {
        if component.is_global() {
            let object_name = names::type_name(&component.id);
            writer
                .global_objects
                .insert(element_ptr(&component.root_element), object_name);
        }
    }
    // Emit every component and global into its own Kotlin file, in selection order.
    let mut files: Vec<(String, String)> = Vec::new();
    for component in components {
        // One component's or global's declarations, written apart from every other component.
        let mut body = String::new();
        if component.is_global() {
            writer.emit_global(component, &mut body);
        } else {
            writer.emit_component(component, &mut body);
        }
        // Name the file after the written component or global.
        let file_stem = names::type_name(&component.id);
        files.push((format!("{file_stem}.kt"), kotlin_file(options, &body)));
    }
    // Any refusal means no file is produced.
    if !writer.refusals.is_empty() {
        return Err(writer.refusals.join("\n"));
    }
    // Generated enums and data classes each get a file of their own, named by their Kotlin class.
    for (name, declaration) in writer.enums.iter().chain(writer.structs.iter()) {
        files.push((format!("{name}.kt"), kotlin_file(options, declaration)));
    }
    // The support files are the same in every output and follow the written files.
    files.extend(crate::support_files::files(&options.kotlin_package));
    return Ok(files);
}

/// What:
/// `kotlin_file(options, body)` wraps generated declarations in the licence,
/// package line and imports.
/// Why:
/// every generated file carries the licence notice and can name the support types it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kotlinFile(options: GeneratorOptions, body: string): string {
///   return GENERATED_FILE_LICENSE_TEXT + `\npackage ${options.kotlinPackage}\n\n` + imports + body;
/// }
/// ```
fn kotlin_file(
    options: &GeneratorOptions,
    body: &str,
) -> String {
    // Assemble the licence, package line and imports before the generated declarations.
    let mut source = String::new();
    source.push_str(GENERATED_FILE_LICENSE_TEXT);
    source.push('\n');
    source.push_str(&format!("package {}\n\n", options.kotlin_package));
    source.push_str(
        "import androidx.compose.runtime.Composable\n\
         import androidx.compose.runtime.SideEffect\n\
         import androidx.compose.runtime.Stable\n\
         import androidx.compose.runtime.remember\n\
         import androidx.compose.ui.Modifier\n\
         import androidx.compose.ui.graphics.Brush\n\
         import androidx.compose.ui.graphics.Color\n\
         import androidx.compose.ui.graphics.SolidColor\n\
         import androidx.compose.ui.text.AnnotatedString\n",
    );
    source.push_str(&format!("import {}.support.*\n\n", options.kotlin_package));
    source.push_str(body);
    return source;
}
