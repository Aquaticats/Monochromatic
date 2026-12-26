# Nothing checks the layout of data files

Decided by the owner on 2026-12-26,
asked whether the configuration files are formatted once and checked from then on:
"And yes,
drop the check,
since this is whitespace-only."

The task `//:lint.dprint` listed the TOML,
JSON,
YAML,
CSS,
HTML and SVG files that did not have the layout `dprint` gives them.
No job had ever run it,
and on 2026-12-26 it named 1,244 files.
The task and its step in `//:lint` are removed.

- `//:format` still gives these files that layout for whoever runs it.
- `monochromatic-lint`,
  this repository's own linter,
  checks Markdown,
  Rust and the package lists around them;
  it has no rule about the layout of these files.
- Whether such a file can be read at all shows where it is used:
  a build,
  a test or `file-enforcer` fails on a broken one.
