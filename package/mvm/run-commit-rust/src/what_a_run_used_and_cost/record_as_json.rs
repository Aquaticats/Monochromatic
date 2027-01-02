//! What:
//!     Writing the record file object as `JSON.stringify(value, null, 2)` writes it:
//!     two-space indents and JavaScript number spelling.
//! Why:
//!     The record file is read by today's program,
//!     and `serde_json`'s pretty writer differs only on numbers,
//!     where it writes a whole number as `1.0`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.stringify(value, null, 2);
//! ```

/// Import the job identity the stored file carries.
/// What:
///     `RunJob` holds the repository,
/// package folder and normalized command.
///     Its sibling is the job key,
/// which names the file.
/// Why:
///     Each stored file object spells these three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunJob } from './job.ts';
/// ```
use crate::what_a_run_used_and_cost::job::RunJob;
/// Import JavaScript number spelling for the file's JSON.
/// What:
///     `javascript_to_string` writes numbers as JavaScript's `JSON.stringify` does.
///     Its sibling is `serde_json`'s number writer,
/// which writes `1.0` where JavaScript writes `1`.
/// Why:
///     The record file is written by `JSON.stringify(file, null, 2)` today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2);
/// ```
use crate::what_a_run_used_and_cost::numbers::javascript_to_string;
/// Import the JSON serialization trait.
/// What:
///     `Serialize` is what a record or file object implements so the JSON
///     writer can walk its fields.
///     Its sibling is `Deserialize`,
/// which reads fields back.
/// Why:
///     One record definition carries the field names to the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(record, null, 2);
/// ```
use serde::Serialize;
/// Import the JSON pretty formatter trait and formatter.
/// What:
///     `Formatter` decides line breaks,
/// indents and number spelling;
///     `PrettyFormatter` is the two-space-indented one.
/// Why:
///     A wrapper around the pretty formatter mends only the number spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2);
/// ```
use serde_json::ser::{
    Formatter,
    PrettyFormatter,
};
/// Import the byte writer trait the formatter writes into.
/// What:
///     `Write` is the byte sink the formatter writes pieces into;
///     `io` holds the error type those writes answer.
/// Why:
///     Each formatter callback receives a writer and answers its write result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2);
/// ```
use std::io::{
    self,
    Write as _,
};

/// What:
///     The file object a record file stores:
///     its job,
///     its records and its version.
/// Why:
///     The derived writer keeps today's field names and field order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { job: RunJob; records: RunRecord[]; version: number }
/// ```
#[derive(Serialize)]
pub(crate) struct RecordFile<'a> {
    /// Job the records belong to.
    pub(crate) job: &'a RunJob,
    /// Newest record first,
    /// each as the JSON object today's program wrote or found.
    pub(crate) records: Vec<serde_json::Value>,
    /// Record format version.
    pub(crate) version: u64,
}

/// What:
///     `serde_json`'s pretty formatter with JavaScript number spelling.
/// Why:
///     `PrettyFormatter` already writes two-space indents and the same empty
///     arrays and objects as `JSON.stringify(value, null, 2)`;
///     only `write_f64` differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2);
/// ```
struct JavascriptNumberFormatter {
    /// The two-space pretty formatter whose layout callbacks are delegated.
    pretty: PrettyFormatter<'static>,
}

/// What:
///     Formatting callbacks that keep the pretty layout and mend only numbers.
/// Why:
///     Every layout callback forwards to `PrettyFormatter`,
///     and `write_f64` writes JavaScript's spelling instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2);
/// ```
impl Formatter for JavascriptNumberFormatter {
    /// What:
    ///     Open an array,
    ///     delegating the indent bookkeeping to the pretty formatter.
    /// Why:
    ///     The layout stays identical to `serde_json`'s pretty writer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // begin array
    /// ```
    fn begin_array<W>(
        &mut self,
        writer: &mut W,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        return self.pretty.begin_array(writer);
    }

    /// What:
    ///     Close an array,
    ///     delegating the indent bookkeeping to the pretty formatter.
    /// Why:
    ///     Empty arrays and indented closing brackets stay as `serde_json` writes them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // end array
    /// ```
    fn end_array<W>(
        &mut self,
        writer: &mut W,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        return self.pretty.end_array(writer);
    }

    /// What:
    ///     Start one array item line,
    ///     delegating to the pretty formatter.
    /// Why:
    ///     Array items keep two-space indentation and comma-newline separation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // begin array item
    /// ```
    fn begin_array_value<W>(
        &mut self,
        writer: &mut W,
        first: bool,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        return self.pretty.begin_array_value(writer, first);
    }

    /// What:
    ///     Finish one array item,
    ///     delegating to the pretty formatter.
    /// Why:
    ///     The formatter knows an item was written so the closing bracket moves to its own line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // end array item
    /// ```
    fn end_array_value<W>(
        &mut self,
        writer: &mut W,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        return self.pretty.end_array_value(writer);
    }

    /// What:
    ///     Open an object,
    ///     delegating the indent bookkeeping to the pretty formatter.
    /// Why:
    ///     Object layout stays identical to `serde_json`'s pretty writer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // begin object
    /// ```
    fn begin_object<W>(
        &mut self,
        writer: &mut W,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        return self.pretty.begin_object(writer);
    }

    /// What:
    ///     Close an object,
    ///     delegating the indent bookkeeping to the pretty formatter.
    /// Why:
    ///     Empty objects and indented closing braces stay as `serde_json` writes them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // end object
    /// ```
    fn end_object<W>(
        &mut self,
        writer: &mut W,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        return self.pretty.end_object(writer);
    }

    /// What:
    ///     Start a field name line,
    ///     delegating to the pretty formatter.
    /// Why:
    ///     Each field name sits on its own indented line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // begin key
    /// ```
    fn begin_object_key<W>(
        &mut self,
        writer: &mut W,
        first: bool,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        return self.pretty.begin_object_key(writer, first);
    }

    /// What:
    ///     Write the colon and space after a field name,
    ///     delegating to the pretty formatter.
    /// Why:
    ///     Fields keep `": "` separation as `JSON.stringify(value, null, 2)` writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // begin value
    /// ```
    fn begin_object_value<W>(
        &mut self,
        writer: &mut W,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        return self.pretty.begin_object_value(writer);
    }

    /// What:
    ///     Finish one field value,
    ///     delegating to the pretty formatter.
    /// Why:
    ///     The formatter knows a field was written so the closing brace moves to its own line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // end value
    /// ```
    fn end_object_value<W>(
        &mut self,
        writer: &mut W,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        return self.pretty.end_object_value(writer);
    }

    /// What:
    ///     Write one floating number with JavaScript's spelling,
    ///     or `null` for one that is not finite.
    /// Why:
    ///     `PrettyFormatter` inherits a float writer that keeps a trailing `.0`,
    ///     while JavaScript writes `1` and spells large exponents with a plus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.stringify(1.0); // '1'
    /// JSON.stringify(NaN); // 'null'
    /// ```
    fn write_f64<W>(
        &mut self,
        writer: &mut W,
        value: f64,
    ) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        if !value.is_finite() {
            return writer.write_all(b"null");
        }
        return writer.write_all(javascript_to_string(value).as_bytes());
    }
}

/// What:
///     Print one record file object as `JSON.stringify(value, null, 2)` does.
/// Why:
///     The caller writes the returned text through its own temporary file and rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2);
/// ```
pub(crate) fn record_file_text(file: &RecordFile<'_>) -> String {
    let mut out: Vec<u8> = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(
        &mut out,
        JavascriptNumberFormatter {
            pretty: PrettyFormatter::new(),
        },
    );
    file.serialize(&mut serializer)
        .expect("a record file always serializes to JSON");
    return String::from_utf8(out).expect("serde_json writes UTF-8");
}
