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

// What: `mod names;` declares the sibling module that turns written names into Kotlin identifiers.
// Why: component, property and enum names share one naming rule.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './names';
// ```
mod names;

// What: `mod types;` declares the sibling module that maps Slint types to Kotlin types and defaults.
// Why: properties, callbacks and casts need the same type spelling.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './types';
// ```
mod types;

// What: `mod expressions;` declares the sibling module that renders early expressions as Kotlin text.
// Why: bindings, conditions, arithmetic and callbacks are most of the generated code.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './expressions';
// ```
mod expressions;

// What: `mod values;` declares the sibling module that resolves property references.
// Why: property reads and writes stay beside each other and away from the main expression match.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './values';
// ```
mod values;

// What: `mod bodies;` declares the sibling module that writes functions, handlers, init callbacks and changed callbacks.
// Why: every body shape shares one statement writer and one set of local and parameter names.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './bodies';
// ```
mod bodies;

// What: `mod literals;` declares the sibling module of string, number and operator spelling helpers.
// Why: expressions, values and the tree share one escaping and operator rule.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './literals';
// ```
mod literals;

// What: `mod tree;` declares the sibling module that renders element trees as composable calls.
// Why: placing and drawing written children is separate from the state class bindings.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './tree';
// ```
mod tree;

// What: `mod component;` declares the sibling module that writes one component's state class and composable.
// Why: fields, bindings, elements and the tree stay together per component.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './component';
// ```
mod component;

// What: `mod two_way;` declares the sibling module that writes `<=>` links in a state init.
// Why: linking two properties is separate from installing ordinary bindings.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './two_way';
// ```
mod two_way;

// What: `mod element;` declares the sibling module that collects an element's state field and renders its composable call.
// Why: the component writer asks one place for the Kotlin field and call of each written element.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './element';
// ```
mod element;

// What: `use crate::GeneratorOptions;` imports the command line's option record.
// Why: the writer needs the Kotlin package name and the requested component name.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GeneratorOptions } from '../lib';
// ```
use crate::GeneratorOptions;

// What: `use crate::GENERATED_FILE_LICENSE_TEXT;` imports the licence notice every generated file carries.
// Why: each generated file starts with the GPL notice and the output exception of D213.
//
// In TS you'd write (pseudocode):
// ```ts
// import { GENERATED_FILE_LICENSE_TEXT } from '../lib';
// ```
use crate::GENERATED_FILE_LICENSE_TEXT;

// What: `use i_slint_compiler::object_tree::Component;` imports one written component's early record.
// Why: the writer emits each selected component from its tree and bindings.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Component } from 'i-slint-compiler/object_tree';
// ```
use i_slint_compiler::object_tree::Component;

// What: `use std::collections::BTreeMap;` imports the sorted map type.
// Why: generated enum declarations come out in a stable order.
//
// In TS you'd write (pseudocode):
// ```ts
// // Map, sorted for stable output.
// ```
use std::collections::BTreeMap;

// What: `use std::fmt::Write;` brings `writeln!` for building strings.
// Why: the writer appends Kotlin lines into `String` buffers with formatting.
//
// In TS you'd write (pseudocode):
// ```ts
// // template literals
// ```

// What: `use std::rc::Rc;` imports the shared-pointer type compiler components live in.
// Why: element and component records are shared by pointer and identified by address.
//
// In TS you'd write (pseudocode):
// ```ts
// // Objects are garbage collected; no reference-count type is needed.
// ```
use std::rc::Rc;

// What: `pub(super) struct Writer<'a>` is the state of one generation run.
// Why: declarations, refusals and the current source location are shared by every writer method.
//
// In TS you'd write (pseudocode):
// ```ts
// class Writer { refusals: string[] = []; enums = new Map(); globals = new Map(); currentLocation = ''; }
// ```
pub(super) struct Writer {
    // Refusal lines collected so far, each "file:line: message".
    pub(super) refusals: Vec<String>,
    // Generated enum declarations by Kotlin class name.
    pub(super) enums: BTreeMap<String, String>,
    // Generated data class declarations by Kotlin class name.
    pub(super) structs: BTreeMap<String, String>,
    // Global component root elements mapped to the Kotlin object that holds them.
    pub(super) global_objects: BTreeMap<usize, String>,
    // The `.slint` location the code being written came from.
    pub(super) current_location: String,
    // The scope whose state class or composable is being written now.
    pub(super) current_scope: usize,
    // Whether expressions are being written inside a composable rather than a state class init.
    pub(super) in_composable: bool,
    // Address of the first selected component whose root stands for the window in the debug tree.
    pub(super) root_component: Option<usize>,
    // Kotlin names of the parameters of the function or handler being written, indexed as Slint indexes them.
    pub(super) current_parameters: Vec<String>,
    // The default children slot of the component whose definition tree is being written.
    pub(super) current_slot: Option<crate::children_slots::SlotSpec>,
    // Addresses of components that receive supplied children somewhere in the selected screens.
    pub(super) components_with_children: std::collections::BTreeSet<usize>,
}

// What: `pub(super) fn element_ptr(element)` is the address of an element cell, used as a map key.
// Why: NamedReference points to the same `Rc<RefCell<Element>>` cell, so address lookup finds its Kotlin path.
//
// In TS you'd write (pseudocode):
// ```ts
// function elementPtr(element: ElementRc): number { return identityHash(element); }
// ```
pub(super) fn element_ptr(
    element: &Rc<std::cell::RefCell<i_slint_compiler::object_tree::Element>>
) -> usize {
    // The pointer address identifies one element cell for the life of the walk.
    return Rc::as_ptr(element) as usize;
}

// What: `pub fn write(components: &[Rc<Component>], options: &GeneratorOptions)` produces the window file
// and support files, or the joined refusals.
// Why: the crate's entry point saves these pairs into the output folder.
//
// In TS you'd write (pseudocode):
// ```ts
// export function write(components: Component[], options: GeneratorOptions): [string, string][] {
//   const writer = new Writer(options);
//   const source = writer.windowFile(components);
//   if (writer.refusals.length) throw new Error(writer.refusals.join('\n'));
//   return [[`${name}.kt`, source], ...supportFiles(options.kotlinPackage)];
// }
// ```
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
    // Emit every component and global into one window file.
    let mut body = String::new();
    for component in components {
        if component.is_global() {
            writer.emit_global(component, &mut body);
        } else {
            writer.emit_component(component, &mut body);
        }
    }
    // Any refusal means no file is produced.
    if !writer.refusals.is_empty() {
        return Err(writer.refusals.join("\n"));
    }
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
    // Generated enums and data classes come before the components.
    for declaration in writer.enums.values().chain(writer.structs.values()) {
        source.push_str(declaration);
        source.push('\n');
    }
    source.push('\n');
    source.push_str(&body);
    // Name the file after the selected window or the first exported component.
    let file_stem = if options.component == "*" {
        let first = components
            .iter()
            .find(|component| return !component.is_global())
            .map_or_else(
                || return options.component.clone(),
                |component| return component.id.to_string(),
            );
        names::type_name(&first)
    } else {
        names::type_name(&options.component)
    };
    let mut files: Vec<(String, String)> = Vec::new();
    files.push((format!("{file_stem}.kt"), source));
    files.extend(crate::support_files::files(&options.kotlin_package));
    return Ok(files);
}

impl Writer {
    // What: `refuse(message)` records one gap prefixed with the current `.slint` location.
    // Why: every unhandled name, type or expression stops the run and names the file and line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuse(message: string) { this.refusals.push(`${this.currentLocation}: ${message}`); }
    // ```
    pub(super) fn refuse(
        &mut self,
        message: String,
    ) {
        // Prefix the message with the current location.
        self.refusals
            .push(format!("{}: {message}", self.current_location));
    }
}
