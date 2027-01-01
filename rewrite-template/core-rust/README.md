# Rewrite templates

[before-enter](../../before-enter/cli/README.md) rewrites shell input.
[async-prompt](../../async-prompt/cli/README.md) rewrites prompt values.
They use this Rust library to check the same JavaScript-style lookups when they load a configuration.

For the pattern `(?<animal>cat) eats (fish)` in `My cat eats fish today`,
the template `${animal} likes ${match[2]}` produces `cat likes fish`.
The caller keeps the text outside the match.

- `${match[0]}` gives the whole match,
  `cat eats fish`.
- `${match[1]}` and `${animal}` give `cat`.
  Numbering follows the opening parentheses of capturing groups,
  including named groups.
- `${animal.length}` and `${match[1].length}` give `3`.
  Length counts UTF-16 code units as in JavaScript.
  A captured `🐈` has length `2`.
- A declared group skipped by the match gives empty text and length `0`.
  A reference to an undeclared group is an error.
- `$$` emits a dollar sign.
  For example,
  `$${HOME}` leaves `${HOME}` in the output.
  Captured text is copied once without interpreting any placeholders in it.

Every declared capture name must be legal both in Rust's `regex` and as a JavaScript module variable.
This project imposes that second restriction even when no replacement reads the group.
It leaves dots and brackets available for length and indexing.
The parser supports these specific lookups without executing JavaScript.
The [syntax decision](../../../doc/decision/javascript-style-rewrite-templates.md) explains the limits.

## Using the library

Call `Template::compile` with the replacement and its compiled `regex::Regex`.
For each match from that pattern,
pass a reference to its `regex::Captures` to `Template::expand`.
For patterns without a replacement,
call `validate_capture_names` directly.
