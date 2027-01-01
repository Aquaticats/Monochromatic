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
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// the cell helpers read an element's written width and constraint bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// a percent width or height binding is told apart from a length by its resolved type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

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
/// `pub(super) struct Writer<'a>` is the state of one generation run.
/// Why:
/// declarations,
/// refusals and the current source location are shared by every writer method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Writer { refusals: string[] = []; enums = new Map(); globals = new Map(); currentLocation = ''; }
/// ```
pub(super) struct Writer {
    /// Refusal lines collected so far,
    /// each "file:line:
    /// message".
    pub(super) refusals: Vec<String>,
    /// Generated enum declarations by Kotlin class name.
    pub(super) enums: BTreeMap<String, String>,
    /// Generated data class declarations by Kotlin class name.
    pub(super) structs: BTreeMap<String, String>,
    /// Global component root elements mapped to the Kotlin object that holds them.
    pub(super) global_objects: BTreeMap<usize, String>,
    /// The `.slint` location the code being written came from.
    pub(super) current_location: String,
    /// The scope whose state class or composable is being written now.
    pub(super) current_scope: usize,
    /// Whether expressions are being written inside a composable rather than a state class init.
    pub(super) in_composable: bool,
    /// Whether the current component contains an animation,
    /// so places read bounds in layout lambdas.
    pub(super) deferred_places: bool,
    /// Address of the first selected component whose root stands for the window in the debug tree.
    pub(super) root_component: Option<usize>,
    /// Kotlin names of the parameters of the function or handler being written,
    /// indexed as Slint indexes them.
    pub(super) current_parameters: Vec<String>,
    /// The default children slot of the component whose definition tree is being written.
    pub(super) current_slot: Option<crate::children_slots::SlotSpec>,
    /// Addresses of components that receive supplied children somewhere in the selected screens.
    pub(super) components_with_children: std::collections::BTreeSet<usize>,
}

/// What:
/// `pub(super) fn element_ptr(element)` is the address of an element cell,
/// used as a map key.
/// Why:
/// NamedReference points to the same `Rc<RefCell<Element>>` cell,
/// so address lookup finds its Kotlin path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementPtr(element: ElementRc): number { return identityHash(element); }
/// ```
pub(super) fn element_ptr(
    element: &Rc<std::cell::RefCell<i_slint_compiler::object_tree::Element>>
) -> usize {
    // The pointer address identifies one element cell for the life of the walk.
    return Rc::as_ptr(element) as usize;
}

/// What:
/// `source_binding_is_percent(element, property)` says whether the element writes a percent binding.
/// Why:
/// a percent width or height becomes a percent cell bound rather than a fixed length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceBindingIsPercent(element: ElementRc, property: string): boolean {
///   return realBindings.some(([name, cell]) => name === property && cell.fromSource && cell.expression.ty() === Type.Percent);
/// }
/// ```
pub(super) fn source_binding_is_percent(
    element: &ElementRc,
    property: &str,
) -> bool {
    // Inspect every source-written binding of this element.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        // Only a source binding of the named property decides.
        if name.as_str() != property {
            continue;
        }
        // Borrow the binding record for this check.
        let binding = cell.borrow();
        // A percent expression carries the unit's resolved type.
        if binding.from_source && binding.expression.ty() == Type::Percent {
            return true;
        }
    }
    return false;
}

/// What:
/// `source_binding_is_length(element, property)` says whether the element writes a non-percent binding.
/// Why:
/// only an authored fixed length is passed as a Cell width or height override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceBindingIsLength(element: ElementRc, property: string): boolean {
///   return realBindings.some(([name, cell]) => name === property && cell.fromSource && cell.expression.ty() !== Type.Percent);
/// }
/// ```
pub(super) fn source_binding_is_length(
    element: &ElementRc,
    property: &str,
) -> bool {
    // Inspect every source-written binding of this element.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        // Only a source binding of the named property decides.
        if name.as_str() != property {
            continue;
        }
        // Borrow the binding record for this check.
        let binding = cell.borrow();
        // A non-percent source binding is a length.
        if binding.from_source && binding.expression.ty() != Type::Percent {
            return true;
        }
    }
    return false;
}

/// What:
/// `fills_parent_cross_axis(element, property)` says whether a layout child only fills its parent on the cross axis.
/// Why:
/// a child written `width: parent.width` in a vertical layout reads the parent size the layout is still solving;
/// passing that as a fixed Cell width makes the child's zero first reading cap the parent at zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fillsParentCrossAxis(element: ElementRc, property: string): boolean {
///   const root = element.enclosingComponent.rootElement;
///   const cross = root.baseType === "VerticalLayout" ? "width" : root.baseType === "HorizontalLayout" ? "height" : "";
///   return property === cross && bindingIsRootProperty(element, property);
/// }
/// ```
fn fills_parent_cross_axis(
    element: &ElementRc,
    property: &str,
) -> bool {
    // The property name each parent layout owns on its cross axis.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        if name.as_str() != property {
            continue;
        }
        let binding = cell.borrow();
        if !binding.from_source {
            continue;
        }
        // Follow any cast the compiler wrapped around the property reference.
        let mut expression = &binding.expression;
        while let i_slint_compiler::expression_tree::Expression::Cast {
            from,
            ..
        } = expression
        {
            expression = from;
        }
        if let i_slint_compiler::expression_tree::Expression::PropertyReference(reference) =
            expression
            && reference.declared_name() == property
        {
            let target = reference.element();
            if std::rc::Rc::ptr_eq(&target, element) {
                continue;
            }
            let target_base = target.borrow().base_type.clone();
            let target_root_base = match &target_base {
                i_slint_compiler::element_type::ElementType::Component(component) => {
                    Some(component.root_element.borrow().base_type.clone())
                }
                _ => None,
            };
            let is_cross_layout = |base: &i_slint_compiler::element_type::ElementType| match base {
                i_slint_compiler::element_type::ElementType::Builtin(builtin)
                    if builtin.name == "VerticalLayout" && property == "width" =>
                {
                    return true;
                }
                i_slint_compiler::element_type::ElementType::Builtin(builtin)
                    if builtin.name == "HorizontalLayout" && property == "height" =>
                {
                    return true;
                }
                _ => return false,
            };
            if is_cross_layout(&target_base)
                || target_root_base.as_ref().is_some_and(is_cross_layout)
            {
                return true;
            }
        }
    }
    return false;
}

/// What:
/// `layout_cell(field, element)` spells one child of a layout as the cell its pure info functions read.
/// Why:
/// a layout's own children and the contents a caller hands to its slot carry the same sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layoutCell(field: string, element: ElementRc): string {
///   return `SlintBoxCell(source = ${field}, ${cellConstraintArguments(field, element)})`;
/// }
/// ```
pub(super) fn layout_cell(
    field: &str,
    element: &ElementRc,
) -> String {
    // The sizes, stretch and self alignment the child wrote.
    let constraints = cell_constraint_arguments(field, element);
    return format!("SlintBoxCell(source = {field}, {constraints})");
}

/// What:
/// `cell_constraint_arguments(receiver, element)` spells the named Cell arguments for one child state.
/// Why:
/// the layout solver reads the child's limits,
/// stretch and self alignment from its Cell parent data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cellConstraintArguments(receiver: string, element: ElementRc): string {
///   const args: string[] = [];
///   if (sourceBindingIsLength(element, 'width')) args.push(`width = ${receiver}.width.value`);
///   if (sourceBindingIsLength(element, 'height')) args.push(`height = ${receiver}.height.value`);
///   for (const field of ['crossAxisAlignment', 'minWidth', ...]) args.push(`${field} = ${receiver}.${field}.value`);
///   return args.join(', ');
/// }
/// ```
pub(super) fn cell_constraint_arguments(
    receiver: &str,
    element: &ElementRc,
) -> String {
    // One named argument per written constraint, read from the child's state.
    let mut arguments: Vec<String> = Vec::new();
    // A written fixed width or height is an explicit override, never a zero default.
    if source_binding_is_length(element, "width") && !fills_parent_cross_axis(element, "width") {
        arguments.push(format!("width = {receiver}.width.value"))
    }
    if source_binding_is_length(element, "height") && !fills_parent_cross_axis(element, "height") {
        arguments.push(format!("height = {receiver}.height.value"))
    }
    // Every stretch, bound and alignment property reaches the cell from its state.
    for field in [
        "minWidth",
        "maxWidth",
        "preferredWidth",
        "minHeight",
        "maxHeight",
        "preferredHeight",
        "horizontalStretch",
        "verticalStretch",
        "widthPercent",
        "heightPercent",
    ] {
        arguments.push(format!("{field} = {receiver}.{field}.value"));
    }
    // The Cell names the self-alignment parameter crossAxisAlignment.
    arguments.push(format!(
        "crossAxisAlignment = {receiver}.crossAxisSelfAlignment.value"
    ));
    return arguments.join(", ");
}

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

impl Writer {
    /// What:
    /// `refuse(message)` records one gap prefixed with the current `.slint` location.
    /// Why:
    /// every unhandled name,
    /// type or expression stops the run and names the file and line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refuse(message: string) { this.refusals.push(`${this.currentLocation}: ${message}`); }
    /// ```
    pub(super) fn refuse(
        &mut self,
        message: String,
    ) {
        // Prefix the message with the current location.
        self.refusals
            .push(format!("{}: {message}", self.current_location));
    }
}
