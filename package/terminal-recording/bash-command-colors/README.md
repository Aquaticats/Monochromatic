# Parts of a typed bash command

Says which parts of a bash command are command names,
options,
strings and so on.
[The terminal recorder](../recorder/README.md) starts it to color what was typed in a finished bash recording:
bash itself prints that in one color,
and [the owner decided](../../../doc/planning/terminal-recordings-in-every-cli-readme.md) to add the colors afterwards.

It reads bash with `tree-sitter-bash`,
the grammar [`before-enter`](../../before-enter/cli/README.md) uses,
and with the highlighting query that comes with it.
It knows nothing about colors or recordings.

## Use

Standard input is a JSON list of commands,
and standard output is a JSON list with the parts of each:

```sh
# package/terminal-recording/bash-command-colors
echo '["git commit --quiet"]' | target/release/bash-command-colors
```

```json
[[{"start":0,"end":3,"kind":"command"},{"start":11,"end":18,"kind":"option"}]]
```

- `start` and `end` count characters,
  and `end` is the place behind the last one.
- `kind` is `command`,
  `option`,
  `string`,
  `variable`,
  `keyword`,
  `operator`,
  `file-descriptor` or `comment`.
- Text that is none of these,
  such as a plain argument,
  is left out.
- An unfinished or broken command gives the parts that can be named.

## Checks

```sh
# Repository root
pants --no-pantsd export-codegen //package/terminal-recording/bash-command-colors:test
pants --no-pantsd export-codegen //package/terminal-recording/bash-command-colors:lint
```
