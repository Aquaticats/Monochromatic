//! Turns the compiler's low-level form into one Kotlin file and the support files.
//!
//! What:
//! `write` renders globals,
//! components,
//! item trees and their bindings into Kotlin source text,
//! and returns every produced file as `(relative path, text)` or the refusal lines.
//! Why:
//! the low-level form already has every binding resolved and every geometry expression in terms of
//! properties,
//! so the writer only spells them as Compose code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function write(unit: CompilationUnit, options: GeneratorOptions): [string, string][]
//! ```

// What: `mod expressions;` declares the sibling module that renders types and expressions.
// Why: types, defaults, casts and operators live in one file of their own.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './expressions';
// ```
mod expressions;

// What: `mod tree;` declares the sibling module that renders element trees as composable calls.
// Why: placing and drawing items is separate from resolving members and expressions.
//
// In TS you'd write (pseudocode):
// ```ts
// // import './tree';
// ```
mod tree;

// What: `use self::expressions::Ctx` imports the evaluation-context alias the expression module uses.
// Why: the writer builds one context per component and global.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Ctx } from './expressions';
// ```
use self::expressions::Ctx;

// What: `use crate::GeneratorOptions` imports the command line's option record.
// Why: the writer needs the Kotlin package name, the output folder's add-ons and the app-drawn names.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GeneratorOptions } from '../lib';
// ```
use crate::GeneratorOptions;

// What: `use crate::GENERATED_FILE_LICENSE_TEXT` imports the licence notice every generated file carries.
// Why: each generated window file starts with the GPL notice and the output exception of D213.
//
// In TS you'd write (pseudocode):
// ```ts
// import { GENERATED_FILE_LICENSE_TEXT } from '../lib';
// ```
use crate::GENERATED_FILE_LICENSE_TEXT;

// What: `use i_slint_compiler::langtype::{Struct, StructName, Type}` imports Slint's type records.
// Why: field lookup, struct shapes and Kotlin type names need them.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Struct, StructName, Type } from 'i-slint-compiler/langtype';
// ```
use i_slint_compiler::langtype::Type;

// What: `use i_slint_compiler::llr::*` imports the low-level form's structures and expressions.
// Why: the writer walks this form directly.
//
// In TS you'd write (pseudocode):
// ```ts
// import type * as llr from 'i-slint-compiler/llr';
// ```
use i_slint_compiler::llr::*;

// What: `use std::collections::{BTreeMap, BTreeSet}` imports sorted maps and sets.
// Why: generated declarations and names must come out in a fixed order so output text is stable.
//
// In TS you'd write (pseudocode):
// ```ts
// // Map (insertion-ordered) and Set, sorted for stable output.
// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

// What: `use std::fmt::Write` brings `writeln!` for building strings.
// Why: the writer appends Kotlin lines into `String` buffers with formatting.
//
// In TS you'd write (pseudocode):
// ```ts
// // template literals and array push
// ```
use std::fmt::Write;

// What: `pub(super) enum K` says which Kotlin number an expression yields: `Int`, `Float` or neither.
// Why: Kotlin does not convert between Int and Float implicitly, so expressions carry their kind.
//
// In TS you'd write (pseudocode):
// ```ts
// type K = 'int' | 'float' | 'other';
// ```
#[derive(Clone, Copy, PartialEq)]
pub(super) enum K {
    // A Kotlin `Int` value.
    Int,
    // A Kotlin `Float` value.
    Float,
    // A value that is not a number (text, color, bool, struct, enum, Unit).
    Other,
}

// What: `pub(super) struct Writer<'a>` is the state of one generation run.
// Why: declarations, refusals and the current source location are shared by every writer method.
//
// In TS you'd write (pseudocode):
// ```ts
// class Writer {
//   refusals: string[] = []; enums = new Map(); structs = new Map(); currentLocation = '';
// }
// ```
pub(super) struct Writer<'a> {
    // The compiler's low-level form for the whole file.
    pub(super) cu: &'a CompilationUnit,
    // The command line's options (package name, output folder, app-drawn names).
    pub(super) options: &'a GeneratorOptions,
    // Refusal lines collected so far, each "file:line: message".
    pub(super) refusals: Vec<String>,
    // Generated enum class declarations by class name, in sorted order.
    pub(super) enums: BTreeMap<String, String>,
    // Generated data class declarations by class name, in sorted order.
    pub(super) structs: BTreeMap<String, String>,
    // The `.slint` location the code being written came from, used to prefix refusals.
    pub(super) current_location: String,
    // Globals whose names mark style palette data, skipped because Material 3 supplies defaults.
    style_globals: BTreeSet<String>,
}

// What: `pub fn write(unit, options) -> Result<Vec<(String, String)>, String>` produces the window file
// and support files, or the joined refusals.
// Why: the crate's entry point saves these pairs into the output folder.
//
// In TS you'd write (pseudocode):
// ```ts
// export function write(unit: CompilationUnit, options: GeneratorOptions): [string, string][] {
//   const writer = new Writer(unit, options);
//   const source = writer.windowFile();
//   if (writer.refusals.length) throw new Error(writer.refusals.join('\n'));
//   return [[`${name}.kt`, source], ...supportFiles(options.kotlinPackage)];
// }
// ```
pub fn write(
    unit: &CompilationUnit,
    options: &GeneratorOptions,
) -> Result<Vec<(String, String)>, String> {
    // What: `let mut writer = Writer { ... }` sets up the run's state.
    // Why: every declaration and refusal belongs to this one run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = new Writer(unit, options);
    // ```
    let mut writer = Writer {
        cu: unit,
        options,
        refusals: Vec::new(),
        enums: BTreeMap::new(),
        structs: BTreeMap::new(),
        current_location: format!(
            "{}: the component's default value",
            options.slint_file.display()
        ),
        style_globals: BTreeSet::new(),
    };
    // Record which globals are style palettes so references to them can be refused or skipped.
    writer.collect_style_globals();
    // What: the public components to write, filtered by the requested component name.
    // Why: the plan's "window in it" option selects one component; `*` writes every exported component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const components = [...unit.publicComponents].filter(p => options.component === '*' || p.name === options.component);
    // ```
    let components: Vec<&PublicComponent> = unit
        .public_components
        .iter()
        .filter(|component| {
            // `*` keeps every exported component; otherwise only the named one.
            options.component == "*" || options.component == component.name
        })
        .collect();
    // What: when no component matches the option, the run is refused naming the option.
    // Why: a mistyped window name must not produce an empty output in silence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (components.length === 0) return Err(`no component named ${options.component} in ${file}`);
    // ```
    if components.is_empty() {
        // Name the requested component and the file it was not found in.
        return Err(format!(
            "{}: no component named `{}` is exported by this file",
            options.slint_file.display(),
            options.component
        ));
    }
    // What: `files` collects the window file plus the support files.
    // Why: one call returns every file the caller saves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: [string, string][] = [];
    // ```
    let mut files: Vec<(String, String)> = Vec::new();
    // What: the whole emitted body is shared by the produced files (one screen per file in practice).
    // Why: shared declarations (globals, child components, enums) appear once above the component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = writer.emitAll();
    // ```
    let (declarations, body) = writer.emit_all(&components);
    // What: a refusal means no file is produced; the joined refusals are the error.
    // Why: the plan says there is no mode that continues without an unwritten piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (writer.refusals.length > 0) return Err(writer.refusals.join('\n'));
    // ```
    if !writer.refusals.is_empty() {
        // `join` puts one newline between refusal lines.
        return Err(writer.refusals.join("\n"));
    }
    // Assemble the header and declarations once for the window file.
    let mut source = String::new();
    source.push_str(GENERATED_FILE_LICENSE_TEXT);
    source.push('\n');
    source.push_str(&format!("package {}\n\n", options.kotlin_package));
    source.push_str(
        "import androidx.compose.foundation.layout.Box\n\
         import androidx.compose.material3.MaterialTheme\n\
         import androidx.compose.runtime.Composable\n\
         import androidx.compose.runtime.remember\n\
         import androidx.compose.ui.Modifier\n\
         import androidx.compose.ui.graphics.Brush\n\
         import androidx.compose.ui.graphics.Color\n\
         import androidx.compose.ui.graphics.SolidColor\n",
    );
    source.push_str(&format!("import {}.support.*\n\n", options.kotlin_package));
    // Emit each generated enum and data class declaration in sorted order.
    for declaration in writer.enums.values().chain(writer.structs.values()) {
        source.push_str(declaration);
        source.push('\n');
    }
    source.push('\n');
    source.push_str(&declarations);
    source.push_str(&body);
    // What: the window file is named after the component the plan asked for.
    // Why: one Kotlin file for the window (the plan's "Out").
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileName = `${options.component === '*' ? components[0].name : options.component}.kt`;
    // ```
    let file_name = format!(
        "{}.kt",
        if options.component == "*" {
            components[0].name.to_string()
        } else {
            options.component.clone()
        }
    );
    // Put the window file first, then the support files.
    files.push((file_name, source));
    // What: `support_files::files(...)` returns the copied support files for the same package.
    // Why: the generator and its runtime always fit together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // files.push(...supportFiles(options.kotlinPackage));
    // ```
    files.extend(crate::support_files::files(&options.kotlin_package));
    Ok(files)
}

impl<'a> Writer<'a> {
    // What: `collect_style_globals` records the names of style palette globals.
    // Why: Slint's own palette supplies default colors, and the plan says Material 3's default takes
    // their place, never Slint's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // collectStyleGlobals() { for (const [i, g] of globals) if (/Palette|StyleMetrics|ColorSchemeSelector/.test(g.name)) this.styleGlobals.add(name); }
    // ```
    fn collect_style_globals(&mut self) {
        // Walk every global component.
        for index in 0..self.cu.globals.len() {
            // What: `name` is the global's compiler name, such as `FluentPalette-2`.
            // Why: style palettes carry `Palette`, `StyleMetrics` or `ColorSchemeSelector` in their name.
            let name = self.cu.globals[GlobalIdx::from(index)].name.to_string();
            // Mark palette-like globals as style data.
            if name.contains("Palette")
                || name.contains("StyleMetrics")
                || name.contains("ColorSchemeSelector")
            {
                self.style_globals.insert(name);
            }
        }
    }

    // What: `emit_all` writes the shared declarations and every named component, returning both as text.
    // Why: shared declarations go in one place above the component's state class and composable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitAll(components: PublicComponent[]): [string, string]
    // ```
    fn emit_all(
        &mut self,
        components: &[&PublicComponent],
    ) -> (String, String) {
        // Shared declarations: globals, child sub-components and the Globals holder.
        let mut declarations = String::new();
        // Component code: state classes, composables and tree functions.
        let mut body = String::new();
        // What: emit the Globals holder and every generated global class.
        // Why: components reach shared state through the holder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.emit_globals(&mut declarations);
        // ```
        self.emit_globals(&mut declarations);
        // What: emit every used child sub-component class and tree function.
        // Why: public components hold them as `s_<name>` fields and call their composables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const c of unit.usedSubComponents) this.emit_sub_component(*c, &mut declarations);
        // ```
        let used: Vec<SubComponentIdx> = self.cu.used_sub_components.clone();
        for index in used {
            // Emit this child component's class, composable and tree.
            self.emit_sub_component(index, &mut declarations);
        }
        // Emit each public component the options selected.
        for component in components {
            // Emit the component's state class, composable and tree.
            self.emit_public_component(component, &mut body);
        }
        (declarations, body)
    }

    // What: `emit_globals` writes the `Globals` holder class and one class per generated global.
    // Why: globals hold shared properties and callbacks such as theme records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitGlobals(out: string): void
    // ```
    fn emit_globals(
        &mut self,
        out: &mut String,
    ) {
        // Generated globals (skip Slint builtin globals and style preset palettes).
        let mut generated: Vec<GlobalIdx> = Vec::new();
        // Collect the globals that get a Kotlin class.
        for index in 0..self.cu.globals.len() {
            // Index value for the current global.
            let global_index = GlobalIdx::from(index);
            // The global record.
            let global = &self.cu.globals[global_index];
            // Builtins and palettes are not emitted.
            let skip = global.is_builtin || self.style_globals.contains(global.name.as_str());
            if !skip {
                generated.push(global_index);
            }
        }
        // What: `fields` lists the holder fields, one per generated global.
        // Why: `Globals` exposes each global class instance.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let fields = '';
        // ```
        let mut fields = String::new();
        // Write one holder field per generated global.
        for index in &generated {
            // Class name of the global.
            let class = self.class_of_global(*index);
            // `val g_<name> = G_<Name>(this, ctx)`
            writeln!(
                fields,
                "    val g_{} = {class}(this, ctx)",
                id(&self.cu.globals[*index].name)
            )
            .unwrap();
        }
        // The holder class itself, holding the context.
        writeln!(out, "class Globals(val ctx: SlintContext) {{\n{fields}}}\n").unwrap();
        // Emit one class per generated global.
        for index in &generated {
            // Emit this global's class.
            self.emit_global(*index, out);
        }
    }

    // What: `class_of_global` returns the Kotlin class name of one global.
    // Why: the holder field and the global's own class name must agree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // classOfGlobal(i: GlobalIdx): string { return `G_${id(cu.globals[i].name)}`; }
    // ```
    fn class_of_global(
        &self,
        index: GlobalIdx,
    ) -> String {
        format!("G_{}", id(&self.cu.globals[index].name))
    }

    // What: `class_of_component` returns the Kotlin state class name of one sub-component.
    // Why: component classes, child fields and tree functions spell this name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // classOfComponent(sc: SubComponentIdx): string { return `C_${id(cu.subComponents[sc].name)}`; }
    // ```
    fn class_of_component(
        &self,
        sc: SubComponentIdx,
    ) -> String {
        format!("C_{}", id(&self.cu.sub_components[sc].name))
    }

    // What: `emit_global` writes one global component's Kotlin class.
    // Why: globals hold properties, callbacks, functions and their initial values.
    //
    // In TS you'd write (pseudocode):
    // ```
    // emitGlobal(i: GlobalIdx, out: string): void
    // ```
    fn emit_global(
        &mut self,
        index: GlobalIdx,
        out: &mut String,
    ) {
        // The global record.
        let global = &self.cu.globals[index];
        // Context bound to this global's scope.
        let ctx = Ctx::new_global(self.cu, index, ());
        // Set the current location to the file for global refusals.
        self.current_location = format!(
            "{}: global `{}`",
            self.options.slint_file.display(),
            global.name
        );
        // Class header with its fields and functions.
        writeln!(
            out,
            "class {}(val g: Globals, val ctx: SlintContext) {{",
            self.class_of_global(index)
        )
        .unwrap();
        // Emit property and callback fields.
        self.emit_members_global(index, out);
        // Emit user functions.
        self.emit_functions_global(index, &ctx, out);
        // Emit initial values inside an `init` block.
        out.push_str("    init {\n");
        // Walk the global's initial values.
        let init_values: Vec<(LocalMemberIndex, BindingExpression)> = self.cu.globals[index]
            .init_values
            .iter()
            .map(|(member, binding)| (member.clone(), binding.clone()))
            .collect();
        for (member, binding) in init_values {
            // Target field name of this member.
            let target = self.member_in_global(index, &member);
            // A callback's initial value is a lambda; a property's is a value or binding.
            if let LocalMemberIndex::Callback(callback_index) = &member {
                // The callback's signature.
                let signature = self.cu.globals[index].callbacks[*callback_index].clone();
                // Its argument and return types.
                let args = signature.args.clone();
                let return_type = signature.ret_ty.clone();
                // Emit the callback lambda.
                self.emit_callback_binding(&target, &binding, &args, &return_type, &ctx, out);
            } else {
                // The global property's type.
                let property_type = match &member {
                    // Property index gives its declared type.
                    LocalMemberIndex::Property(property_index) => Some(
                        self.cu.globals[index].properties[*property_index]
                            .ty
                            .clone(),
                    ),
                    // Other members have no property type.
                    _ => None,
                };
                // Emit the initialisation or binding of that property.
                self.emit_binding_value(
                    &target,
                    &binding,
                    property_type.as_ref(),
                    &ctx,
                    out,
                    "        ",
                );
            }
        }
        // Close the `init` block and class.
        out.push_str("    }\n}\n\n");
    }

    // What: `emit_members_global` writes property and callback fields of a global.
    // Why: expressions in other components read these fields on the global's class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitMembersGlobal(i: GlobalIdx, out: string): void
    // ```
    fn emit_members_global(
        &mut self,
        index: GlobalIdx,
        out: &mut String,
    ) {
        // Number of properties in the global.
        for property_index in 0..self.cu.globals[index].properties.len() {
            // Property record.
            let property =
                self.cu.globals[index].properties[PropertyIdx::from(property_index)].clone();
            // Kotlin type and default value of the property.
            let property_type = self.ty(&property.ty);
            let default = self.default_value(&property.ty);
            // One `Prop` field per property.
            writeln!(
                out,
                "    val p_{} = Prop<{property_type}>({default})",
                id(&property.name)
            )
            .unwrap();
        }
        // One `Cb` field per callback.
        for callback_index in 0..self.cu.globals[index].callbacks.len() {
            // Callback record.
            let callback =
                self.cu.globals[index].callbacks[CallbackIdx::from(callback_index)].clone();
            // Kotlin function type of the callback.
            let function_type = self.callback_type(&callback);
            writeln!(
                out,
                "    val cb_{} = Cb<{function_type}>()",
                id(&callback.name)
            )
            .unwrap();
        }
    }

    // What: `member_in_global` returns the Kotlin field name of a global member.
    // Why: the class's own code writes to its fields unqualified.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // memberInGlobal(i: GlobalIdx, m: LocalMemberIndex): string
    // ```
    fn member_in_global(
        &mut self,
        index: GlobalIdx,
        member: &LocalMemberIndex,
    ) -> String {
        // Resolve the member kind to its field name.
        match member {
            // Property field.
            LocalMemberIndex::Property(p) => {
                format!("p_{}", id(&self.cu.globals[index].properties[*p].name))
            }
            // Callback field.
            LocalMemberIndex::Callback(c) => {
                format!("cb_{}", id(&self.cu.globals[index].callbacks[*c].name))
            }
            // Any other global member is refused.
            _ => {
                self.refuse("this global member can't be written as Compose yet".to_string());
                "Unit".to_string()
            }
        }
    }

    // What: `callback_type` returns the Kotlin function type of a callback's signature.
    // Why: `Cb<(Int) -> Unit>` types the optional handler field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // callbackType(cb: Callback): string { return `(${cb.args.map(ty).join(', ')}) -> ${ty(cb.retTy)}`; }
    // ```
    fn callback_type(
        &mut self,
        callback: &Callback,
    ) -> String {
        // Kotlin types of the callback's arguments.
        let args = callback
            .args
            .iter()
            .map(|argument| self.ty(argument))
            .collect::<Vec<String>>()
            .join(", ");
        // Kotlin return type.
        let return_type = self.ty(&callback.ret_ty);
        // Kotlin function type.
        format!("({args}) -> {return_type}")
    }

    // What: `emit_functions_global` writes a global's user functions as Kotlin methods.
    // Why: expressions inside the global may call them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitFunctionsGlobal(i: GlobalIdx, ctx: Ctx, out: string): void
    // ```
    fn emit_functions_global(
        &mut self,
        index: GlobalIdx,
        ctx: &Ctx,
        out: &mut String,
    ) {
        // Walk every function of the global.
        for function_index in 0..self.cu.globals[index].functions.len() {
            // The function record.
            let function =
                self.cu.globals[index].functions[FunctionIdx::from(function_index)].clone();
            // Emit one function body.
            self.emit_function(&function, ctx, out);
        }
    }

    // What: `emit_function` writes one user function as a Kotlin method.
    // Why: a Slint function has parameters `a0`, `a1`, ... and a return type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitFunction(f: Function, ctx: Ctx, out: string): void
    // ```
    fn emit_function(
        &mut self,
        function: &Function,
        ctx: &Ctx,
        out: &mut String,
    ) {
        // Context with the function's argument types for parameter references.
        let mut function_ctx = ctx.clone();
        // Borrow the argument types for the function body.
        function_ctx.argument_types = &function.args;
        // Kotlin parameter list.
        let args = function
            .args
            .iter()
            .enumerate()
            .map(|(position, argument_type)| {
                // Kotlin type of the parameter.
                let kotlin_type = self.ty(argument_type);
                format!("a{position}: {kotlin_type}")
            })
            .collect::<Vec<String>>()
            .join(", ");
        // Kotlin return type.
        let return_type = self.ty(&function.ret_ty);
        // A void function has no `return`.
        let is_void = matches!(function.ret_ty, Type::Void);
        // Render the function body expression.
        let body = {
            // Borrow the body expression for rendering.
            let expression = function.code.borrow();
            // A value-returning function converts its body to the return type.
            if is_void {
                self.ex(&expression, &function_ctx).0
            } else {
                self.to(&expression, &function_ctx, &function.ret_ty)
            }
        };
        // `return ` prefix for value-returning functions.
        let return_keyword = if is_void { "" } else { "return " };
        // Write the Kotlin method.
        writeln!(
            out,
            "    fun f_{}({args}): {return_type} {{ {return_keyword}{body} }}",
            id(&function.name)
        )
        .unwrap();
    }

    // What: `emit_binding_value` writes one property or callback initialisation or binding.
    // Why: constants become `.init(...)`, bindings become `.bind { ... }`, callbacks become `.f = { ... }`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitBindingValue(target: string, binding: BindingExpression, ctx: Ctx, out: string, indent: string): void
    // ```
    pub(super) fn emit_binding_value(
        &mut self,
        target: &str,
        binding: &BindingExpression,
        want: Option<&Type>,
        ctx: &Ctx,
        out: &mut String,
        indent: &str,
    ) {
        // What: a callback binding's expression is a code block run when the callback fires.
        // Why: callbacks become lambdas assigned to the `Cb`'s `f` field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (propertyType is callback) { out += `${target}.f = { params -> body };`; return; }
        // ```
        // Determine the target's type to tell a callback from a property.
        // The caller sets `current_location`; inspect the expression's target type through ctx.
        // Callbacks are recognised by their lambda body being a callback signature.
        // Use the binding's own expression kind: callbacks get a `CodeBlock` of statements and their
        // target type is a callback, so the caller passes `is_callback` via `emit_callback_binding`
        // instead; properties go through the code below.
        // What: an animation on a binding is not written yet.
        // Why: refusing stops at the item's line instead of dropping the animation silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (binding.animation) { refuse('animation ...'); return; }
        // ```
        if let Some(animation) = &binding.animation {
            // What: a static animation or a transition both need animation support not written yet.
            // Why: dropping an animation changes what the screen shows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kind = animation.kind === 'transition' ? 'transition' : 'animation';
            // ```
            let kind = match animation {
                Animation::Static(_) => "an animation",
                Animation::Transition(_) => "a transition",
            };
            self.refuse(format!("{kind} can't be written as Compose yet"));
            // Return without writing a broken binding.
            return;
        }
        // What: a state binding computes a state index rather than the property's value.
        // Why: states are not written yet, so such a binding is refused at its line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (binding.kind === 'state') { refuse('states ...'); return; }
        // ```
        if matches!(binding.kind, BindingKind::State) {
            self.refuse("states can't be written as Compose yet".to_string());
            return;
        }
        // What: render the binding's expression in the property's Kotlin type.
        // Why: Kotlin needs the property's type for the assigned value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = this.ex(binding.expression).text;
        // ```
        let (value, kind) = {
            // Borrow the expression to render it.
            let expression = binding.expression.borrow();
            match want {
                // Convert the value to the target property's Kotlin type.
                Some(property_type) => (self.to(&expression, ctx, property_type), K::Other),
                // Without a known type the expression stands as it is.
                None => self.ex(&expression, ctx),
            }
        };
        // What: a constant binding initialises once; a normal binding recomputes when read.
        // Why: a binding must follow the properties it reads, while a constant never changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (binding.kind === 'constant') out += `${target}.init(${value});`;
        // else out += `${target}.bind { ${value} };`;
        // ```
        let _ = kind;
        match binding.kind {
            // Constant: evaluated once.
            BindingKind::Constant => {
                writeln!(out, "{indent}{target}.init({value});").unwrap();
            }
            // Normal: recomputed when read inside Compose state tracking.
            _ => {
                writeln!(out, "{indent}{target}.bind {{ {value} }};").unwrap();
            }
        }
    }

    // What: `emit_sub_component` writes a child component's state class, composable and tree function.
    // Why: `used_sub_components` are the child components referenced by a window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitSubComponent(sc: SubComponentIdx, out: string): void
    // ```
    fn emit_sub_component(
        &mut self,
        index: SubComponentIdx,
        out: &mut String,
    ) {
        // The child component record.
        let component = &self.cu.sub_components[index];
        // Its composable name, from the `.slint` component name.
        let composable_name = id(&component.name);
        // Context for this sub-component.
        let ctx = Ctx::new_sub_component(self.cu, index, (), None);
        // Set a location for refusals inside this component.
        self.current_location = format!(
            "{}: component `{}`",
            self.options.slint_file.display(),
            component.name
        );
        // Kotlin state class name of this component.
        let class_name = self.class_of_component(index);
        // Class header, with parent link for `parent` references.
        writeln!(
            out,
            "class {class_name}(val g: Globals, val parent: Any? = null) : SlintComponent {{"
        )
        .unwrap();
        // Context accessor.
        writeln!(out, "    override val ctx: SlintContext get() = g.ctx").unwrap();
        // Fields of this sub-component: its properties, callbacks, items and child components.
        self.emit_component_fields(index, out);
        // Initial bindings of its properties, callbacks, items and accessibility.
        out.push_str("    init {\n");
        // Emit the component's initial bindings.
        self.emit_component_init(index, &ctx, out);
        // Close the init block and class.
        out.push_str("    }\n}\n\n");
        // The composable that the parent calls for this child component.
        writeln!(
            out,
            "@Composable\nfun {composable_name}(c: {class_name}) {{ {class_name}Tree(c) }}\n"
        )
        .unwrap();
        // The tree function of this child component (uses the root node of its own root item).
        self.emit_tree_for_component(index, out);
    }

    // What: `emit_public_component` writes a window component's state class and composable entry point.
    // Why: the app calls the composable named from the `.slint` file and reads its public properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitPublicComponent(p: PublicComponent, out: string): void
    // ```
    fn emit_public_component(
        &mut self,
        public: &PublicComponent,
        out: &mut String,
    ) {
        // The root sub-component of the item tree.
        let index = public.item_tree.root;
        // Its class name.
        let class_name = self.class_of_component(index);
        // Composable name from the `.slint` file.
        let composable_name = id(&public.name);
        // The app-facing state class name.
        let state_class = format!("{composable_name}State");
        // Context for this component.
        let ctx = Ctx::new_sub_component(self.cu, index, (), None);
        // Refusal location for bare component code.
        self.current_location = format!(
            "{}: component `{}`",
            self.options.slint_file.display(),
            public.name
        );
        // State class, extending the shared SlintComponent base.
        writeln!(
            out,
            "class {state_class}(val g: Globals) : SlintComponent {{"
        )
        .unwrap();
        // Context accessor.
        writeln!(out, "    override val ctx: SlintContext get() = g.ctx").unwrap();
        // Its fields: properties, callbacks, items and child components.
        self.emit_component_fields(index, out);
        // Public property accessors named as the `.slint` file writes them.
        self.emit_public_property_accessors(public, index, out);
        // Initial bindings.
        out.push_str("    init {\n");
        // Emit the component's bindings.
        self.emit_component_init(index, &ctx, out);
        // Close the init block and state class.
        out.push_str("    }\n}\n\n");
        // What: the composable named from the `.slint` file remembers the state and draws the tree.
        // Why: one composable per component with the `.slint` name is what the plan asks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // @Composable fun Name(ctx: SlintContext): NameState { ... }
        // ```
        writeln!(
            out,
            "@Composable\nfun {composable_name}(ctx: SlintContext): {state_class} {{"
        )
        .unwrap();
        // Create or remember the state class for this composition.
        writeln!(
            out,
            "    val state = remember {{ {state_class}(Globals(ctx)) }}"
        )
        .unwrap();
        // Draw the component's tree.
        writeln!(out, "    {state_class}Tree(state)").unwrap();
        // Return the state so the host can read properties and install callbacks.
        writeln!(out, "    return state").unwrap();
        writeln!(out, "}}\n").unwrap();
        // The tree function draws the window's element tree.
        self.emit_tree_for_root_component(index, &public.item_tree.tree, &state_class, out);
    }

    // What: `emit_public_property_accessors` writes getters and setters for the window's public
    // properties and callbacks, named as the `.slint` file writes them.
    // Why: the host app sets inputs and reads outputs by those names.
    //
    // In TS you'd write (pseudocode):
    // ```
    // emitPublicPropertyAccessors(p: PublicComponent, root, out): void
    // ```
    fn emit_public_property_accessors(
        &mut self,
        public: &PublicComponent,
        root: SubComponentIdx,
        out: &mut String,
    ) {
        // Walk the public properties in the component's order.
        for (name, entry) in &public.public_properties {
            // What: a callback property is exposed as a settable handler field.
            // Why: a callback is a function the host app installs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (entry.type is callback) { out += `var ${id(name)}: (...)->... ? = null`; continue; }
            // ```
            if matches!(entry.ty, Type::Callback(_)) {
                // The callback's signature type.
                let Type::Callback(signature) = &entry.ty else {
                    // The match above guarantees this cannot happen.
                    continue;
                };
                // Where the callback field lives: either the component itself or one of its items.
                // The accessor forwards to the field's `Cb` handler.
                // Kotlin property of function type.
                let member = self.member_access_for(&entry.prop, root);
                // Arguments and return of the signature.
                let args = signature
                    .args
                    .iter()
                    .map(|argument| self.ty(argument))
                    .collect::<Vec<String>>()
                    .join(", ");
                // The return type.
                let return_type = self.ty(&signature.return_type);
                // A settable property that installs or clears the handler.
                writeln!(
                    out,
                    "    var {}: (({args}) -> {return_type})?\n        get() = {member}.f\n        set(value) {{ {member}.f = value }}",
                    id(name)
                )
                .unwrap();
                // Move to the next public property.
                continue;
            }
            // What: a value property is exposed as a Kotlin property reading and writing its `Prop`.
            // Why: the host app reads and sets it by the `.slint` file's name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // out += `var ${id(name)}: ${type} get() = ${member}.value set(v) { ${member}.set(v) }`;
            // ```
            // Kotlin type of the property.
            let property_type = self.ty(&entry.ty);
            // The `Prop` field behind it.
            let member = self.member_access_for(&entry.prop, root);
            // A settable property on the state class.
            writeln!(
                out,
                "    var {}: {property_type}\n        get() = {member}.value\n        set(value) {{ {member}.set(value) }}",
                id(name)
            )
            .unwrap();
        }
    }

    // What: `member_access_for` returns the Kotlin field path of a member reference inside the
    // component's own code.
    // Why: public property accessors need the same mapping expressions use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // memberAccessFor(m: MemberReference, root: SubComponentIdx): string { return this.member(m, ctxOf(root)).replace(/^this\./, ''); }
    // ```
    fn member_access_for(
        &mut self,
        member: &MemberReference,
        root: SubComponentIdx,
    ) -> String {
        // Build a context for the component so the member resolves against its own chain.
        let ctx = Ctx::new_sub_component(self.cu, root, (), None);
        // Delegate to the expression module's member resolver.
        self.member_public(member, &ctx)
    }

    // What: `member_public` exposes the expression module's member resolver to this module.
    // Why: bindings and public accessors name the same Kotlin fields as expressions do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // memberPublic(m: MemberReference, ctx: Ctx): string { return this.member(m, ctx); }
    // ```
    fn member_public(
        &mut self,
        member: &MemberReference,
        ctx: &Ctx,
    ) -> String {
        self.member(member, ctx)
    }

    // What: `emit_component_fields` writes the state class fields of one sub-component.
    // Why: each component holds its own properties, callbacks, items and child components.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitComponentFields(sc: SubComponentIdx, out: string): void
    // ```
    fn emit_component_fields(
        &mut self,
        index: SubComponentIdx,
        out: &mut String,
    ) {
        // Component properties.
        let property_count = self.cu.sub_components[index].properties.len();
        for property_index in 0..property_count {
            // Property record.
            let property =
                self.cu.sub_components[index].properties[PropertyIdx::from(property_index)].clone();
            // Skip hoisted layout-info properties; layouts are refused and nothing reads them.
            if property.name.contains("layoutinfo") || property.name.contains("layout-info") {
                continue;
            }
            // Kotlin type and default value.
            let property_type = self.ty(&property.ty);
            let default = self.default_value(&property.ty);
            // One `Prop` field per property.
            writeln!(
                out,
                "    val p_{} = Prop<{property_type}>({default})",
                id(&property.name)
            )
            .unwrap();
        }
        // Component callbacks.
        let callback_count = self.cu.sub_components[index].callbacks.len();
        for callback_index in 0..callback_count {
            // Callback record.
            let callback =
                self.cu.sub_components[index].callbacks[CallbackIdx::from(callback_index)].clone();
            // Kotlin function type of the callback.
            let function_type = self.callback_type(&callback);
            // One `Cb` field per callback.
            writeln!(
                out,
                "    val cb_{} = Cb<{function_type}>()",
                id(&callback.name)
            )
            .unwrap();
        }
        // Item instances.
        let item_count = self.cu.sub_components[index].items.len();
        for item_index in 0..item_count {
            // Item record.
            let item =
                self.cu.sub_components[index].items[ItemInstanceIdx::from(item_index)].clone();
            // Kotlin item class for its compiler class.
            let item_class = Self::item_class(item.ty.class_name.as_str());
            // Refuse an item class with no Kotlin class.
            if item_class.is_none() {
                self.current_location =
                    self.item_location(index, ItemInstanceIdx::from(item_index));
                self.refuse(format!(
                    "`{}` can't be written as Compose yet",
                    item.ty.class_name
                ));
            }
            // The item's class name, or a placeholder after a refusal.
            let item_class = item_class.unwrap_or("EmptyItem");
            // One item instance field per item.
            writeln!(out, "    val i_{} = {item_class}()", id(&item.name)).unwrap();
        }
        // Child component instances.
        let child_count = self.cu.sub_components[index].sub_components.len();
        for child_index in 0..child_count {
            // Child instance record.
            let child = self.cu.sub_components[index].sub_components
                [SubComponentInstanceIdx::from(child_index)]
            .clone();
            // State class of the child's type.
            let child_class = self.class_of_component(child.ty);
            // One child instance field per sub-component.
            writeln!(
                out,
                "    val s_{} = {child_class}(g, this)",
                id(&child.name)
            )
            .unwrap();
        }
        // Geometry accessors used by tree cells to read each item's place and size.
        self.emit_geometry_accessors(index, out);
    }

    // What: `emit_geometry_accessors` writes `x`, `y`, `w` and `h` functions on a component state class.
    // Why: `SlintCell` places an item by reading the geometry the compiler solved for its index, and a
    // lambda reading `i_<item>.<axis>.value` keeps the read inside Compose's layout phase.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitGeometryAccessors(sc, out): void {
    //   for (const [axis, short] of [['x','x'],['y','y'],['width','w'],['height','h']])
    //     out += `fun ${short}(i: Int): Float = when (i) { 0 -> i_root.axis.value; ... else -> 0f }`;
    // }
    // ```
    fn emit_geometry_accessors(
        &mut self,
        index: SubComponentIdx,
        out: &mut String,
    ) {
        // One accessor per axis: x, y, width and height.
        for (axis, short) in [("x", "x"), ("y", "y"), ("width", "w"), ("height", "h")] {
            // One `when` arm per item that has geometry.
            let mut arms = String::new();
            // Walk every item of this component.
            for item_index in 0..self.cu.sub_components[index].items.len() {
                // The item record.
                let item =
                    self.cu.sub_components[index].items[ItemInstanceIdx::from(item_index)].clone();
                // Items without a Kotlin view are skipped (already refused elsewhere).
                if Self::item_class(item.ty.class_name.as_str()).is_none() {
                    continue;
                }
                // Only items whose geometry the compiler recorded have an arm.
                let geometry_slot = item.index_in_tree as usize;
                if self.cu.sub_components[index]
                    .geometries
                    .get(geometry_slot)
                    .and_then(|g| g.as_ref())
                    .is_none()
                {
                    continue;
                }
                // Geometry is keyed by the item's index in the tree, which Slint's z-order lowering may
                // differ from its index in the items list.
                arms.push_str(&format!(
                    "{} -> i_{}.{axis}.value; ",
                    item.index_in_tree,
                    id(&item.name)
                ));
            }
            // Write the accessor when at least one item has geometry.
            if !arms.is_empty() {
                writeln!(
                    out,
                    "    fun {short}(i: Int): Float = when (i) {{ {arms}else -> 0f }}"
                )
                .unwrap();
            }
        }
    }

    // What: `item_class` maps a compiler item class name to the Kotlin support item class.
    // Why: each element kind has one support class holding its properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // itemClass(className: string): string | undefined
    // ```
    pub(super) fn item_class(class_name: &str) -> Option<&'static str> {
        // Match the element kinds the support files draw.
        match class_name {
            // The window root.
            "WindowItem" | "Window" => Some("WindowItem"),
            // Rectangles and border rectangles.
            "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => Some("RectItem"),
            // Texts of every compiler class.
            "Text" | "SimpleText" | "ComplexText" => Some("TextItem"),
            // Pictures.
            "Image" | "ImageItem" => Some("ImageItem"),
            // Touch areas.
            "TouchArea" => Some("TouchItem"),
            // Empty placeholders and lowered layouts.
            "Empty" => Some("EmptyItem"),
            // Any other class has no support class.
            _ => None,
        }
    }

    // What: `item_location` formats the debug source location of one item.
    // Why: a refusal inside an item binding names the item's file and line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // itemLocation(sc: SubComponentIdx, i: ItemInstanceIdx): string
    // ```
    pub(super) fn item_location(
        &self,
        index: SubComponentIdx,
        item: ItemInstanceIdx,
    ) -> String {
        // The component's debug info, when the compiler recorded it.
        let Some(debug) = &self.cu.sub_components[index].debug_info else {
            return format!("{}: an item", self.options.slint_file.display());
        };
        // First debug entry of the item.
        let Some(entry) = debug.items.get(item).and_then(|entries| entries.first()) else {
            return format!("{}: an item", self.options.slint_file.display());
        };
        // Render the source location as `file:line`.
        location_text(&entry.source_location)
    }

    // What: `emit_component_init` writes the init block of a component state class.
    // Why: bindings, callback bodies, accessibility and change callbacks are set up here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitComponentInit(sc: SubComponentIdx, ctx: Ctx, out: string): void
    // ```
    fn emit_component_init(
        &mut self,
        index: SubComponentIdx,
        ctx: &Ctx,
        out: &mut String,
    ) {
        // Collect the component's property init entries (owned copies so borrows end).
        let property_init: Vec<(MemberReference, BindingExpression)> = self.cu.sub_components
            [index]
            .property_init
            .iter()
            .map(|(member, binding)| (member.clone(), binding.clone()))
            .collect();
        // Emit one initialisation per entry.
        for (member, binding) in property_init {
            // Skip hoisted layout-info property bindings.
            if self.is_layout_info_member(&member, index) {
                continue;
            }
            // Skip geometry properties here; the geometry block below binds them.
            if self.is_geometry_member(&member, index) {
                continue;
            }
            // Skip Slint style palette defaults for colors; Material 3 supplies the default instead.
            if self.is_style_color_binding(&member, &binding) {
                continue;
            }
            // Skip style-added line-height defaults; a text's line height is its font's own here.
            if self.is_style_line_height_binding(&member) {
                continue;
            }
            // Set the location for refusals inside this binding.
            self.current_location = self.member_location(index, &member);
            // Is this a callback binding on an item or component?
            let callback = self.callback_binding_target(index, &member);
            match callback {
                // A callback binding becomes a lambda assigned to the `Cb`'s `f`.
                Some((target, args, return_type)) => {
                    self.emit_callback_binding(&target, &binding, &args, &return_type, ctx, out);
                }
                // A property binding or constant.
                None => {
                    // The property's Slint type converts the bound value.
                    let property_type = ctx.property_ty(&member).clone();
                    // Kotlin field consumed by the binding.
                    let target = self.member_public(&member, ctx);
                    // Emit the initialisation or binding.
                    self.emit_binding_value(
                        &target,
                        &binding,
                        Some(&property_type),
                        ctx,
                        out,
                        "        ",
                    );
                }
            }
        }
        // Bind geometry expressions for each item. The geometry list is keyed by index_in_tree.
        let item_count = self.cu.sub_components[index].items.len();
        for item_number in 0..item_count {
            // Item record.
            let item =
                self.cu.sub_components[index].items[ItemInstanceIdx::from(item_number)].clone();
            // Only the items the support files draw.
            if Self::item_class(item.ty.class_name.as_str()).is_none() {
                continue;
            }
            // Geometry index of this item in the tree.
            let geometry_slot = item.index_in_tree as usize;
            // Geometry is optional per item.
            let Some(geometry) = self.cu.sub_components[index]
                .geometries
                .get(geometry_slot)
                .and_then(|entry| entry.as_ref())
            else {
                continue;
            };
            // Set the refusal location to this item.
            self.current_location = self.item_location(index, ItemInstanceIdx::from(item_number));
            // Borrow the geometry expression.
            let expression = geometry.borrow().clone();
            // Geometry is a struct `{x, y, width, height}` of length expressions.
            let Expression::Struct {
                values,
                ..
            } = &expression
            else {
                self.refuse("an item's place can't be read from this expression".to_string());
                continue;
            };
            // Bind each axis from the geometry struct.
            for axis in ["x", "y", "width", "height"] {
                // The axis expression.
                let Some(value) = values.get(axis) else {
                    continue;
                };
                // A geometry expression that reads the same item's same axis is only the binding already
                // written in `property_init`; binding it again would make a self-referencing loop.
                if let Expression::PropertyReference(MemberReference::Relative {
                    parent_level: 0,
                    local_reference,
                }) = value
                {
                    if let LocalMemberIndex::Native {
                        item_index,
                        prop_name,
                        ..
                    } = &local_reference.reference
                    {
                        let same_item =
                            self.cu.sub_components[index].items[*item_index].name == item.name;
                        if same_item && prop_name == axis {
                            continue;
                        }
                    }
                }
                // Render the axis expression as a Float.
                let (text, kind) = self.ex(value, ctx);
                // Convert an Int axis to Float as Kotlin needs.
                let text = if kind == K::Int {
                    format!("{text}.toFloat()")
                } else {
                    text
                };
                // Bind the item's axis property.
                writeln!(
                    out,
                    "        i_{}.{}.bind {{ {text} }};",
                    id(&item.name),
                    axis
                )
                .unwrap();
            }
        }
        // Emit accessibility bindings from the compiler's lowered accessible properties.
        self.emit_accessibility(index, ctx, out);
        // Emit change callbacks.
        let change_callbacks: Vec<(MemberReference, MutExpression)> = self.cu.sub_components[index]
            .change_callbacks
            .iter()
            .map(|(member, expression)| (member.clone(), expression.clone()))
            .collect();
        for (member, expression) in change_callbacks {
            // Set the refusal location to this member.
            self.current_location = self.member_location(index, &member);
            // Change callbacks need snapshot observation; refuse rather than drop.
            self.refuse(format!(
                "the change callback of `{}` can't be written as Compose yet",
                self.member_display(&member)
            ));
            let _ = expression;
        }
        // Init code runs after bindings are installed.
        let init_code: Vec<MutExpression> = self.cu.sub_components[index]
            .init_code
            .iter()
            .cloned()
            .collect();
        for expression in init_code {
            // Set the refusal location to the component.
            self.current_location = format!(
                "{}: component `{}`",
                self.options.slint_file.display(),
                self.cu.sub_components[index].name
            );
            // Borrow the init expression.
            let borrowed = expression.borrow();
            // Render it for its effect.
            let (text, _) = self.ex(&borrowed, ctx);
            writeln!(out, "        run {{ {text} }};").unwrap();
        }
    }

    // What: `emit_callback_binding` writes the body of a callback as a Kotlin lambda.
    // Why: a `.slint` callback body is run when the callback fires.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitCallbackBinding(target: string, binding: BindingExpression, signature: Function, ctx: Ctx, out: string): void
    // ```
    fn emit_callback_binding(
        &mut self,
        target: &str,
        binding: &BindingExpression,
        args: &[Type],
        return_type: &Type,
        ctx: &Ctx,
        out: &mut String,
    ) {
        // Refuse a state binding on a callback (should not happen).
        if matches!(binding.kind, BindingKind::State) {
            self.refuse("states can't be written as Compose yet".to_string());
            return;
        }
        // Context with the callback's argument types for parameter references.
        let mut callback_ctx = ctx.clone();
        // Borrow the argument types for the body.
        callback_ctx.argument_types = args;
        // Kotlin lambda parameter names `a0, a1, ...`.
        let parameters = (0..args.len())
            .map(|position| format!("a{position}"))
            .collect::<Vec<String>>()
            .join(", ");
        // Arrow text is empty when the lambda has no parameters.
        let arrow = if parameters.is_empty() { "" } else { " ->" };
        // The body returns the callback's return type, unless void.
        let body = {
            // Borrow the callback's body expression.
            let expression = binding.expression.borrow();
            if matches!(return_type, Type::Void) {
                self.ex(&expression, &callback_ctx).0
            } else {
                self.to(&expression, &callback_ctx, return_type)
            }
        };
        // Tail noise for void callbacks so the lambda returns `Unit`.
        let tail = if matches!(return_type, Type::Void) {
            "; Unit"
        } else {
            ""
        };
        // Assign the lambda to the callback's handler field.
        writeln!(
            out,
            "        {target}.f = {{ {parameters}{arrow} {body}{tail} }};"
        )
        .unwrap();
    }

    // What: `callback_binding_target` returns the Kotlin callback field and signature when a binding
    // targets a callback.
    // Why: callbacks are initialised as lambdas rather than property bindings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // callbackBindingTarget(sc, member, ctx): [string, Function] | undefined
    // ```
    fn callback_binding_target(
        &mut self,
        index: SubComponentIdx,
        member: &MemberReference,
    ) -> Option<(String, Vec<Type>, Type)> {
        // Only relative members can name callbacks here.
        let MemberReference::Relative {
            local_reference,
            ..
        } = member
        else {
            return None;
        };
        // Resolve through the sub-component path to the owning component.
        let mut sc = index;
        // Walk each sub-component instance hop.
        for instance in &local_reference.sub_component_path {
            // Child instance record.
            let record = &self.cu.sub_components[sc].sub_components[*instance];
            // Continue in the child's type.
            sc = record.ty;
        }
        // Build a context for the owning component to get the callback type.
        let ctx = Ctx::new_sub_component(self.cu, sc, (), None);
        // Build the member reference on the owning component for the type lookup.
        let owned_member = MemberReference::Relative {
            parent_level: 0,
            local_reference: LocalMemberReference {
                sub_component_path: Vec::new(),
                reference: local_reference.reference.clone(),
            },
        };
        // Only callback members have a callback binding.
        let is_callback = match &local_reference.reference {
            LocalMemberIndex::Callback(_) => true,
            LocalMemberIndex::Native {
                kind,
                ..
            } => {
                matches!(kind, NativeMemberKind::Callback)
            }
            _ => false,
        };
        if !is_callback {
            return None;
        }
        // The callback's type.
        let Type::Callback(signature) = ctx.property_ty(&owned_member).clone() else {
            return None;
        };
        // The callback's Kotlin field name.
        let target = self.member_public(member, &Ctx::new_sub_component(self.cu, index, (), None));
        // Argument and return types of the callback.
        let args = signature.args.clone();
        let return_type = signature.return_type.clone();
        Some((target, args, return_type))
    }

    // What: `emit_accessibility` writes bindings for what a screen reader hears.
    // Why: role, label, description, value, checked state and actions come out of the same `.slint` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitAccessibility(sc: SubComponentIdx, ctx: Ctx, out: string): void
    // ```
    fn emit_accessibility(
        &mut self,
        index: SubComponentIdx,
        ctx: &Ctx,
        out: &mut String,
    ) {
        // Copy accessibility entries so borrows end before emitting.
        let entries: Vec<((u32, String), MutExpression)> = self.cu.sub_components[index]
            .accessible_prop
            .iter()
            .map(|(key, expression)| (key.clone(), expression.clone()))
            .collect();
        // Emit one binding for each accessibility property.
        for ((item_number, what), expression) in entries {
            // Accessible keys are item indexes in the tree (`index_in_tree`), not positions in the
            // items list.
            let found = (0..self.cu.sub_components[index].items.len()).find(|position| {
                let item = &self.cu.sub_components[index].items[ItemInstanceIdx::from(*position)];
                item.index_in_tree == item_number
            });
            // The item record.
            let Some(item_position) = found else {
                continue;
            };
            // The item record itself.
            let item =
                self.cu.sub_components[index].items[ItemInstanceIdx::from(item_position)].clone();
            // Only items with a Kotlin class have accessibility fields.
            if Self::item_class(item.ty.class_name.as_str()).is_none() {
                continue;
            }
            // Set the refusal location to this item.
            self.current_location = self.item_location(index, ItemInstanceIdx::from(item_position));
            // Borrow the expression.
            let expression_ref = expression.borrow();
            // Field name of the accessibility property.
            let field = match what.as_str() {
                // Role of the element.
                "Role" => "accessibleRole",
                // Name read aloud.
                "Label" => "accessibleLabel",
                // Longer description.
                "Description" => "accessibleDescription",
                // Value read aloud.
                "Value" => "accessibleValue",
                // Checked state for checkable elements.
                "Checked" => "accessibleChecked",
                // What the default action does.
                "ActionDefault" => {
                    // Render the action's body.
                    let body = self.ex(&expression_ref, ctx).0;
                    // Install the action closure on the item.
                    writeln!(
                        out,
                        "        i_{}.actionDefault = {{ {body}; Unit }};",
                        id(&item.name)
                    )
                    .unwrap();
                    continue;
                }
                // What raising the value does.
                "ActionIncrement" => {
                    // Render the action's body.
                    let body = self.ex(&expression_ref, ctx).0;
                    // Install the action closure on the item.
                    writeln!(
                        out,
                        "        i_{}.actionIncrement = {{ {body}; Unit }};",
                        id(&item.name)
                    )
                    .unwrap();
                    continue;
                }
                // What lowering the value does.
                "ActionDecrement" => {
                    // Render the action's body.
                    let body = self.ex(&expression_ref, ctx).0;
                    // Install the action closure on the item.
                    writeln!(
                        out,
                        "        i_{}.actionDecrement = {{ {body}; Unit }};",
                        id(&item.name)
                    )
                    .unwrap();
                    continue;
                }
                // Setting a value from the screen reader.
                "ActionSetValue" => {
                    // The action takes the new value as a String.
                    let mut action_ctx = ctx.clone();
                    // One String argument.
                    action_ctx.argument_types = &[Type::String];
                    // Render the action's body.
                    let body = self.ex(&expression_ref, &action_ctx).0;
                    // Install the action closure on the item.
                    writeln!(
                        out,
                        "        i_{}.actionSetValue = {{ a0 -> {body}; Unit }};",
                        id(&item.name)
                    )
                    .unwrap();
                    continue;
                }
                // Any other accessibility property is refused by name.
                other => {
                    self.refuse(format!(
                        "accessibility property `{other}` can't be written as Compose yet"
                    ));
                    continue;
                }
            };
            // Bind the accessibility field to the rendered expression.
            let value = self.ex(&expression_ref, ctx).0;
            // Bind the field so the screen reader reads the current value.
            writeln!(
                out,
                "        i_{}.{field}.bind {{ {value} }};",
                id(&item.name)
            )
            .unwrap();
        }
    }

    // What: `is_layout_info_member` says whether a member is a hoisted layout-info property.
    // Why: those properties feed layouts, which are refused, so their bindings are skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // isLayoutInfoMember(m: MemberReference, sc): boolean
    // ```
    fn is_layout_info_member(
        &self,
        member: &MemberReference,
        index: SubComponentIdx,
    ) -> bool {
        // Only component properties can be hoisted layout info.
        let MemberReference::Relative {
            local_reference,
            ..
        } = member
        else {
            return false;
        };
        // Resolve the owning component along the sub-component path.
        let mut sc = index;
        // Walk each sub-component hop.
        for instance in &local_reference.sub_component_path {
            // Child instance record.
            sc = self.cu.sub_components[sc].sub_components[*instance].ty;
        }
        // Check the property name.
        match &local_reference.reference {
            // Layout-info properties carry `layoutinfo` or `layout-info` in their name.
            LocalMemberIndex::Property(p) => {
                let name = self.cu.sub_components[sc].properties[*p].name.as_str();
                name.contains("layoutinfo") || name.contains("layout-info")
            }
            // Other members are not layout info.
            _ => false,
        }
    }

    // What: `is_geometry_member` says whether a member is an item's x, y, width or height.
    // Why: those are bound from the compiler's geometry expressions instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // isGeometryMember(m: MemberReference): boolean
    // ```
    fn is_geometry_member(
        &self,
        member: &MemberReference,
        _index: SubComponentIdx,
    ) -> bool {
        // Only native item properties can be geometry.
        let MemberReference::Relative {
            local_reference,
            ..
        } = member
        else {
            return false;
        };
        // Geometry names are x, y, width and height.
        match &local_reference.reference {
            LocalMemberIndex::Native {
                prop_name,
                kind: NativeMemberKind::Property,
                ..
            } => {
                matches!(prop_name.as_str(), "x" | "y" | "width" | "height")
            }
            // Anything else is not geometry.
            _ => false,
        }
    }

    // What: `is_style_color_binding` says whether a binding is a color default from Slint's own style
    // palette.
    // Why: the plan says Material 3's default color replaces Slint's default, never Slint's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // isStyleColorBinding(member, binding): boolean
    // ```
    fn is_style_color_binding(
        &self,
        member: &MemberReference,
        binding: &BindingExpression,
    ) -> bool {
        // Only native item properties can take a style palette default.
        let MemberReference::Relative {
            local_reference,
            ..
        } = member
        else {
            return false;
        };
        // Only colour or background properties come from Slint's palette.
        match &local_reference.reference {
            // Colour and background properties.
            LocalMemberIndex::Native {
                prop_name,
                ..
            } if prop_name == "color" || prop_name == "background" => {}
            // Any other property keeps its binding.
            _ => return false,
        }
        // Borrow the binding expression to look for a palette global reference.
        let expression = binding.expression.borrow();
        // A reference to a style palette global is Slint's own default.
        match &*expression {
            // A direct palette property reference.
            Expression::PropertyReference(MemberReference::Global {
                global_index,
                ..
            }) => {
                let name = self.cu.globals[*global_index].name.as_str();
                self.style_globals.contains(name)
            }
            // Anything else is a written color.
            _ => false,
        }
    }

    // What: `is_style_line_height_binding` says whether a binding is the style's `line-height-factor`
    // default on a text.
    // Why: Material 3's text has no such factor; the property is left unwritten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // isStyleLineHeightBinding(member): boolean { return native prop name === 'line-height-factor'; }
    // ```
    fn is_style_line_height_binding(
        &self,
        member: &MemberReference,
    ) -> bool {
        // Only a native text property can be the style's line-height factor.
        let MemberReference::Relative {
            local_reference,
            ..
        } = member
        else {
            return false;
        };
        // Match the property's written name.
        matches!(
            &local_reference.reference,
            LocalMemberIndex::Native { prop_name, .. } if prop_name == "line-height-factor"
        )
    }

    // What: `member_location` formats the debug location of a member's item or component.
    // Why: refusals from bindings name the item or component line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // memberLocation(sc: SubComponentIdx, m: MemberReference): string
    // ```
    fn member_location(
        &mut self,
        index: SubComponentIdx,
        member: &MemberReference,
    ) -> String {
        // Native members have the item's own location.
        if let MemberReference::Relative {
            local_reference,
            ..
        } = member
        {
            // Walk the sub-component path to the owning component.
            let mut sc = index;
            // Each hop moves to the child component's type.
            for instance in &local_reference.sub_component_path {
                // Child instance record.
                sc = self.cu.sub_components[sc].sub_components[*instance].ty;
            }
            // A native member's location is its item's.
            if let LocalMemberIndex::Native {
                item_index,
                ..
            } = &local_reference.reference
            {
                return self.item_location(sc, *item_index);
            }
            // A component member's location is its component root's.
            return self.component_location(sc);
        }
        // Global members use the file as their location.
        format!("{}: a global", self.options.slint_file.display())
    }

    // What: `component_location` formats a sub-component's debug source location.
    // Why: component-level refusals name the component's file and line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // componentLocation(sc): string { return formatLocation(debug_info.source_location); }
    // ```
    pub(super) fn component_location(
        &self,
        index: SubComponentIdx,
    ) -> String {
        // Use the recorded debug location when present.
        if let Some(debug) = &self.cu.sub_components[index].debug_info {
            return location_text(&debug.source_location);
        }
        // Fall back to the file name alone.
        format!(
            "{}: component `{}`",
            self.options.slint_file.display(),
            self.cu.sub_components[index].name
        )
    }

    // What: `member_display` names a member for a refusal message.
    // Why: the message should name the property or callback a person wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // memberDisplay(m: MemberReference): string
    // ```
    fn member_display(
        &self,
        member: &MemberReference,
    ) -> String {
        // Show the written member name where one is available.
        match member {
            // Global member name.
            MemberReference::Global {
                global_index,
                member,
            } => match member {
                LocalMemberIndex::Property(p) => self.cu.globals[*global_index].properties[*p]
                    .name
                    .to_string(),
                LocalMemberIndex::Callback(c) => self.cu.globals[*global_index].callbacks[*c]
                    .name
                    .to_string(),
                LocalMemberIndex::Function(f) => self.cu.globals[*global_index].functions[*f]
                    .name
                    .to_string(),
                // Any other global member has no written name.
                _ => "a global member".to_string(),
            },
            // Relative member name through the owning component.
            MemberReference::Relative {
                local_reference,
                ..
            } => {
                // Start at the first sub-component (the location is approximate only).
                let base = if !self.cu.sub_components.is_empty() {
                    SubComponentIdx::from(0usize)
                } else {
                    return "a member".to_string();
                };
                // Walk the path from the first component; if it fails, name it generically.
                let mut sc = base;
                // Each hop moves to a child type while it exists.
                for instance in &local_reference.sub_component_path {
                    // Guard against a path that does not fit the first component.
                    let Some(record) = self.cu.sub_components[sc].sub_components.get(*instance)
                    else {
                        return "a member".to_string();
                    };
                    sc = record.ty;
                }
                // Show the member's own name.
                match &local_reference.reference {
                    LocalMemberIndex::Property(p) => self.cu.sub_components[sc]
                        .properties
                        .get(*p)
                        .map_or("a property".to_string(), |property| {
                            property.name.to_string()
                        }),
                    LocalMemberIndex::Callback(c) => self.cu.sub_components[sc]
                        .callbacks
                        .get(*c)
                        .map_or("a callback".to_string(), |callback| {
                            callback.name.to_string()
                        }),
                    LocalMemberIndex::Native {
                        prop_name,
                        ..
                    } => prop_name.to_string(),
                    _ => "a member".to_string(),
                }
            }
        }
    }
}

// What: `pub(super) fn id(name: &str) -> String` turns a Slint name into a Kotlin identifier.
// Why: Slint names use dashes and may be Kotlin keywords; Kotlin identifiers use letters, digits and `_`.
//
// In TS you'd write (pseudocode):
// ```ts
// function id(name: string): string {
//   let s = name.replace(/[^A-Za-z0-9]/g, '_');
//   if (KEYWORDS.has(s)) s += '_';
//   if (/^[0-9]/.test(s)) s = '_' + s;
//   return s;
// }
// ```
pub(super) fn id(name: &str) -> String {
    // Replace each character outside letters and digits with an underscore.
    let sanitized: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    // What: `KEYWORDS` lists Kotlin's hard keywords that cannot be plain identifiers.
    // Why: a `.slint` property named `val` or `in` must not produce invalid Kotlin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEYWORDS = new Set(['object', 'val', ...]);
    // ```
    const KEYWORDS: &[&str] = &[
        "object",
        "val",
        "var",
        "in",
        "is",
        "as",
        "when",
        "fun",
        "this",
        "class",
        "interface",
        "typeof",
        "package",
        "null",
        "true",
        "false",
        "super",
        "throw",
        "try",
        "do",
        "while",
        "for",
        "if",
        "else",
        "return",
        "break",
        "continue",
    ];
    // Append `_` to a keyword name.
    if KEYWORDS.contains(&sanitized.as_str()) {
        return format!("{sanitized}_");
    }
    // Prefix an underscore when the name starts with a digit.
    if sanitized.starts_with(|c: char| c.is_ascii_digit()) {
        return format!("_{sanitized}");
    }
    sanitized
}

// What: `pub(super) fn camel(name: &str) -> String` turns a kebab-case Slint property name into a
// camelCase Kotlin field name.
// Why: Slint property names like `font-size` become Kotlin fields like `fontSize`.
//
// In TS you'd write (pseudocode):
// ```ts
// function camel(name: string): string {
//   const parts = name.split(/[-_]/);
//   return parts[0] + parts.slice(1).map(p => p[0].toUpperCase() + p.slice(1)).join('');
// }
// ```
pub(super) fn camel(name: &str) -> String {
    // Split on dashes and underscores, then capitalize each part after the first.
    let mut parts = name.split(['-', '_']);
    // First part stays lowercase (or as written).
    let mut result = parts.next().unwrap_or_default().to_string();
    // Later parts gain a capital first letter.
    for part in parts {
        // Capitalize the first character of the part.
        let mut chars = part.chars();
        // Uppercased first character plus the rest.
        if let Some(first) = chars.next() {
            result.push_str(&first.to_uppercase().to_string());
            result.push_str(chars.as_str());
        }
    }
    // Ensure the result is a valid Kotlin identifier.
    id(&result)
}

// What: `pub(super) fn pascal(name: &str) -> String` turns a Slint enum value into a PascalCase Kotlin
// enum constant name.
// Why: Slint enum values are kebab-case (`word-wrap`); Kotlin enum constants are PascalCase.
//
// In TS you'd write (pseudocode):
// ```ts
// function pascal(name: string): string { return name.split(/[-_]/).map(capitalize).join(''); }
// ```
pub(super) fn pascal(name: &str) -> String {
    // Capitalize each dash- or underscore-separated part.
    name.split(['-', '_'])
        .map(|part| {
            // Uppercase the first character and keep the rest.
            let mut chars = part.chars();
            match chars.next() {
                // Capitalized part.
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                // Empty part stays empty.
                None => String::new(),
            }
        })
        .collect()
}

// What: `pub(super) fn float_literal(number: f64) -> String` prints a number as a Kotlin `Float`
// literal.
// Why: Kotlin float literals end in `f` and print whole numbers with `.0`; infinities have constants.
//
// In TS you'd write (pseudocode):
// ```ts
// function floatLiteral(n: number): string {
//   if (!Number.isFinite(n)) return n > 0 ? 'Float.POSITIVE_INFINITY' : 'Float.NEGATIVE_INFINITY';
//   const f = Math.fround(n);
//   const text = String(f);
//   return (text.includes('.') ? text : text + '.0') + 'f';
// }
// ```
pub(super) fn float_literal(number: f64) -> String {
    // Kotlin spells infinities with constants.
    if number.is_infinite() {
        return if number > 0.0 {
            "Float.POSITIVE_INFINITY".to_string()
        } else {
            "Float.NEGATIVE_INFINITY".to_string()
        };
    }
    // Narrow to 32-bit float, as Slint numbers are floats at run time.
    let narrowed = number as f32;
    // Very large magnitudes use exponent notation.
    if narrowed.abs() > 1e30 {
        let exponential = format!("{narrowed:e}");
        return exponential.replace('e', "E");
    }
    // Whole numbers print with `.0` so Kotlin types them as Float.
    if narrowed == narrowed.trunc() {
        let whole = format!("{narrowed:.1}");
        return format!("{whole}f");
    }
    // Plain float literal with the `f` suffix.
    format!("{narrowed}f")
}

// What: `pub(super) fn kotlin_string(text: &str) -> String` escapes text as a Kotlin string literal.
// Why: generated code embeds `.slint` texts, where quotes, backslashes, `$` and newlines need escapes.
//
// In TS you'd write (pseudocode):
// ```ts
// function kotlinString(s: string): string { return JSON.stringify(s).replace(/\$/g, '\\$'); }
// ```
pub(super) fn kotlin_string(text: &str) -> String {
    // Opening quote.
    let mut out = String::from("\"");
    // Escape each character Kotlin needs escaped.
    for c in text.chars() {
        match c {
            // Double quote ends the literal, so it is escaped.
            '"' => out.push_str("\\\""),
            // Backslash starts an escape, so it is doubled.
            '\\' => out.push_str("\\\\"),
            // Dollar starts a Kotlin string template, so it is escaped.
            '$' => out.push_str("\\$"),
            // Newline, tab and carriage return have short escapes.
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            // Control characters and private-use glyphs use unicode escapes.
            c if (c as u32) < 0x20 || (0xE000..0xF900).contains(&(c as u32)) => {
                write!(out, "\\u{:04x}", c as u32).unwrap();
            }
            // Every other character stands as itself.
            c => out.push(c),
        }
    }
    // Closing quote.
    out.push('"');
    out
}

// What: `pub(super) fn field_of<'e>(base, name)` checks whether a base is a struct literal or a
// conditional of struct literals that both carry the named field.
// Why: `dark ? {a: 1} : {a: 2}` has no Kotlin field until each branch gives its own.
//
// In TS you'd write (pseudocode):
// ```ts
// function fieldOf(base: Expression, name: string): Expression[] | undefined {
//   if (base.kind === 'struct') return base.values[name] ? [base.values[name]] : undefined;
//   if (base.kind === 'condition') { const a = fieldOf(base.trueExpr, name); if (!a) return undefined; return [...a, ...fieldOf(base.falseExpr, name)]; }
//   return undefined;
// }
// ```
pub(super) fn field_of<'e>(
    base: &'e Expression,
    name: &str,
) -> Option<Vec<&'e Expression>> {
    // Struct literals carry the field directly.
    match base {
        // A struct literal has the field when its value map contains the name.
        Expression::Struct {
            values,
            ..
        } => values.get(name).map(|value| vec![value]),
        // A conditional picks the field from both branches.
        Expression::Condition {
            true_expr,
            false_expr,
            ..
        } => {
            // The field must exist in the true branch.
            let mut found = field_of(true_expr, name)?;
            // Extend it with the false branch's field.
            found.extend(field_of(false_expr, name)?);
            Some(found)
        }
        // Any other base has no fields to pick.
        _ => None,
    }
}

// What: `pub(super) fn extra_helper(name: &str) -> Option<&'static str>` maps a Slint extra function
// name to the Kotlin support helper implementing it.
// Why: `Abs` and friends cannot be called in Kotlin by those names.
//
// In TS you'd write (pseudocode):
// ```ts
// const EXTRA_HELPERS = { Abs: 'absValue', Ceil: 'ceilValue', ... };
// ```
pub(super) fn extra_helper(name: &str) -> Option<&'static str> {
    // The strict check's list and this map must name the same functions.
    if !crate::checking_what_can_be_written::EXTRA_SUPPORTED.contains(&name) {
        return None;
    }
    // Match each supported Slint extra function to its Kotlin helper.
    match name {
        // Absolute value.
        "Abs" => Some("absValue"),
        // Ceiling.
        "Ceil" => Some("ceilValue"),
        // Floor.
        "Floor" => Some("floorValue"),
        // Rounding.
        "Round" => Some("roundValue"),
        // Modulus with the divisor's sign.
        "Mod" => Some("modValue"),
        // Square root.
        "Sqrt" => Some("sqrtValue"),
        // Sine.
        "Sin" => Some("sinValue"),
        // Cosine.
        "Cos" => Some("cosValue"),
        // Power.
        "Pow" => Some("powValue"),
        // Color mixing.
        "ColorMix" => Some("colorMix"),
        // Character count.
        "StringCharacterCount" => Some("stringCharacterCount"),
        // Empty check.
        "StringIsEmpty" => Some("stringIsEmpty"),
        // Replace all occurrences.
        "StringReplaceAll" => Some("stringReplaceAll"),
        // Parse text as a number.
        "StringToFloat" => Some("stringToFloat"),
        // Is the text a number.
        "StringIsFloat" => Some("stringIsFloat"),
        // Styled text is plain text in this piece.
        "StringToStyledText" => Some("stringToStyledText"),
        // Any other extra function has no helper.
        _ => None,
    }
}

// What: `pub(super) fn supported_native_property(class_name, prop_name, is_callback)` says whether the
// support item class of that element kind has the property or callback field.
// Why: an unlisted property would not compile; refusing names the line instead.
//
// In TS you'd write (pseudocode):
// ```ts
// function supportedNativeProperty(className: string, prop: string, isCallback: boolean): boolean
// ```
pub(super) fn supported_native_property(
    class_name: &str,
    prop_name: &str,
    is_callback: bool,
) -> bool {
    // Callbacks come first: only touch areas have builtin callbacks in this piece.
    if is_callback {
        return class_name == "TouchArea"
            && matches!(prop_name, "clicked" | "pressed" | "released");
    }
    // Common item properties every item class has.
    let common = matches!(
        prop_name,
        "x" | "y" | "width" | "height" | "visible" | "opacity"
    );
    if common {
        return true;
    }
    // Element-specific properties by compiler class name.
    match class_name {
        // The window root's own properties.
        "WindowItem" | "Window" => matches!(
            prop_name,
            "background"
                | "clip"
                | "title"
                | "preferred-width"
                | "preferred-height"
                | "default-font-size"
        ),
        // Rectangles and border rectangles.
        "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => matches!(
            prop_name,
            "background"
                | "border-color"
                | "border-width"
                | "border-radius"
                | "border-top-left-radius"
                | "border-top-right-radius"
                | "border-bottom-left-radius"
                | "border-bottom-right-radius"
                | "clip"
        ),
        // Texts.
        "Text" | "SimpleText" | "ComplexText" => matches!(
            prop_name,
            "text"
                | "color"
                | "font-size"
                | "font-weight"
                | "font-italic"
                | "letter-spacing"
                | "horizontal-alignment"
                | "vertical-alignment"
                | "wrap"
                | "overflow"
                | "line-height-factor"
        ),
        // Pictures.
        "Image" | "ImageItem" => matches!(prop_name, "source" | "image-fit"),
        // Touch areas.
        "TouchArea" => matches!(prop_name, "enabled" | "pressed"),
        // Empty placeholders only have common properties.
        _ => false,
    }
}

// What: `pub(super) fn global_field(cu, index) -> String` names the holder field of a global.
// Why: the holder class and every reference to that global must spell it the same way.
//
// In TS you'd write (pseudocode):
// ```ts
// function globalField(cu: CompilationUnit, i: GlobalIdx): string { return `g_${id(cu.globals[i].name)}`; }
// ```
pub(super) fn global_field(
    cu: &CompilationUnit,
    index: GlobalIdx,
) -> String {
    format!("g_{}", id(&cu.globals[index].name))
}

// What: `fn location_text(span: &SourceLocation) -> String` renders a debug source location as
// `path:line`.
// Why: refusals from llr debug info carry the `.slint` file and line of the item they came from.
//
// In TS you'd write (pseudocode):
// ```ts
// function locationText(span: SourceLocation): string { return `${span.sourceFile}:${span.line}`; }
// ```
fn location_text(span: &i_slint_compiler::diagnostics::SourceLocation) -> String {
    // Offset of the span in the source file.
    let offset = span.span.offset;
    // One-based line and column for that offset.
    let (line, _column) = match &span.source_file {
        // Source file present: ask it for the line and column at the offset.
        Some(file) => file.line_column(offset, i_slint_compiler::diagnostics::ByteFormat::Utf8),
        // No source file: no line.
        None => (0, 0),
    };
    // File path, or empty when none is recorded.
    let file = span
        .source_file
        .as_ref()
        .map_or(String::new(), |source_file| {
            source_file.path().as_native_path().map_or_else(
                || source_file.path().to_string(),
                |path| path.display().to_string(),
            )
        });
    // Location text in the refusals' shape.
    format!("{file}:{line}")
}
