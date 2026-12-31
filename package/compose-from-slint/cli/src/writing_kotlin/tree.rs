//! Renders an element tree as nested Compose calls.
//!
//! What:
//! writes the composable that draws a window's tree,
//! placing every item at its compiler-computed
//! place and drawing it with the support views in `support/`.
//! Why:
//! the low-level form solved every item's place as expressions over properties,
//! so each item
//! becomes a cell reading those expressions and only the cell that reads a changed property redraws.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer that emit the tree composable
//! ```

// What: `use super::{Writer, id}` imports the writer state and its identifier helper.
// Why: tree emission reads the writer's unit and builds Kotlin names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Writer, id } from './mod';
// ```
use super::{
    Writer,
    id,
};

// What: `use std::fmt::Write` brings `writeln!` for building strings.
// Why: the tree function is built into the output string with formatting.
//
// In TS you'd write (pseudocode):
// ```ts
// // template literals
// ```
use std::fmt::Write;

// What: `use i_slint_compiler::llr::*` imports the low-level tree node and item records.
// Why: the walk reads `TreeNode`, `ItemInstanceIdx` and sub-component instances.
//
// In TS you'd write (pseudocode):
// ```ts
// import type * as llr from 'i-slint-compiler/llr';
// ```
use i_slint_compiler::llr::*;

impl<'a> Writer<'a> {
    // What: `emit_tree_for_root_component` writes the composable that draws a component's tree.
    // Why: the public composable and every child component call a tree composable with the state class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitTreeForRootComponent(sc, tree, out): void {
    //   out += `@Composable fun ${className}Tree(state: ${className}) { ${this.renderNode(tree, sc, [], 'state')} }`;
    // }
    // ```
    pub(super) fn emit_tree_for_root_component(
        &mut self,
        index: SubComponentIdx,
        tree: &TreeNode,
        state_class: &str,
        out: &mut String,
    ) {
        // Kotlin state class name of this component.
        let class_name = state_class.to_string();
        // Set the refusal location to the component itself.
        self.current_location = self.component_location(index);
        // Render the tree root and everything under it.
        let body = self.render_node(tree, index, &[], "state".to_string());
        // Write the tree composable.
        writeln!(
            out,
            "@Composable\nfun {class_name}Tree(state: {class_name}) {{ {body} }}\n"
        )
        .unwrap();
    }

    // What: `emit_tree_for_component` writes a child component's tree composable.
    // Why: a child component's tree is drawn by the window's walk; this entry point exists so every
    // component has one composable of its own named from the `.slint` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitTreeForComponent(sc, out): void { /* drawn inline by the parent walk */ }
    // ```
    pub(super) fn emit_tree_for_component(
        &mut self,
        index: SubComponentIdx,
        out: &mut String,
    ) {
        // The child's own items are drawn inside the parent's tree function through the child state
        // path; a standalone tree function would need the child's own tree nodes, which the compiler
        // keeps in the root item tree only. Emit a stub composable that draws nothing.
        let class_name = self.class_of_component(index);
        writeln!(
            out,
            "@Composable\nfun {class_name}Tree(state: {class_name}) {{ }}\n"
        )
        .unwrap();
    }

    // What: `render_node` renders one tree node and its children as a Kotlin expression.
    // Why: a node's sub-component path names which child component instance it belongs to, and its
    // item index names the item inside that component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderNode(node: TreeNode, sc: SubComponentIdx, basePath: number[], state: string): string
    // ```
    pub(super) fn render_node(
        &mut self,
        node: &TreeNode,
        mut component_index: SubComponentIdx,
        base_path: &[SubComponentInstanceIdx],
        mut state: String,
    ) -> String {
        // Descend through child component instances while the node's path is deeper than ours.
        let mut current_path: Vec<SubComponentInstanceIdx> = base_path.to_vec();
        while node.sub_component_path.len() > current_path.len() {
            // The next instance hop at this depth.
            let Some(instance) = node.sub_component_path.get(current_path.len()) else {
                break;
            };
            // The child component instance record.
            let Some(record) = self.cu.sub_components[component_index]
                .sub_components
                .get(*instance)
                .cloned()
            else {
                // A path that does not fit the component is refused, not dropped.
                self.current_location = self.component_location(component_index);
                self.refuse("a component instance path can't be read".to_string());
                return "Unit".to_string();
            };
            // The parent holds the child state as `s_<name>`.
            state = format!("{state}.s_{}", id(&record.name));
            // Continue inside the child component's type.
            component_index = record.ty;
            // Advance the path to this hop.
            current_path.push(*instance);
        }
        // A node that still does not match our component path cannot be placed.
        if node.sub_component_path != current_path {
            self.current_location = self.component_location(component_index);
            self.refuse("an element outside its component's tree can't be written".to_string());
            return "Unit".to_string();
        }
        // A repeated element (a `for` repeater) is refused before writing but checked again here.
        let Some(item_index) = node.item_index.left() else {
            self.current_location = self.component_location(component_index);
            self.refuse("a repeated element can't be written as Compose yet".to_string());
            return "Unit".to_string();
        };
        // The item record in the owning component.
        let item = self.cu.sub_components[component_index].items[item_index].clone();
        // The item's compiler class name.
        let class_name = item.ty.class_name.to_string();
        // Set the refusal location to this item.
        self.current_location = self.item_location(component_index, item_index);
        // Refuse an element class with no Kotlin view.
        if Self::item_class(&class_name).is_none() {
            self.refuse(format!("`{class_name}` can't be written as Compose yet"));
            return "Unit".to_string();
        }
        // The item's field path in its state class.
        let item_path = format!("{state}.i_{}", id(&item.name));
        // The item's index as a number for geometry reads.
        let item_number = usize::from(item_index);
        // Place lambdas from the component's geometry accessors.
        let x = format!("{state}.x({item_number})");
        let y = format!("{state}.y({item_number})");
        let width = format!("{state}.w({item_number})");
        let height = format!("{state}.h({item_number})");
        // Render children with the same component context and current path.
        let mut children = String::new();
        for child in &node.children {
            let rendered = self.render_node(child, component_index, &current_path, state.clone());
            children.push_str(&rendered);
            children.push('\n');
        }
        // Pick the support view for the element kind.
        let body = match class_name.as_str() {
            // The window root draws its background and holds the whole tree.
            "WindowItem" | "Window" => {
                format!("WindowView({item_path}, {state}) {{ {children} }}")
            }
            // A rectangle draws its fill and border and holds its children.
            "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => {
                format!("RectView({item_path}, {state}) {{ {children} }}")
            }
            // A text draws its characters.
            "Text" | "SimpleText" | "ComplexText" => format!("TextView({item_path}, {state})"),
            // A picture draws its image.
            "Image" | "ImageItem" => format!("ImageView({item_path}, {state})"),
            // A touch area draws nothing and answers presses.
            "TouchArea" => format!("TouchView({item_path}, {state})"),
            // An empty placeholder only holds children.
            "Empty" => format!("EmptyView {{ {children} }}"),
            // Any other class was refused above.
            _ => "EmptyView { }".to_string(),
        };
        // Wrap the view in a cell placed at the item's own place and size.
        format!("SlintCell({{ {x} }}, {{ {y} }}, {{ {width} }}, {{ {height} }}) {{ {body} }}")
    }
}
