//! What:
//!  The door over a diagnostic line's words,
//!  and the one output layer this program installs for every line said through a tracer.
//!  A debug record is said only when `MONOCHROMATIC_VERBOSE` is exactly `true`,
//!  and a warning unless `MONOCHROMATIC_WARN` is exactly `false`,
//!  and each line is handed to the thread that writes it.
//! Why:
//!  The incumbent prints debug records only when `MONOCHROMATIC_VERBOSE=true`,
//!  and warnings unless `MONOCHROMATIC_WARN=false`
//!  (`package/logger/core/src/sink/console.ts`),
//!  and its spec requires that diagnostics never corrupt a JSONL stream:
//!  each diagnostic is one complete line written in one call
//!  (`SPEC.md`,
//!  "Debug logging").
//!  The switches,
//!  the line's shape and the record of the lines this thread wrote are
//!  `the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote.rs`,
//!  which the queue's own notice about a stopped reader is written from as well,
//!  and the write is `diagnostic_lines_off_the_calling_thread.rs`,
//!  which says a line on a thread of its own,
//!  so a reader that stopped draining never holds the command that said it.
//!  A lifted library may not name a file of this program,
//!  so every library says its lines through the `tracing` crate,
//!  and the owner answered that the program installs the output there
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  the owner's answer of 2026-11-07T11:05:21-05:00,
//!  section "The owner's words and the rules that bind this"):
//!  "libraries emit through the `tracing` crate;
//!  the program installs the output,
//!  keeps today's line format and the URL credential masking in that output layer."
//!  That layer is `TheOutputLayer` below,
//!  and this file's own two calls say their lines through it as well,
//!  so a line of this program and a line of a library take one road and one shape.
//!  This file chooses the level and asks the one write;
//!  it holds no words of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const l = tagged({ tag: 'monochromatic-git-policy-cli' }); l.debug(message); l.warn(message);
//! ```

/// The one write a diagnostic line takes,
///  which the queue's own notice takes as well.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_line;
/// The current time in `toISOString` form.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// The builder of a diagnostic line's words,
///  which hides a URL's userinfo before it turns control characters into spaces.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::diagnostic_line;
/// The switch a debug record answers to.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::verbose_enabled;
/// The switch a warning answers to.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::warnings_suppressed;
/// The one lock that makes installing the layer happen once for a process,
///  whose straddling sibling `Mutex` would also serialize every read after it.
use std::sync::OnceLock;
/// The field of one event,
///  whose name decides which of a line's values it carries.
use tracing::field::{
    Field,
    Visit,
};
/// The identifier a span is known by,
///  which no line of this program uses and the tracer's own trait still requires.
use tracing::span::Id;
/// One event and its metadata,
///  which are what the layer reads a level,
///  a tag and a message from.
use tracing::{
    Event,
    Level,
    Metadata,
    Subscriber,
};

/// What:
///  `THE_SERVICE_LOG_ROUTE` is the route a line states when it is to be an entry of the service's log rather than a
///  diagnostic line.
/// Why:
///  The service's error lines are entries a person filters the journal by priority and by time,
///  and a lifted library cannot name the macro that wrote them,
///  so the line says which writer it wants and this file answers with the one the macro called.
///  A library states the field and this word itself:
///  they are the whole of the contract,
///  and the controls of the two lines in `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_copy_removal_tests.rs` fail by name when
///  either side of it moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SERVICE_LOG_ROUTE = 'service-log';
/// ```
pub(crate) const THE_SERVICE_LOG_ROUTE: &str = "service-log";

/// What:
///  `EntryOfTheServiceLog` is the shape of the function the program states for a line that asks for the service log's
///  route:
///  the level the line was said with,
///  and its words.
/// Why:
///  A file of this folder may use no file of the service's folder,
///  so which entry point the line becomes is the program's to say,
///  and this file only calls what it was given;
///  the level's priority is that function's business,
///  and nothing of the service's types stands here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryOfTheServiceLog = (level: Level, message: string) => void;
/// ```
pub type EntryOfTheServiceLog = fn(&Level, &str);

/// The function this process states for the service log's route,
///  or nothing in a process that stated none.
static THE_SERVICE_LOG_ENTRY: OnceLock<EntryOfTheServiceLog> = OnceLock::new();

/// What:
///  State the function that says one line as an entry of the service's log,
///  once,
///  at the program's start.
/// Why:
///  The service log's entry point stands in `service/`,
///  and a file of this folder may use none of that folder;
///  the program states it as it states its diagnostic words,
///  and every line that asks for the route reaches it.
///  A process that states none says the plain diagnostic line instead,
///  and loses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateTheServiceLogEntry = (entry) => THE_SERVICE_LOG_ENTRY ??= entry;
/// ```
pub fn state_the_service_log_entry(entry: EntryOfTheServiceLog) {
    let _ = THE_SERVICE_LOG_ENTRY.set(entry);
}

/// What:
///  The function this process stated for the service log's route,
///  or nothing when it stated none.
/// Why:
///  The caller tells the two apart:
///  a stated function writes the entry,
///  and a process that stated none falls back to its diagnostic line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theServiceLogEntry = () => THE_SERVICE_LOG_ENTRY.get();
/// ```
fn the_service_log_entry() -> Option<EntryOfTheServiceLog> {
    return THE_SERVICE_LOG_ENTRY.get().copied();
}

/// What:
///  The program's own field of a line,
///  as the program stated it,
///  or nothing in a process that stated no words.
/// Why:
///  The name in that field is the program's,
///  so this door asks the queue's words for it and spells none itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prefix = () => theWords()?.messagePrefix ?? '';
/// ```
fn prefix() -> &'static str {
    return match crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::the_words() {
        Some(words) => words.message_prefix,
        None => "",
    };
}

/// What:
///  `TheFieldsOfOneLine` is the three values a line of this program states:
///  the tag that names the boundary that said it,
///  the message,
///  and a route when the caller asks for another writer than this file.
/// Why:
///  The tracer hands a subscriber a field set and no value,
///  so the layer visits the set once and keeps the values it knows;
///  an event that states no tag is no line of this program and is dropped,
///  and an event that states no route is a diagnostic line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFieldsOfOneLine = { tag: string; message: string; route: string };
/// ```
#[derive(Default)]
struct TheFieldsOfOneLine {
    /// The boundary that said the line,
    ///  as the incumbent's tagged loggers print it.
    tag: String,
    /// The words the line says.
    message: String,
    /// The route the line asks for,
    ///  which is empty for a line this file builds and `THE_SERVICE_LOG_ROUTE` for one the service's log holds.
    route: String,
}

/// What:
///  `impl Visit for TheFieldsOfOneLine` is how one event's field set is read:
///  a field named `tag` is the tag and a field named `message` is the message,
///  and every other field of an event is no part of a diagnostic line.
/// Why:
///  The builder takes exactly these two values beside the level and the time,
///  and a line's words must reach it whole rather than as a debug rendering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheFieldsOfOneLine { recordStr(field, value) { if (field.name === 'tag') this.tag = value; if (field.name === 'message') this.message = value; } }
/// ```
impl Visit for TheFieldsOfOneLine {
    /// What:
    ///  `record_str(field, value)` keeps one text field this layer knows by name.
    /// Why:
    ///  Both of a diagnostic line's fields are text,
    ///  and the tracer hands an `&str` value here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordStr(field, value) { if (field.name === 'tag') this.tag = value; else if (field.name === 'message') this.message = value; }
    /// ```
    fn record_str(
        &mut self,
        field: &Field,
        value: &str,
    ) {
        match field.name() {
            "tag" => self.tag = String::from(value),
            "message" => self.message = String::from(value),
            "route" => self.route = String::from(value),
            _ => {}
        }
    }

    /// What:
    ///  `record_debug(field, value)` is the one visit method the trait requires,
    ///  and it keeps a message a caller wrote as a debug value.
    /// Why:
    ///  The trait has no default for it,
    ///  and a message written through `format_args!` reaches a visitor here rather than as text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordDebug(field, value) { if (field.name === 'message') this.message = String(value); }
    /// ```
    fn record_debug(
        &mut self,
        field: &Field,
        value: &dyn std::fmt::Debug,
    ) {
        if field.name() == "message" {
            self.message = format!("{value:?}");
        }
    }
}

/// What:
///  `TheOutputLayer` is the program's one output for the lines said through a tracer:
///  it builds each line with the words this program has always built,
///  and hands it to the thread that writes it.
/// Why:
///  A lifted library names no file of this program,
///  so its lines reach the person only through an output a program installs;
///  this is that output,
///  and it keeps the shape,
///  the masking and the write off the calling thread that this program had before the split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheOutputLayer extends Subscriber { onEvent(event) { writeLine(diagnosticLine(levelWord(event.level), nowIso(), prefix(), event.tag, event.message)); } }
/// ```
struct TheOutputLayer;

/// What:
///  `level_word(level)` is the word a line prints for one of the tracer's levels.
/// Why:
///  The tracer names a level in capitals and the line this program has always printed names it in lower case,
///  so a person reads the same word before and after the layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const levelWord = (level) => ({ TRACE: 'trace', DEBUG: 'debug', INFO: 'info', WARN: 'warn', ERROR: 'error' })[level];
/// ```
fn level_word(level: &Level) -> &'static str {
    if *level == Level::TRACE {
        return "trace";
    }
    if *level == Level::DEBUG {
        return "debug";
    }
    if *level == Level::INFO {
        return "info";
    }
    if *level == Level::WARN {
        return "warn";
    }
    return "error";
}

/// What:
///  `impl Subscriber for TheOutputLayer` is the output layer's whole behaviour:
///  every event is looked at,
///  the two switches are answered at the moment the event arrives,
///  and a line the program would have said is said where it always was.
/// Why:
///  The tracer's own trait asks a subscriber for spans as well,
///  which no line of this program uses,
///  and seven methods are the whole of what it requires.
/// Gotcha:
///  `enabled` answers `true` for every callsite,
///  because the switches are read when each event arrives and not once when a callsite is first reached:
///  a control that turns `MONOCHROMATIC_VERBOSE` on between two lines must see the second one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheOutputLayer implements Subscriber { enabled() { return true; } newSpan() { return 1; } record() {} recordFollowsFrom() {} event(e) { ... } enter() {} exit() {} }
/// ```
impl Subscriber for TheOutputLayer {
    /// What:
    ///  `enabled(metadata)` answers whether an event of this callsite is still built at all.
    /// Why:
    ///  A callsite's answer is cached,
    ///  so an answer that read a switch here would freeze the first value it saw,
    ///  and `event` reads the switches instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// enabled() { return true; }
    /// ```
    fn enabled(
        &self,
        _metadata: &Metadata<'_>,
    ) -> bool {
        return true;
    }

    /// What:
    ///  `new_span(span)` answers the identifier of a span the tracer opened.
    /// Why:
    ///  No line and no step of this program opens a span,
    ///  and the trait still requires an answer,
    ///  so one identifier serves every span.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// newSpan() { return 1; }
    /// ```
    fn new_span(
        &self,
        _span: &tracing::span::Attributes<'_>,
    ) -> Id {
        return Id::from_u64(1);
    }

    /// What:
    ///  `record(span, values)` takes a value recorded on a span.
    /// Why:
    ///  Nothing is kept about a span,
    ///  so a value recorded on one is dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// record() {}
    /// ```
    fn record(
        &self,
        _span: &Id,
        _values: &tracing::span::Record<'_>,
    ) {
    }

    /// What:
    ///  `record_follows_from(span, follows)` takes a causal link between two spans.
    /// Why:
    ///  Nothing is kept about a span,
    ///  so a link between two of them is dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordFollowsFrom() {}
    /// ```
    fn record_follows_from(
        &self,
        _span: &Id,
        _follows: &Id,
    ) {
    }

    /// What:
    ///  `event(event)` says one line where this program has always said it:
    ///  the level's word,
    ///  the time,
    ///  the program's own name,
    ///  the event's tag and its message,
    ///  built by the one builder every diagnostic line has taken.
    /// Why:
    ///  The switches belong to the line and not to the callsite,
    ///  the masking must be the one the program has always used,
    ///  and the write must stay off the calling thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// event(e) { const level = e.level; if (level === 'debug' && !verboseEnabled()) return; if (level === 'warn' && warningsSuppressed()) return; const f = fieldsOf(e); if (!f.tag) return; writeLine(diagnosticLine(levelWord(level), nowIso(), prefix(), f.tag, f.message)); }
    /// ```
    fn event(
        &self,
        event: &Event<'_>,
    ) {
        // The level the line prints, read from the event's own metadata.
        let level: &Level = event.metadata().level();
        // The debug switch, which is this program's and is read at the moment the line is said.
        if *level == Level::DEBUG && !verbose_enabled() {
            return;
        }
        // The warning switch, read at the same moment.
        if *level == Level::WARN && warnings_suppressed() {
            return;
        }
        // The values a line of this program carries.
        let mut fields: TheFieldsOfOneLine = TheFieldsOfOneLine::default();
        event.record(&mut fields);
        // A line that asks for the service log's route is an entry of that log, as `service_error!` wrote it: the
        //  priority is the level's, and the entry carries the time field a reader filters the journal by.
        if fields.route == THE_SERVICE_LOG_ROUTE
            && let Some(entry) = the_service_log_entry()
        {
            entry(level, fields.message.as_str());
            return;
        }
        // A line of this program states its tag as a field, so an event that states none is another crate's tracer event.
        if fields.tag.is_empty() {
            return;
        }
        // The line every diagnostic has taken, built once and handed to the thread that writes it.
        let line: String = diagnostic_line(
            level_word(level),
            now_iso().as_str(),
            prefix(),
            fields.tag.as_str(),
            fields.message.as_str(),
        );
        write_line(line.as_str());
    }

    /// What:
    ///  `enter(span)` takes that a span was entered.
    /// Why:
    ///  Nothing is kept about a span,
    ///  so entering one changes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// enter() {}
    /// ```
    fn enter(
        &self,
        _span: &Id,
    ) {
    }

    /// What:
    ///  `exit(span)` takes that a span was left.
    /// Why:
    ///  Nothing is kept about a span,
    ///  so leaving one changes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exit() {}
    /// ```
    fn exit(
        &self,
        _span: &Id,
    ) {
    }
}

/// What:
///  The one installation this process makes,
///  so a second call costs one atomic read and installs nothing again.
/// Why:
///  The tracer holds one subscriber for the process,
///  and installing a second answers an error,
///  so the program installs its layer once and every caller after it finds that done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const installed = new OnceLock();
/// ```
static THE_LAYER_IS_INSTALLED: OnceLock<()> = OnceLock::new();

/// What:
///  Install the one output layer that says every line this program and a lifted library write through a tracer.
/// Why:
///  A lifted library may not name a file of this program,
///  so a library's line exists only after its caller installs an output,
///  and the program's start installs this one before anything can say a line
///  (`src/main.rs`).
///  A line said before that installation reaches no output at all,
///  which is why the program's own two calls install it as well:
///  a control of this crate runs the door in a test binary whose start is no `main`.
///  The interest cache is rebuilt after the installation,
///  because a callsite reached before it was answered against no subscriber and would stay silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const installTheOutputLayer = () => once(() => { setGlobalDefault(new TheOutputLayer()); rebuildInterestCache(); });
/// ```
pub fn install_the_output_layer() {
    THE_LAYER_IS_INSTALLED.get_or_init(install_the_one_output_layer);
}

/// What:
///  Set the program's output layer as the process's one subscriber and refresh registered callsites.
/// Why:
///  `OnceLock::get_or_init` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installTheOneOutputLayer(): void {
///   setGlobalDefault(new TheOutputLayer());
///   rebuildInterestCache();
/// }
/// ```
fn install_the_one_output_layer() {
    // What: the program's output layer becomes the process's one subscriber; the answer is an error only where a
    //       subscriber already stands, which no run of this program does.
    // Why:  a line said through a tracer reaches its subscriber and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setGlobalDefault(new TheOutputLayer());
    // ```
    let _already_installed = tracing::subscriber::set_global_default(TheOutputLayer);
    // What: every callsite the tracer registered before this line is asked again.
    // Why:  a callsite is answered once, so one reached before the installation would stay silent for the process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rebuildInterestCache();
    // ```
    tracing::callsite::rebuild_interest_cache();
}

/// What:
///  Print a debug diagnostic through the program's output layer,
///  which says it only when verbose diagnostics are on.
///       `tag` names the function or module boundary,
///  as the incumbent's tagged loggers do.
/// Why:
///   Decisions such as "owner alive,
///  skipping" are invisible otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tagged({ tag }).debug(message);
/// ```
pub fn debug(
    tag: &str,
    message: &str,
) {
    install_the_output_layer();
    tracing::debug!(tag = tag, message = message);
}

/// What:
///  Print a warning through the program's output layer,
///  which says it unless warnings are suppressed.
/// Why:
///   Conditions the user should know about that do not fail the command,
///  such as a landed-capture record that could not be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tagged({ tag }).warn(message);
/// ```
pub fn warn(
    tag: &str,
    message: &str,
) {
    install_the_output_layer();
    tracing::warn!(tag = tag, message = message);
}

/// The door's own words stay out of the release executable.
#[cfg(test)]
#[path = "debug_and_warning_lines_on_standard_error_tests.rs"]
mod tests;
