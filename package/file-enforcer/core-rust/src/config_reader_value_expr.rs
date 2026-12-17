//! What:
//!  Decode a rule field's value expression:
//! a literal,
//! a list,
//! or one of the tagged objects `file`,
//! `var`,
//! `concat`.
//! Why:
//!  The config has one expression language,
//! so its decoder lives apart from the field-by-field readers on `Reader`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // config_reader_value_expr.ts
//! Reader.prototype.valueExpr = function (value, pointer) { ... }
//! ```

/// What:
///  Imports `ValueExpr` from `crate::config_parts`.
/// Why:
///  Every branch of the decoder builds one variant of the expression type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ValueExpr } from './configParts';
/// ```
use crate::config_parts::ValueExpr;
/// Imports `Reader` from `crate::config_reader`.
use crate::config_reader::Reader;
/// Imports `Map`,
/// `Value` from `serde_json`.
use serde_json::{
    Map,
    Value,
};

/// What:
///  The value-expression decoders of `Reader`.
/// Why:
///  They turn a config value into the small expression language the rules read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reader {
///   valueExpr(value: unknown, pointer: string): ValueExpr { ... }
///   taggedExpr(object: Record<string, unknown>, pointer: string): ValueExpr { ... }
/// }
/// ```
impl<'a> Reader<'a> {
    /// What:
    ///  Decode a value expression:
    /// a literal,
    /// a list,
    /// or one of the tagged objects `file`,
    /// `var`,
    /// `concat`.
    /// Why:
    ///  The only expression language the config has.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// valueExpr(value: unknown, pointer: string): ValueExpr
    /// ```
    pub fn value_expr(
        &mut self,
        value: &Value,
        pointer: &str,
    ) -> ValueExpr {
        match value {
            Value::String(text) => return ValueExpr::Text(text.clone()),
            Value::Bool(flag) => return ValueExpr::Bool(*flag),
            Value::Number(number) => {
                if let Some(integer) = number.as_i64() {
                    return ValueExpr::Integer(integer);
                }
                // What:
                //  Tell a u64-range integer apart from a fractional or exponential number.
                // Why:
                //  The person did write an integer; the refusal names the bounds a value expression holds instead of calling it a non-integer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (Number.isInteger(number) && number > 9223372036854775807n) error(`the integer ${number} is out of range; ...`);
                // ```
                if let Some(unsigned) = number.as_u64() {
                    let message = format!(
                        "the integer {unsigned} is out of range; a value expression holds integers from {} to {}",
                        i64::MIN,
                        i64::MAX
                    );
                    self.error(pointer, &message);
                } else {
                    self.error(pointer, "numbers must be integers");
                }
            }
            Value::Array(items) => {
                let mut list: Vec<ValueExpr> = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    list.push(self.value_expr(item, &format!("{pointer}/{index}")));
                }
                return ValueExpr::List(list);
            }
            Value::Object(object) => return self.tagged_expr(object, pointer),
            Value::Null => self.error(pointer, "null is not a value expression"),
        }
        return ValueExpr::Text(String::new());
    }

    /// What:
    ///  Decode the tagged-object forms of a value expression.
    /// Why:
    ///  Exactly one of `file`,
    /// `var`,
    /// `concat` must be present.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// taggedExpr(object, pointer): ValueExpr
    /// ```
    fn tagged_expr(
        &mut self,
        object: &Map<String, Value>,
        pointer: &str,
    ) -> ValueExpr {
        let allowed = ["file", "var", "concat"];
        self.reject_unknown(object, pointer, &allowed);
        if object.len() != 1 {
            self.error(
                pointer,
                "must hold exactly one of the keys file, var, concat",
            );
            return ValueExpr::Text(String::new());
        }
        if let Some(inner) = object.get("file") {
            let path = self.value_expr(inner, &format!("{pointer}/file"));
            return ValueExpr::File {
                file: Box::new(path),
            };
        }
        if let Some(inner) = object.get("var") {
            let name = self.text(object, "var", pointer);
            let _ = inner;
            return ValueExpr::Var {
                var: name,
            };
        }
        let items = self.array(object, "concat", pointer);
        let mut parts: Vec<ValueExpr> = Vec::new();
        for (index, item) in items.iter().enumerate() {
            parts.push(self.value_expr(item, &format!("{pointer}/concat/{index}")));
        }
        return ValueExpr::Concat {
            concat: parts,
        };
    }
}
