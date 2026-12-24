# monochromatic-drive-answer

Says what a failed question about a file or a folder means:
nothing is there any more,
the system does not let this program read it,
or the drive gave no answer.
It also says which listed paths to keep
when a walk could not ask about everything.

It is for a program that keeps a list of what is on a drive
and must not forget it because the drive was pulled out.
It is not published to a registry.
The desktop music player uses it by path.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use monochromatic_drive_answer::{Failure, what_a_failure_says};

let opened = std::path::Path::new("/run/media/me/stick");
let path = opened.join("pictures");
if let Err(error) = std::fs::metadata(&path) {
    match what_a_failure_says(&error, &path, opened) {
        Failure::Gone => println!("forget it"),
        Failure::Denied => println!("keep it, and say the system refuses"),
        Failure::Silent => println!("keep it: nothing is known"),
    }
}
```

## The answers

- A refusal (`PermissionDenied`:
  missing rights,
  or macOS privacy protection)
  is `Denied` wherever it happens,
  at the opened folder too.
- "Not found" and "not a directory" are `Gone` only below an opened folder
  that can be listed and holds at least one entry.
  At the opened folder itself they are `Silent`.
- Every other failure is `Silent`:
  an input or output error,
  a lost connection,
  a timeout,
  a stale handle.

`opened_folder_answers` counts an empty folder as silent,
because a mount point looks like that after its drive went.
The price is that a folder somebody emptied to the last entry,
hidden entries included,
is not believed to be empty.

## Keeping what gave no answer

`SilentPlaces` and `lies_at_or_below` say whether a path is,
or lies below,
one that gave no answer.
`keep_what_gave_no_answer` puts the listed entries a walk could not ask about back into its result,
and then has the caller's function sort it.

## Waiting

Nothing here starts a thread or has a time limit.
A question to a drive that does not answer is held for as long as the system holds it,
so ask on a thread that may wait.

## Tests

The tests that make a real refusal use permission bits and run on Unix only;
an account that reads everything,
such as root,
skips the check and says so.
