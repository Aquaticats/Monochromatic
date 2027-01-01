//! The writer's shared state record and refusal recorder.
//!
//! What:
//! `Writer` holds the collected refusals,
//! generated enum and struct declarations,
//! global object names and current source location,
//! and its `refuse` method records one gap with that location.
//! Why:
//! every writer module shares one state record without importing the module index back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Writer { refusals: string[] = []; enums = new Map(); globals = new Map(); currentLocation = ''; }
//! ```

/// What:
/// `use std::collections::BTreeMap;` imports the sorted map type.
/// Why:
/// generated enum and struct declarations come out in a stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map, sorted for stable output.
/// ```
use std::collections::BTreeMap;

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
    /// Addresses of elements in the current component whose `x` or `y` is read anywhere.
    /// A layout cell updates the place of one of these elements and passes no callback for any other.
    pub(super) layout_place_readers: std::collections::BTreeSet<usize>,
    /// Address of the first selected component whose root stands for the window in the debug tree.
    pub(super) root_component: Option<usize>,
    /// Kotlin names of the parameters of the function or handler being written,
    /// indexed as Slint indexes them.
    pub(super) current_parameters: Vec<String>,
    /// The default children slot of the component whose definition tree is being written.
    pub(super) current_slot: Option<crate::children_slots::SlotSpec>,
    /// Addresses of components that receive supplied children somewhere in the selected screens.
    pub(super) components_with_children: std::collections::BTreeSet<usize>,
    /// Names of the components the app draws with its own Compose part.
    pub(super) app_drawn_ids: std::collections::BTreeSet<String>,
    /// App-drawn component names each selected component's state needs handed to it.
    pub(super) component_app_drawn_uses: BTreeMap<String, std::collections::BTreeSet<String>>,
    /// App-drawn names the state classes of the component being written carry.
    pub(super) current_component_uses: std::collections::BTreeSet<String>,
    /// The component whose elements are written with the heading semantics,
    /// named by `--heading` when the app supplies one.
    pub(super) heading_component: Option<String>,
    /// Element addresses whose written code reads or watches `absolute-position`.
    /// Only those states record their place during layout.
    pub(super) absolute_position_readers: std::collections::BTreeSet<usize>,
}

/// What:
/// `impl Writer` here holds `refuse`,
/// which records one refusal with the current `.slint` location.
/// Why:
/// every writer-stage refusal uses the same `file:line: message` shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuse(message: string) { this.refusals.push(`${this.currentLocation}: ${message}`); }
/// ```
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
