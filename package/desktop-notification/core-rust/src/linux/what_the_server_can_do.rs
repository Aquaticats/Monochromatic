//! What the notification server says it can do and who it says it is,
//! and the form the body of a notification takes for it,
//! Linux only.

/// What:
///     `Proxy` is the client's stand-in for one object on the bus:
///     a method called on it is sent to the program that serves the object.
/// Why:
///     The question about what the server can do goes through the notification service's proxy,
///     which the caller already holds for its `Notify` call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Proxy } from 'some-dbus-client';
/// ```
use zbus::Proxy;

/// A moment on a clock that never goes back.
/// What:
///     `Instant` is such a moment.
/// Why:
///     A question that belongs to a longer piece of work ends with that work's time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()`.
/// ```
use std::time::Instant;

/// Imports the bound on a wait that the caller chooses.
use crate::linux::dbus_step_bound::within;
/// What:
///     `step` runs one bus call and waits for it on this thread,
///     for a bounded time.
/// Why:
///     A server that never answers the question must not hold the app's thread for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { step } from './dbus_step_bound';
/// ```
use crate::linux::dbus_step_bound::step;

/// What:
///     `Abilities` is the part of the server's list of capabilities that changes what is sent.
///     `#[derive(Clone, Copy, Debug)]` writes,
///     while the program is built,
///     what lets the value be copied like a number and printed for a log.
///     `pub(crate)` lets the rest of this library use it and nothing outside.
/// Why:
///     Two yes-or-no answers are all the calls need from the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Abilities = { actions: boolean; bodyMarkup: boolean };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct Abilities {
    /// The server draws buttons (`actions`).
    pub(crate) actions: bool,
    /// The server reads markup in the body (`body-markup`).
    pub(crate) body_markup: bool,
}

/// What:
///     `ServerAnswer` is what the server of one connection answered,
///     once it was asked.
///     `Option<Abilities>` is "abilities or nothing":
///     `None` until the question was asked.
///     `Default` gives the value that has not asked.
/// Why:
///     Whoever keeps a connection keeps one of these beside it,
///     so the server is asked once for the connection and not for each notification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerAnswer = { known?: Abilities };
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ServerAnswer {
    /// The answer,
    /// once there is one.
    known: Option<Abilities>,
    /// Whether the server is Plasma,
    /// once it said who it is.
    plasma: Option<bool>,
}

/// Methods of `ServerAnswer`.
impl ServerAnswer {
    /// What:
    ///     `abilities` gives what the server can do,
    ///     asking it at the first call only.
    ///     `&mut self` lets the method write the answer into the record it is called on.
    ///     `&Proxy<'_>` lends the proxy;
    ///     `'_` stands for however long the proxy's connection is borrowed.
    /// Why:
    ///     A server whose list cannot be read,
    ///     because it refuses or never answers,
    ///     counts as one that can do neither,
    ///     so it still gets the text,
    ///     as it was given.
    ///     That is kept too,
    ///     so it is not waited for again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// abilities(proxy: Proxy): Abilities
    /// ```
    pub(crate) fn abilities(
        &mut self,
        proxy: &Proxy<'_>,
    ) -> Abilities {
        // What:     `if let Some(known) = self.known` runs the block only when there is an answer,
        //           and names it `known`. `Some(..)` is the "there is one" case of `Option`.
        // Why:      The server was asked already.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.known !== undefined) return this.known;
        // ```
        if let Some(known) = self.known {
            return known;
        }
        // What:     `zbus::Result<Vec<String>>` is either a list of texts or the bus's error;
        //           `Vec<String>` is a growable list (its sibling `&[String]` only borrows one).
        //           `&()` is an empty argument list, lent to the call.
        // Why:      The list is read once, here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = await proxy.call<string[]>('GetCapabilities');
        // ```
        let listed: zbus::Result<Vec<String>> = step(proxy.call("GetCapabilities", &()));
        // What:     `match` picks one branch for success (`Ok`) and one for failure (`Err`).
        //           `%error` writes the error's own words into the log line.
        //           `Vec::new()` is an empty list.
        // Why:      No list means no ability, and the failure is logged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let names: string[] = [];
        // try { names = await listed; } catch (error) { log.debug(error); }
        // ```
        let names = match listed {
            Ok(names) => names,
            Err(error) => {
                tracing::debug!(%error, "the notification server's capabilities could not be read");
                Vec::new()
            }
        };
        // What:     `.iter().any(...)` is TypeScript's `.some(...)`;
        //           `|name| return name == "actions"` is an arrow function.
        // Why:      Keep the two names that change what is sent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = { actions: names.includes('actions'), bodyMarkup: names.includes('body-markup') };
        // ```
        let found = Abilities {
            actions: names.iter().any(|name| return name == "actions"),
            body_markup: names.iter().any(|name| return name == "body-markup"),
        };
        // Keep the answer for the next call.
        self.known = Some(found);
        return found;
    }

    /// What:
    ///     `is_plasma` says whether the server is Plasma,
    ///     asking it who it is with `GetServerInformation`,
    ///     which answers its name,
    ///     vendor,
    ///     version and specification version.
    ///     The question ends at `deadline`.
    ///     `bool` is TypeScript's `boolean`.
    /// Why:
    ///     Plasma is the one server that reads a channel's file,
    ///     so on another nothing is written.
    ///     The server itself is asked,
    ///     not the desktop's name in a variable:
    ///     a service or a shell may lack that variable,
    ///     and a Plasma session may run another notification server.
    ///     Only an answer is kept.
    ///     A question that failed is put again at the next need.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isPlasma(proxy: Proxy, deadline: number): boolean
    /// ```
    pub(crate) fn is_plasma(
        &mut self,
        proxy: &Proxy<'_>,
        deadline: Instant,
    ) -> bool {
        if let Some(known) = self.plasma {
            return known;
        }
        // What:     `(String, String, String, String)` is the four texts of the answer as one value.
        //           `within` ends the wait after the time left and `block_on` runs it on this thread.
        // Why:      The call is bounded by the work it belongs to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [name, vendor] = await Promise.race([proxy.GetServerInformation(), sleep(deadline - now)]);
        // ```
        let asked: zbus::Result<(String, String, String, String)> = zbus::block_on(within(
            deadline.saturating_duration_since(Instant::now()),
            proxy.call("GetServerInformation", &()),
        ));
        // `(name, vendor, _, _)` takes the first two texts and ignores the others.
        match asked {
            Ok((name, vendor, _, _)) => {
                // What Plasma answers (`libnotificationmanager/server_p.cpp` of Plasma 6.8.4).
                let plasma: bool = name == "Plasma" && vendor == "KDE";
                self.plasma = Some(plasma);
                return plasma;
            }
            Err(error) => {
                tracing::debug!(%error, "the notification server did not say who it is");
                return false;
            }
        }
    }

    /// What:
    ///     `body_to_send` turns the caller's plain `text` into the body the server has to get to show it.
    ///     `&str` is a borrowed view of a text and `String` an owned one,
    ///     so the result is the caller's to keep.
    /// Why:
    ///     A server that reads markup would take `<file>` for an element and drop it;
    ///     one that does not would show the entities.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bodyToSend(proxy: Proxy, text: string): string
    /// ```
    pub(crate) fn body_to_send(
        &mut self,
        proxy: &Proxy<'_>,
        text: &str,
    ) -> String {
        // The encoded form is made first: it also tells whether there is anything to ask about.
        let marked = as_markup(text);
        // What:     `&&` is "and", and evaluates its right side only when the left one holds.
        // Why:      A text that reads the same either way needs no question to the server.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (marked !== text && this.abilities(proxy).bodyMarkup) return marked;
        // ```
        if marked != text && self.abilities(proxy).body_markup {
            return marked;
        }
        // What:     `.to_string()` copies the borrowed text into an owned `String`.
        // Why:      Both branches hand back an owned text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        return text.to_string();
    }
}

/// What:
///     `as_markup` writes `text` so that the markup of the specification shows it character for character.
///     The three characters that start or end an element or an entity are written as entities.
///     Quotes and line breaks stay as they are:
///     between elements they mean only themselves,
///     and Plasma makes its line breaks from them.
///     The characters XML cannot hold at all
///     (most control characters,
///     U+FFFE and U+FFFF) are left out,
///     because Plasma 6.8.4 cuts a body off at the first one it meets.
/// Why:
///     A file name,
///     an error message or a command may hold any of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asMarkup = (text: string): string => [...text].map(encodeCharacter).join('');
/// ```
fn as_markup(text: &str) -> String {
    // What:     `String::with_capacity(n)` is an empty text with room for `n` bytes already set aside;
    //           `mut` allows adding to it.
    // Why:      The result is built one piece at a time and is at least as long as the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let made = '';
    // ```
    let mut made = String::with_capacity(text.len());
    // What:     `for character in text.chars()` runs the block once for each character, never for part of one.
    // Why:      Each character is looked at once, so the time grows with the length of the text only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) {}
    // ```
    for character in text.chars() {
        // What:     `match` picks the first branch that fits. `a | b` fits either, `..=` is a range that
        //           includes its end, `'\u{1f}'` is the character with that number, and `other` is the rest.
        //           `push_str` adds a text and `push` one character. `{}` does nothing.
        // Why:      This is the whole encoding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (character) { case '&': made += '&amp;'; break; /* ... */ default: made += character; }
        // ```
        match character {
            '&' => made.push_str("&amp;"),
            '<' => made.push_str("&lt;"),
            '>' => made.push_str("&gt;"),
            // XML takes these three control characters as they are.
            '\t' | '\n' | '\r' => made.push(character),
            // It holds no other one below a space, nor these two.
            '\u{0}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {}
            other => made.push(other),
        }
    }
    return made;
}
