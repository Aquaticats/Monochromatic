//! What:
//!  The one definition of the error types that hold only a sentence.
//! Why:
//!  The gate,
//!  rented-machine and source-move readers of `cli.container-tests` and `cli.e2e`
//!  each report a TypeScript class name beside one refusal sentence,
//!  print that sentence alone and compare the class name in captured cases.
//!  Defining that shape once keeps every one of them printing the same text and carrying the same methods.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Refusal extends Error { override name = 'Refusal'; }
//! ```

/// Sidecar unit controls for the shared message-only error definition.
#[cfg(test)]
#[path = "message_only_error_tests.rs"]
mod tests;
