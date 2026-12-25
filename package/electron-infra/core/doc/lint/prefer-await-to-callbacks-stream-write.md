# `promise/prefer-await-to-callbacks` suppression on a socket's `_write`

`src/wayland-control.ts` `keepReadingAfterAFailedWrite` replaces the `_write` of one `net.Socket`,
so a failed write does not destroy the socket while the server's answer waits unread.
Oxlint reports the third parameter of that function and the call to it.

## Why the shape exists

`_write(chunk, encoding, callback)` is the step Node's stream calls to write one chunk.
The step reports its end only by calling `callback`,
with an error when it failed:
there is no promise to return or await,
and the signature is Node's,
not ours.

## Why config cannot resolve it

The rule takes no options.
Its source at the locked version,
[`prefer_await_to_callbacks.rs` of `oxlint_v1.99.0`][rule-source],
reports a function whose last parameter is named `callback` or `cb`,
and a call to a function of either name.
Giving the parameter another name would silence the report and leave the code as it is,
so the two lines are suppressed where the reason can be read.

## Sources

- Rule behaviour:
  [`prefer_await_to_callbacks.rs`][rule-source],
  `check_last_params_for_callback`.
- Forcing constraint:
  [Node's `writable._write`](https://nodejs.org/api/stream.html#writable_writechunk-encoding-callback).

[rule-source]: https://github.com/oxc-project/oxc/blob/oxlint_v1.99.0/crates/oxc_linter/src/rules/promise/prefer_await_to_callbacks.rs
