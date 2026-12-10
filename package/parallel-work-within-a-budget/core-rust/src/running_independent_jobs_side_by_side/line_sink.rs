//! What:
//!  The place one line of progress goes,
//! as a trait a struct can implement.
//! Why:
//!  The ordered runner hands every item a sink that sends each line to the consumer with the item's index,
//! and a conversion says
//!  its progress through whatever sink it is given.
//! A sink that carries state (the sender and the index) is a named struct
//!  instead of a closure,
//! so the code that says lines is the same whether a thread or a test supplies the sink.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface LineSink { say(text: string): void }
//! ```

/// What:
///  Where one item says its lines while it runs.
/// Why:
///   The runner sends each line to the consumer with the item's index,
/// which a plain function cannot know;
/// the sink carries it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface LineSink { say(text: string): void }
/// ```
pub trait LineSink {
    /// Say one line.
    fn say(
        &mut self,
        text: &str,
    );
}

/// A list of text is a sink that keeps every line in the order it was said,
/// for the places that report the lines after the work.
impl LineSink for Vec<String> {
    fn say(
        &mut self,
        text: &str,
    ) {
        self.push(text.to_string());
    }
}

/// Any closure that says one line is a sink,
/// so a caller can hand `&mut |text: &str| { .. }` where a sink is asked for.
/// Why here and not in the controls:
///   a closure is no one's own type,
///   so only the crate that declares the trait may implement it for one:
///   a program that hands a closure to a runner of this crate can write neither `impl LineSink for F` nor
///   `impl LineSink for |text: &str|` of its own,
/// and the blanket impl that stood in a control file of the
///   program's own crate does not follow the trait across the crate boundary.
///   It stays behind the switch a test target turns on,
/// because a release caller has no closure to hand in.
#[cfg(any(test, feature = "test-only-switches"))]
impl<Say: FnMut(&str)> LineSink for Say {
    fn say(
        &mut self,
        text: &str,
    ) {
        self(text);
    }
}

/// Line sink controls stay out of the release executable.
#[cfg(test)]
#[path = "line_sink_tests.rs"]
mod tests;
