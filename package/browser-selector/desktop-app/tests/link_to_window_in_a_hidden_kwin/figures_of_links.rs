//! The numbers of links as a person reads them.

/// One measured link.
/// What:
///     `Link` of the file beside this one.
/// Why:
///     These are its numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Link } from './one_link.ts';
/// ```
use crate::one_link::Link;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     Every number here is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     A span as milliseconds with two places,
///     as text.
/// Why:
///     Every number is printed the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ms = (span: number) => span.toFixed(2);
/// ```
pub fn ms(span: Duration) -> String {
    // `.as_secs_f64()` is the span in seconds as a fraction; `{:.2}` writes it with two places.
    return format!("{:.2}", span.as_secs_f64() * 1_000.0);
}

/// What:
///     The middle of the spans `of` takes from each link:
///     for an odd number of links the one in the middle of the ordered list,
///     for an even number the later of the two middle ones.
///     `impl Fn(&Link) -> Duration` is a closure that reads one span from a link.
/// Why:
///     One slow link among many says little about the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function median(links: Link[], of: (link: Link) => number): number;
/// ```
pub fn median(
    links: &[Link],
    of: impl Fn(&Link) -> Duration,
) -> Duration {
    // What:     `.iter().map(of).collect()` reads the span of each link into a list; `.sort()` orders it;
    //           `spans[spans.len() / 2]` is the middle one. `assert!` stops the test on an empty list.
    // Why:      No link, no middle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spans = links.map(of).sort((a, b) => a - b); return spans[Math.floor(spans.length / 2)];
    // ```
    assert!(!links.is_empty(), "no link was measured");
    let mut spans: Vec<Duration> = links.iter().map(of).collect();
    spans.sort();
    return spans[spans.len() / 2];
}

/// The longest of the spans `of` takes from each link.
pub fn slowest(
    links: &[Link],
    of: impl Fn(&Link) -> Duration,
) -> Duration {
    // `.max().unwrap_or_default()` is the largest, or zero for no links.
    return links.iter().map(of).max().unwrap_or_default();
}

/// Prints one link's numbers on one line.
pub fn print_a_link(
    name: &str,
    link: &Link,
) {
    // What:     `println!` writes a line to standard output; each `{}` takes the next argument.
    // Why:      `nextest` shows it for a failed test, and always with `--no-capture` or
    //           `--success-output immediate`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`${name}: shown after ${ms(link.elapsed)} ms ...`);
    // ```
    println!(
        "{name}: shown after {} ms; judged {} ms; waited for a processor {} ms (client {}, server {}, KWin {}, \
         starting the client {}); ran {} ms (client {}, server {}, KWin {}); KWin took the frame {} ms after its commit; \
         major page faults: client {}, server {}",
        ms(link.elapsed),
        ms(link.judged()),
        ms(link.waited()),
        ms(link.client.waited),
        ms(link.server.waited),
        ms(link.kwin.waited),
        ms(link.starting),
        ms(link.worked()),
        ms(link.client.ran),
        ms(link.server.ran),
        ms(link.kwin.ran),
        ms(link.drawing_by_kwin),
        link.client_major_faults,
        link.server_major_faults,
    );
}

/// Prints the middle and the slowest of the links with a running server.
pub fn print_the_summary(links: &[Link]) {
    println!(
        "{} links with a running server: judged median {} ms, slowest {} ms; shown after median {} ms, slowest {} ms; \
         waited median {} ms, most {} ms; ran median {} ms (client {}, server {}, KWin {})",
        links.len(),
        ms(median(links, Link::judged)),
        ms(slowest(links, Link::judged)),
        ms(median(links, |link| return link.elapsed)),
        ms(slowest(links, |link| return link.elapsed)),
        ms(median(links, Link::waited)),
        ms(slowest(links, Link::waited)),
        ms(median(links, Link::worked)),
        ms(median(links, |link| return link.client.ran)),
        ms(median(links, |link| return link.server.ran)),
        ms(median(links, |link| return link.kwin.ran)),
    );
}
