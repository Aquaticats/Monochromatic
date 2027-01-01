# Quoting a word for every shell

Quotes a word so bash,
zsh,
ksh and fish read it back as the same bytes,
and says what to type in pwsh where a word has no spelling all five shells read alike.
The library is `monochromatic_quoting_a_word_for_every_shell`.

A path or a kernel argument can hold spaces,
quotes,
`;`,
`$(...)` or bytes that are not UTF-8.
Printed bare,
a pasted command runs what follows the separator or substitution,
or passes the wrong arguments.
`shell_quote` takes the bytes and answers one word the four shells read back unchanged,
writing a control character or a byte that is not UTF-8 through the shell's own `printf`.
`shell_quote_on_one_line` answers the same word with a line break or a tab also written through that `printf`,
for a caller whose printed line must stay one line of printable characters.
A word that ends in a line break is the one it cannot spell for fish,
which then refuses the command.
`operand_after_the_end_of_options` puts `--` before the word,
and `operand_under_a_dot_slash` puts `./` before a word that starts with a dash for a program that refuses `--`.

Where no spelling is read alike by all five shells,
the word keeps the four shells' form and the process remembers the fallback spelling (`remember_fallback`).
`pwsh_note_for_line` answers the one short sentence a line adds then,
naming the word to type in pwsh or that pwsh cannot pass the name.
The registry keeps only the newest fallback words a line can need,
and lives once per process,
so every crate that links this library shares it.

## Tests

The quoting controls stand beside `shell_quotes.rs` and are declared behind `#[cfg(test)]`,
so a release build compiles none of them.
They check the form of each kind of value,
a round trip through a real shell,
and the pwsh note and its fallback registry.
A control that asks every real shell for every kind of word stands in the Git wrapper package that uses it.

## Speed test

No speed test of this crate stands:
its own cost is the caller's,
and its controls count words and bytes rather than time.
