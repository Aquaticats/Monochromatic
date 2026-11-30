```text
NAME: mvm-cli-the-two-ovhcloud-comments-that-read-did-not-answered-read-as-english
KIND: docs
ISSUES: 6729
TITLE: Two OVHcloud comment sentences in `mvm` read "did not answered 404", and each becomes the sentence its author meant.
 CPU: 100
MEMORY: 12G
QUOTE: package/mvm/cli/src/backend/ovh/config.ts :: every region that listed it answered the flavor list, and every region that did not answered 404 to it.
QUOTE: package/mvm/cli/src/backend/ovh/types.ts :: every region that listed it answered the flavor list, and every region that did not answered 404. The schema types `name` as a bare string, so that name is taken from the live answer and not from the schema.
QUOTE: package/mvm/cli/src/backend/ovh/types.ts :: A project lists regions that offer storage only beside the regions that create instances, under names that differ by a digit (`BHS` beside `BHS5`).
REPORT: the two sentences before and after, the exact place each stands, the tasks run and their results, what else in those two files you read and did not change, and what you did not verify
```

BODY:

## What this is

`package/mvm/cli` builds `mvm`,
the tool this repository uses to make,
run commands in,
copy files to and destroy virtual machines.
It has three backends:
libvirt on this host,
Hetzner Cloud,
and OVHcloud Public Cloud.
The OVHcloud backend's own source carries,
in two TSDoc comments,
the evidence its constants are read from:
which regions a live project answered in November 2026.

Two of those sentences are not grammatical the way they stand.
The comments say what the code and its constants were read from,
so a person deciding whether to change a constant reads them as the record of a probe,
and a sentence that reads wrongly makes the record look careless about what it claims.

Where they stand on `main` today (this worktree's `main` at `cb598640aa`,
read 2026-11-30):

- `package/mvm/cli/src/backend/ovh/config.ts`,
  in the TSDoc of `REGION_INSTANCE_SERVICE`,
  at line 159:
  `did not answered 404 to it.`
- `package/mvm/cli/src/backend/ovh/types.ts`,
  in the TSDoc that opens the region-and-service region,
  at line 382,
  where the sentence reads `did not answered 404` before the note that `name` is a bare string.
  A round found both and could not fix them,
  because its brief was a record and not a source change (issue 6729).

What the issue asks for,
in its own words:

> Done would be both sentences reading `did not answer 404`,
> with no other change to either file.

That is the whole of the ask:
`did not answered` becomes `did not answer`,
twice,
and nothing else in either file changes.

## Your task

One thing:
those two sentences,
in those two files.

1. Change `did not answered 404` to `did not answer 404` in both places.
   Nothing else changes:
   no other word,
   no reflow,
   no TSDoc tag,
   no line the change does not need to touch.
2. Read both comments whole,
   and the code each one documents,
   and say in your report whether either sentence now says something the code contradicts.
   If one does,
   say so and do not fix it in this round:
   the ask this section quotes is the grammar,
   and a claim that is wrong is another issue.
3. If `dprint` reformats a line because of your edit,
   take its formatting;
   that is the repository's formatter and not a change of meaning.

## What the work has to meet

This package has no case that reads a comment's grammar,
and this brief does not ask you to invent one:
a guard test for two words of English would prove nothing a person could not see,
and rule `GFP` of `AGENTS.md` asks a control to be shown able to fail.
So the check is the sentence itself and the commands that read the file:

- before the change,
  `rg -n "did not answered" package/mvm/cli/src/` prints the two hits the issue quotes,
  and that output is the red;
- after the change,
  the same search prints nothing,
  and `rg -n "did not answer 404" package/mvm/cli/src/` prints both sentences;
- a person who reads either comment afterwards reads a sentence that says the regions which listed the service answered the flavour list,
  and the regions which did not answered 404.
  Say in your report,
  in one sentence each,
  what each comment now says.

Run the package's own lints once after your last change,
from your worktree's root,
each in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/mvm/cli:lint
```

That task runs the type check and then the oxlint run,
each after the build both read,
in that order.
Nothing else is needed for a change inside comments:
no unit suite,
no container,
no guest.

## How this package's code and tests are written

`package/mvm/cli/README.md` is the package's own guide to what the tool does and how it is checked (section "What the `mvm` command runs" and the sections under "Architecture").
The repository's rules for TypeScript tests are `.agents/skills/testing-practices/SKILL.md`;
read it before you touch a test file,
although this task should not need one.
Rule `WR2` of `AGENTS.md` holds for the sentences you write:
no em-dashes,
no en-dashes and no ASCII substitutes for them.

## What your report must say

- the two sentences before and after,
  verbatim,
  each with the file and the line it stands on;
- the two searches named in this section,
  with what each printed;
- what each comment now says the code does,
  in one sentence each;
- what `mise run //package/mvm/cli:lint` answered,
  and in which scope;
- anything in either file you read and chose not to change,
  and why;
- what you did not verify,
  and why.
