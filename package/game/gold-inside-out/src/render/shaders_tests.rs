//! What:
//!     The unit test for the render module's assembled shader sources,
//!     in the sidecar file `shaders_tests.rs`.
//! Why:
//!     The module is `mod.rs`,
//!     so the file is named for what it tests:
//!     the shader texts built by `shader_texts` before they reach the graphics card.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     `shaders_are_in_order` parses every source returned by `super::shader_texts` with `naga`,
///     then runs `naga`'s validator with all capabilities enabled.
/// Why:
///     A mistake in a shader shows only when the game draws,
///     so the test finds it before a window opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the shaders parse and validate', () => { });
/// ```
#[test]
fn shaders_are_in_order() {
    for (name, text) in super::shader_texts() {
        let module = naga::front::wgsl::parse_str(&text).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&text)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&text)));
    }
}
