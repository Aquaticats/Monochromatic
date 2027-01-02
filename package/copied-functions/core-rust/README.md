# monochromatic-copied-functions

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Finds the functions in one Rust or TypeScript file,
and gives each body a checksum that is the same in every build and on every machine.

The crate reads only the bytes the caller hands in.
It opens no file,
reads no path,
starts no thread or process,
reads no environment and asks no Git.
The caller decides how large a file may be.

## What it answers

`functions_in(source: &[u8], language: Language, fewest_code_lines: usize)`
returns a list of `Function` records.
Each record holds:

- `name`:
  the function name as written,
  including a Rust raw identifier's `r#` prefix;
- `first_line`:
  the one-based line number where the declaration starts;
- `code_lines`:
  how many non-blank,
  non-comment body lines the function holds;
- `body_checksum`:
  the stable hash of those body lines after trimming spaces at both ends.

`Language` is either `Rust` or `TypeScript`.
`fewest_code_lines` is passed by the caller on every call;
the crate holds no threshold constant.
A call that passes a number counts only functions with at least that many code lines;
the commit check passes five.

The source bytes need not be valid UTF-8.
Bytes that are not valid UTF-8 give an empty list,
never an error and never a panic.
A malformed or half-written region that does not form a complete function is skipped,
so a file whose text cannot be read as the language still gives no error and no panic;
any complete functions the scanner recognized before it come back.
The crate has no error type.
One leading UTF-8 byte order mark is ignored,
and Windows `\r\n` line ends are read as `\n`.

## What counts

- A body line is a line inside the function's braces that holds code after comments are removed
  and blank lines are dropped.
  A line holding only a comment is dropped;
  a trailing comment is removed before the line is counted and hashed.
- A TypeScript object parameter or an object return type opens a `{` before the body does.
  The scanner keeps a declaration pending until the last line at the declaration's indentation
  ending in `{` before the closing `}`.
- The declaration line and the opening and closing braces are not body lines.
  The closing brace is the first line at the declaration's indentation starting with `}`
  that does not end with `{`;
  a line like `} else {` is not the closing line.
- Functions inside `impl`,
  `trait` and `mod` blocks are found.
  A function declared inside another function is not reported separately;
  its lines belong to the outer function's body.
- A declaration without a body,
  such as a trait method ending in `;`
  or a TypeScript overload signature ending in `;`,
  is not reported.
- Two bodies are the same when their trimmed code lines are the same.
  The function name and its inputs do not enter the checksum,
  so a renamed copy with different parameters still gets the same checksum.
- `body_checksum` is computed with `StableSipHasher128` from `rustc-stable-hash`,
  the Rust compiler's cross-platform stable hasher.
  It is not the standard library's `DefaultHasher`,
  whose algorithm is not promised across releases or machines.
  Each trimmed code line is fed followed by one newline byte,
  so line boundaries are part of the hashed text.

## How it reads, and what it misses

The scanner is a line heuristic,
not a parser.
It does not bring `syn` or `oxc_parser` into a program that runs at every commit.
It reads the source in one pass and uses no recursion:

- The text is split on line breaks and each line is lexed once.
- Comments and string contents are masked to spaces for structure,
  while code with comments removed is kept at the same character positions for hashing.
  Rust nested block comments,
  normal and raw strings,
  character literals and lifetimes,
  and TypeScript comments,
  quoted strings and template literals are recognized.
- A declaration starts at a line whose trimmed masked text begins
  `fn` with Rust visibility and qualifiers,
  or `function` with TypeScript `export`,
  `default`,
  `declare`,
  `async` and `*`.
- The scanner keeps one pending declaration and one body at a time,
  so memory besides the answer is the size of one line.

What it does not find:

- Arrow functions and function-valued constants (`const f = () => { ... }`).
- TypeScript class and object methods written without the `function` keyword.
- Functions written after other code on the same line.
- Functions whose formatting breaks the indentation rules above,
  for example a closing brace at another indentation.
- A function whose body never closes before the end of the file.
- Macro-generated functions and code removed by conditional compilation.
- A function inside a TypeScript template literal's `${ ... }` expression,
  because the whole template literal is masked as a string.
- Braces or keywords inside TypeScript regular-expression literals,
  because regular-expression literals are not recognized and their characters are read as code.
- Functions that differ only in words (the crate compares code text,
  not meaning).
- A closing brace or opening brace hidden in a multi-line string for languages other than the ones
  whose string rules are listed above.

## Time and size

Time grows linearly with the number of bytes:
one pass reads every character once,
and each line's characters are copied once into its two character lists.
A file four times as long takes about four times as long.
There is no fixed size limit in the crate;
the caller decides the largest file it passes.
Memory is linear in the longest line plus the answer records,
because body lines are hashed as they are read and are not stored.

## Checks

```bash
pants --no-pantsd export-codegen //package/copied-functions/core-rust:test
pants --no-pantsd export-codegen //package/copied-functions/core-rust:lint.clippy
pants --no-pantsd export-codegen //package/copied-functions/core-rust:format.rust.check
```
