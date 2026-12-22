//! What:
//!  What a guest driver reads out of `mvm list`:
//!  whether a guest name is
//!  already held,
//!  and every distinct machine name under a round's prefix.
//! Why:
//!  A driver that creates a guest refuses a name `mvm list` already reports,
//!  because `mvm create` on a name another run holds could adopt that run's
//!  guest.
//!  The listing pads each name to a column and follows it with the
//!  guest's state,
//!  so the name is the line's first word.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function holdsGuestName({ listing, name }: { listing: string; name: string }): boolean;
//! export function namesOfThePrefixInAListing({ listing, prefix }: { listing: string; prefix: string }): readonly string[];
//! ```

/// What:
///  Whether a guest of one name is already listed.
///  Both texts are borrowed `&str` slices for this read only (sibling
///  `String` would force the caller to allocate);
///  `bool` is the yes-or-no
///  answer.
/// Why:
///  A driver refuses a name whose line begins with it before creating a
///  guest,
///  so another run's guest is never adopted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsGuestName({ listing, name }: { listing: string; name: string }): boolean {
///   for (const line of listing.split('\n')) {
///     if (line.trimStart().startsWith(name)) return true;
///   }
///   return false;
/// }
/// ```
pub fn holds_guest_name(listing: &str, name: &str) -> bool {
    // What: `listing.split('\n')` walks each listing line, including the
    // trailing empty text after a final newline, as the TypeScript does.
    // Why: The listing prints one guest per line and the name is compared at
    // the start of each line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of listing.split('\n')) { ... }
    // ```
    for line in listing.split('\n') {
        // What: `line.trim_start()` skips leading whitespace and `.starts_with`
        // tests whether the remaining text begins with the requested name.
        // Why: The listing may pad leading whitespace and must not match a
        // name appearing later in another guest's row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.trimStart().startsWith(name)) return true;
        // ```
        if line.trim_start().starts_with(name) {
            // What: `true` is the present-branch boolean value.
            // Why: One matching line proves the guest name is listed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            return true;
        }
    }
    // What: `false` is the absent-branch boolean value.
    // Why: No line began with the name, so the run may create the guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
///  Every machine one round's prefix holds in a listing,
///  in the order the
///  listing printed them,
///  each name once.
///  Both inputs are borrowed `&str` slices (sibling `String` would copy the
///  listing);
///  the returned `Vec<String>` owns the collected names because
///  each name is a slice of a line that is not kept.
/// Why:
///  A round owns exactly the machines its prefix names,
///  and a destroy scan
///  must see each name once in the listing's own order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOfThePrefixInAListing({ listing, prefix }: { listing: string; prefix: string }): readonly string[] {
///   const names: string[] = [];
///   for (const line of listing.split('\n')) {
///     const trimmed = line.trimStart();
///     const [firstWord] = trimmed.split(' ', 1);
///     if (firstWord === undefined) continue;
///     if (!firstWord.startsWith(prefix)) continue;
///     if (names.includes(firstWord)) continue;
///     names.push(firstWord);
///   }
///   return names;
/// }
/// ```
pub fn names_of_the_prefix_in_a_listing(listing: &str, prefix: &str) -> Vec<String> {
    // What: `Vec::new()` creates an empty growable list of owned names.
    // Why: Names are collected in the listing's own order without duplicates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<String> = Vec::new();
    // What: `listing.split('\n')` visits each row and the trailing empty row
    // after a final newline.
    // Why: Every listing line can contribute a machine name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of listing.split('\n')) { ... }
    // ```
    for line in listing.split('\n') {
        // What: `line.trim_start()` borrows the row without its leading
        // whitespace.
        // Why: The first word begins after any indentation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trimStart();
        // ```
        let trimmed: &str = line.trim_start();
        // What: `.split(' ').next()` borrows the optional first text before
        // the first ASCII space (only a single space ends the name).
        // Why: `mvm list` ends the name column with spaces, while tabs stay
        // inside the first word just as the TypeScript split does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [firstWord] = trimmed.split(' ', 1);
        // ```
        let first_word: Option<&str> = trimmed.split(' ').next();
        // What: `let Some(word) = first_word` binds the first word when the
        // split produced one (the Option branch).
        // Why: The guard keeps the port shape and handles an unexpected
        // missing word without indexing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (firstWord === undefined) continue;
        // ```
        let Some(word) = first_word else {
            // What: `continue` skips a row with no first word.
            // Why: Only rows with a word can name a machine.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        };
        // What: `.starts_with(prefix)` tests whether the row's name starts
        // with the round's prefix.
        // Why: The prefix says which machines are the round's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!firstWord.startsWith(prefix)) continue;
        // ```
        if !word.starts_with(prefix) {
            // What: `continue` skips a row of another round.
            // Why: Only the round's own prefix belongs in the answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What: `.iter().any(|seen| seen == word)` tests whether the name was
        // already collected.
        // Why: A repeated row is one machine and appears once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (names.includes(firstWord)) continue;
        // ```
        let already_seen: bool = names.iter().any(|seen| return seen == word);
        if already_seen {
            // What: `continue` skips a duplicate name.
            // Why: The result holds each name once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What: `.to_owned()` copies the borrowed word into an owned `String`.
        // Why: The listing is borrowed and the returned names outlive it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // names.push(firstWord);
        // ```
        names.push(word.to_owned());
    }
    // What: Return the collected names vector.
    // Why: The caller records or destroys exactly these machines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names;
    // ```
    return names;
}
