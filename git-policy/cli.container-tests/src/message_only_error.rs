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

/// What:
///  Defines a public error type that stores one sentence,
///  with its class name constant,
///  its constructor,
///  its message reader,
///  its class name reader,
///  its `Display` implementation and its `Error` implementation.
/// Why:
///  Every message-only refusal of the Git packages has this shape,
///  so its definition stands here once instead of being written out in every module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Refusal extends Error {
///   constructor(message: string) { super(message); }
///   override name = 'Refusal';
/// }
/// ```
///
/// The macro takes the type's doc attributes,
/// the Rust type name,
/// the TypeScript class name the captured cases compare,
/// and optionally the words `private constructor` for a refusal whose constructor stays private to its module.
#[macro_export]
macro_rules! message_only_error {
    (
        $(#[$type_docs:meta])*
        $name:ident,
        $class_name:literal
    ) => {
        $crate::message_only_error!(@shape $(#[$type_docs])* $name, $class_name, pub(self), pub);
    };
    (
        $(#[$type_docs:meta])*
        $name:ident,
        $class_name:literal,
        private constructor
    ) => {
        $crate::message_only_error!(@shape $(#[$type_docs])* $name, $class_name, pub(self), pub(self));
    };
    (
        $(#[$type_docs:meta])*
        $name:ident,
        $class_name:literal,
        pub field
    ) => {
        $crate::message_only_error!(@shape $(#[$type_docs])* $name, $class_name, pub, pub);
    };
    (
        @shape
        $(#[$type_docs:meta])*
        $name:ident,
        $class_name:literal,
        $field_visibility:vis,
        $constructor_visibility:vis
    ) => {
        $(#[$type_docs])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name {
            $field_visibility message: ::std::string::String,
        }

        impl $name {
            /// The TypeScript class name the captured cases compare.
            pub const NAME: &'static str = $class_name;

            /// Build the refusal from one sentence.
            $constructor_visibility fn new(
                message: impl ::core::convert::Into<::std::string::String>,
            ) -> Self {
                return Self {
                    message: message.into(),
                };
            }

            /// Lend the refusal sentence.
            pub fn message(&self) -> &str {
                return self.message.as_str();
            }

            /// Answer the TypeScript class name the captured cases compare.
            pub const fn name(&self) -> &'static str {
                return $class_name;
            }
        }

        impl ::std::fmt::Display for $name {
            /// Write the stored sentence into the formatter.
            fn fmt(
                &self,
                formatter: &mut ::std::fmt::Formatter<'_>,
            ) -> ::std::fmt::Result {
                return formatter.write_str(self.message.as_str());
            }
        }

        impl ::std::error::Error for $name {}
    };
}

/// Sidecar unit controls for the shared message-only error definition.
#[cfg(test)]
#[path = "message_only_error_tests.rs"]
mod tests;
