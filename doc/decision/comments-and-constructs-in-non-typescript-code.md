# Comments and constructs in code that is not TypeScript

Status:
decided by the owner,
recorded 2026-12-16T23:35:48-05:00.
The rules themselves are in `.agents/skills/dum-dum-non-ts/SKILL.md`;
this page holds who said what and what led to it.

## What the owner said

All on the evening of 2026-12-16,
while `package/before-enter/cli` was being written:

- On comments that fit anything:
  "`/// Imports a dependency this module uses.` is "are you kidding me" level of laziness."
- On imports:
  "you're supposed to justify each import on each use."
- On the form of an import comment,
  the owner gave an example for `use clap::Parser;`:
  a title,
  what the library is and the philosophy behind it,
  why this program needs it and why it is like this,
  and a TypeScript block that imports from `@optique`,
  the library a TypeScript program here would use.
- On the reader:
  the sentence about the human reader says "is highly fluent in" and not "knows".
- On constructs:
  "I'm exempting using idiomatic lang conventions/constructs."
- On numbers:
  ""Two",
  "1",
  "2" are unnecessary numbers and should be eliminated."
- On layout:
  "tons of files in one dir means no effort spent on org either."
- On the skill:
  "History doesn't belong in the skill itself."

On 2026-12-31,
while agents explained the new audio decoder:

- On whether they may touch the code:
  "Authorize the agent(s) to change/fix/improve as they go."
- On what the explanations are for:
  "One of the reasons we have /dum-dum-non-ts is when writing explanations we'd inevitably find something to fix/improve.
  Add that to the skill."
  The list of signs in the skill under "Explaining finds what to fix" is **written by Claude**,
  from what the reading of 2026-12-16 had found.

## What led to it

The program was first written by an agent and passed every lint and test.
Reading it showed what neither can see:

- 372 comments only repeated the name below them,
  197 of them the same sentence above an import.
- About 3,900 lines inside functions had no comment at all,
  because the lint reads declarations only.
- The function that split a line into words held the same loop to the closing quote five times.
- A file of plain types carried the top comment of the file it had been split from.
- The hooks for bash,
  zsh and fish were strings inside one Rust file.
- 27 source files stood in one folder,
  with the folders spelled in their names,
  and 12 of them used each other in loops.
- One file hid here-document bodies from the grammar of fish,
  which has no here-documents.
- Text was cut inside `é`,
  and the check ended with "byte index 2 is not a char boundary",
  so the typed line ran unchecked.

Each of these is a rule or an example in the skill.

## How the exemption is read

The owner's sentence on constructs is read as permission to use an idiom,
not as permission to leave it unexplained:
the reader is fluent in TypeScript and not in the idiom.
So `#[derive(Parser)]`,
iterator chains and the like may be used without asking,
and each still gets its comment.
