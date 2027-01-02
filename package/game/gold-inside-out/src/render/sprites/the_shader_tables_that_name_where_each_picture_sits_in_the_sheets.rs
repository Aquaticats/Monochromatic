//! The picture table written out as WGSL source for the shaders.
//!
//! What:
//!     `tables` builds the WGSL declarations that give every picture its number,
//!     its model and grid numbers,
//!     where its close-up pictures sit,
//!     and what it is made of for the damage marks.
//! Why:
//!     The shaders are assembled as text at startup and need the same picture table the processor loaded the sheets with,
//!     so the table is generated once here and pasted into each shader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Build the WGSL picture table declarations from the generated picture table.
//! ```

/// What:
///     `pictures` is the generated table of every baked picture's size,
///     sheet size,
///     first sheet and cell layout.
/// Why:
///     `tables` writes each picture's model and grid numbers and its name into the WGSL declarations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pictures from '../pictures.ts';
/// ```
use crate::render::pictures;
/// What:
///     `marks` is the module that says what each picture of a machine is made of,
///     for the marks a fight leaves on it.
/// Why:
///     `tables` writes each picture's `Stuff` number into the shader's `STUFF` array so the shader knows which mark to lay over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as marks from '../marks.ts';
/// ```
use crate::render::marks;
/// What:
///     `ALL` lists every picture in sheet order.
/// Why:
///     `tables` walks `ALL` to build the `STUFF` array in the same order as the picture numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ALL } from './names_of_the_pictures_in_the_baked_sheets.ts';
/// ```
use super::ALL;

/// The picture tables as shader source.
pub fn tables() -> String {
    let n = pictures::PICTURES.len();
    let rows: Vec<String> = pictures::PICTURES.iter().map(|p| format!("vec4<u32>({}u, {}u, {}u, {}u)", p.1, p.2, p.3, p.4)).collect();
    let grid: Vec<String> = pictures::PICTURES.iter().map(|p| format!("vec2<u32>({}u, {}u)", p.5, p.6)).collect();
    // The large pictures: columns, rows, and how many come before them.
    #[cfg(not(target_os = "android"))]
    let close: Vec<String> = (0..n).map(|m| return (super::closeups::grid(m), super::closeups::first(m))).map(|(g, f)| format!("vec3<u32>({}u, {}u, {f}u)", g.x, g.y)).collect();
    #[cfg(target_os = "android")]
    let close = vec!["vec3<u32>(2u, 2u, 0u)"; n];
    // What each is made of, for the marks of a fight.
    let stuff: Vec<String> = ALL.iter().map(|&p| format!("{}u", marks::stuff(p) as u32)).collect();
    // Each picture's number by its name, for the shader's own lists.
    let names: String = pictures::PICTURES.iter().enumerate().map(|(i, p)| format!("const PIC_{} = {i}u;\n", p.0.to_uppercase())).collect();
    return format!(
        "{names}const SHEET = {}u;\nvar<private> MODELS: array<vec4<u32>, {n}> = array<vec4<u32>, {n}>({});\nvar<private> GRID: array<vec2<u32>, {n}> = array<vec2<u32>, {n}>({});\nvar<private> CLOSE: array<vec3<u32>, {n}> = array<vec3<u32>, {n}>({});\nvar<private> STUFF: array<u32, {n}> = array<u32, {n}>({});\n",
        pictures::SHEET,
        rows.join(", "),
        grid.join(", "),
        close.join(", "),
        stuff.join(", ")
    )
}
