# Scanning a branch before it is pushed

A branch is public the moment it is pushed,
so run `mvm scan-a-branch` before the push.
It checks added lines,
new file names and commit messages for machine details.
The checkout and private registry both provide the scan under `mvm`.
For example,
a registry user can run `mvm scan-a-branch --base origin/main --backend ovh`.
The equivalent checkout command uses Pants.

```sh
# package/mvm/cli/doc/scanning-a-branch-before-it-is-pushed.md
pants --no-pantsd run //package/mvm/cli:run -- scan-a-branch --base origin/main --backend ovh
```

That is the command of the session that merges the branch,
because a named backend is asked which machines stand.
An agent's round asks no provider:
it gives `--live-listing <a file that names no machine>` in place of the backend,
and its report says that the class of live labels is unverified
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`).

It is started from any folder of the checkout a round works in,
which is the folder a round is already in,
and it asks Git at that checkout's top:
the nearest folder above it,
that folder itself included,
holding `.git`.
It has to,
because this repository's `git` is its own wrapper,
whose `require-root` policy refuses every Git command whose working folder is not the top of the repository,
and the Pants target runs in the package's own folder
(`package/git-policy/cli/README.md`,
"Rules before forwarding";
`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`).
So the reads name that top with `-C`,
which the policy allows,
and they cover the branch checked out in that worktree:
the whole of its tree,
and never the tree of the checkout the worktree was made from.
`src/folder-git-reads-run-in.ts` finds the top,
and `src/the-scan-reads-the-checkout-it-was-started-in.unit.test.ts` holds that read.

The rule it holds is the project's
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"A destroyed machine's label may stay in evidence"):
never the label of a machine that is alive,
never an address,
never a provider's identifier of a machine,
an image,
a volume or a key,
never a project's or an account's own identifier,
never a key,
and never a listing of rented machines.
The label of a machine that no longer exists may stand,
and so may a region's public name.

## What it reads

Four things a push publishes:

- every line of the branch's tree that holds a live machine's name,
  asked with one `git grep --line-number --fixed-strings --word-regexp`,
  over the whole tree,
  and printed as a place of the class `live-machine-label`,
  with nothing of the line.
  This is the read a label that came alive again needs.
  A round's own evidence is committed while its own machine stands.
  A branch carries `main`'s six kept listings along untouched.
  Neither is a line a diff adds;
- the lines the branch adds,
  read from `git diff --unified=0 <base>...<head>`,
  each numbered as the file it lands in numbers it;
- the names of the files the branch makes,
  read from `git diff --name-only --diff-filter=A <base>...<head>`,
  because a name reaches the remote as soon as it does,
  and a file a round makes is often named after the machine it recorded;
- the lines of the messages the branch commits,
  read from `git log --format=@%h%n%B <base>..<head>`,
  because a message stands in the branch's history for good.

A line the branch removes is not read:
it already stands in the base,
which the remote holds.

The tree read answers one question:
`git grep -w` finds a standing machine's name wherever it stands in the branch,
so the tree is walked once per push,
and a branch of a few thousand files answers in a second or two.

## The six classes

- `live-machine-label`:
  a name the listing of live machines holds,
  whether it stands bare or behind the tool's own `mvm-` prefix.
  A name counts when it stands unbroken:
  punctuation may stand beside it,
  and so may a path separator or a hyphen,
  so a file called `<a round's label>-guest-build.log.txt` is reported,
  while a letter or a digit beside it makes it another machine's name,
  which is no finding.
- `address`:
  a version-4 or version-6 address outside every range that reaches nothing.
  A private address reaches nothing,
  and so does a loopback address,
  a link-local address,
  a shared address,
  a documentation address,
  the benchmarking range,
  and everything multicast or reserved,
  so a branch may carry them.
- `machine-identifier`:
  a version-4 identifier of a provider's object,
  a run of thirty-two hexadecimal digits that the line names,
  with a word for a machine,
  an image,
  a volume,
  a snapshot,
  or a key,
  and the reverse name a provider gave a machine to answer under.
  A longer run of hexadecimal digits is a digest,
  and names nothing.
- `project-or-account`:
  the handle a provider gives an account,
  a number the line names as a project's or an account's,
  and thirty-two hexadecimal digits the line names with those words.
  A number counts when such a word stands in front of it,
  with at most one word between them,
  which is the word that says what the number is,
  as in `the account number <digits> billed it`.
  A line that names an account and prints a count in another clause holds none:
  the forced act's arm prints its account as a word and its own timing last,
  and a quota answer names the project in its URL
  and prints the mebibytes of memory after a colon.
- `key`:
  a public key's material,
  a key's fingerprint,
  a private key's own header,
  and the name a run gave the key it made for one machine.
- `kept-listing`:
  one line of a listing of rented machines kept in the branch,
  read by its shape and never by whether its machine is alive:
  a label of a round's own shape,
  the state `mvm list` prints,
  and either the size the machine was given or the place it stands in.
  An identifier at the end of a row,
  which `mvm list` prints where another row holds the same name,
  does not change that shape:
  the state still follows the label,
  and the size or the place still follows the state.
  A label's own shape is two lowercase letters,
  a hyphen,
  and a body of lowercase letters,
  digits and hyphens,
  so a prefix a new round is given is read from that shape,
  and never from a list of the prefixes in use.
  Every other word of that shape is the printer's own,
  written by the code that prints a row in `src/cli.ts`
  and by each backend's own state word,
  whose source `src/listing-states.ts` names,
  so a sentence's `in` on its own is no state
  and its `in the` is no place a machine stands in.
  A row a sentence quotes,
  and ends after its region with a period,
  a bracket,
  a quote or another character no region's name holds,
  is a listing's line too.
  So is a row a terminal wrap or a log's truncation cuts short,
  which ends inside the size clause or the place clause a printer would have written.
  Two nets refuse a line.
  The first reads that printer's shape clause by clause.
  The second keeps the matcher this package carried before it,
  in `src/branch-scan-kept-listings-on-main.ts`,
  and refuses a line it refused when the line carries a printer's size clause
  or a printer's place clause anywhere after its label,
  whatever character stands before the clause
  and whatever words stand between,
  so a shape found one at a time cannot leave the next one open.
  A size clause is a parenthesis,
  a number and ` vCPUs` or ` GiB`.
  A place clause is `in`,
  a space and a word with a mark of a region's own,
  which is an uppercase letter,
  a digit or a hyphen;
  a word of lowercase letters alone is one too
  when the printer's two spaces stand before it,
  which keeps a sentence's single-space ` in the` prose;
  and a row a wrap or a log's truncation ends right after `in `,
  or at a hyphen of its region,
  carries a place clause too.
  So the only line that matcher refused and this class lets through is this:
  a line that carries neither clause anywhere.
  That is prose,
  a row with no size and no place,
  and a size a person typed in words,
  which is no printer's shape.
  `2 vCPUs, 8 GiB` without its parenthesis,
  `1 vCPU` in the singular,
  a space inside the parenthesis and a thin space are such a size.

The last class exists because a machine's life is not a fact of the branch.
Six files on `main` on 2026-11-30 held whole listings of the project's machines,
one round's own listing each,
and each of them passed a scan whose own listing of live machines was empty then.
A label that was gone when a branch was merged can stand again when a round gives a
machine a name another round used before,
so the class that reads a listing reads its shape,
and asks nothing about a machine's life.
A round that reads a listing puts a count in its place instead:
`mvm list --prefix <yours>` prints its own machines and the count of the others.

A made-up value of an identifier's shape is no finding,
where a test file or a fixture assigns it to a name.
The same digits in an evidence document are a finding still,
and so are the same digits in an answer a fixture records.

## What it prints

One line per finding:
the place first,
the class second,
and nothing of the value it matched.
A place the tree read named says `in the tree`.
An added line needs no word.

```text
doc/planning/example/README.md:37	address
doc/planning/example/zz-gone-three-guest-build.log.txt	live-machine-label	new file name
doc/planning/example/list-before-create.log.txt:2	live-machine-label	in the tree
commit 1a2b3c4d5e:2	key	commit message
```

A file's name has no line of its own,
and a commit's message line names the commit it stands in,
so the third column says which of the two a place is.
A place that holds the label of a live machine masks that label,
printing `[a live machine's label]` in its stead,
because the place itself may name the machine the scan reported.

Beside the findings it counts what it read,
how many machines were alive in the listing,
and how many findings each class holds.
No line of that report holds a name from the listing.

## The status it exits with

- `0`:
  nothing of a refusing class stands in what the branch adds.
- `1`:
  at least one finding stands there,
  which is the status a round's own script tests.
- `2`:
  the scan could not be made,
  because a word was unknown,
  a handed listing could not be read,
  no backend was named to make one,
  or git could not read the range.
  So a scan that failed never reads as a clean branch.

## Where it learns which machines are alive

Two ways,
and neither prints what it learned:

- `--live-listing <file>` hands it a file of live machine names,
  one per line.
  A line beginning `#` is a note,
  and an empty line is skipped.
  The scan calls no provider when it is handed a listing,
  so it runs where no credentials reach it;
- `--backend <kind>`,
  or `MVM_BACKEND`,
  makes the listing through that backend's own `list`.
  That is the way a round runs it before its first push.

The listing of a round's own machines is the one this package prints for it,
and it is `mvm list --prefix <yours>`.
The scan prints the count of the names it read,
and never one of them.

## What it does not catch

- A label that a letter or a digit continues is another machine's name,
  so a live label that stands as the start of a longer word is not reported.
- Thirty-two hexadecimal digits with no word beside them are not reported,
  because a digest and a cache key are written the same way.
- A project's or an account's display name of arbitrary shape is not reported:
  the class reads the handle and the number a provider gives it.
  The project's own identifier is one of them,
  and is reported.
- A number whose line names a project or an account away from it is not reported,
  because a count a line prints in another clause is not the account's:
  the class reads a number only where the word about a project or an account stands in front of it.
- A commit message already pushed cannot be mended by editing a file,
  because mending it means rewriting the branch's history,
  so a finding in one is a branch to rewrite,
  and not a file to edit.
- A round's own label in its own evidence is refused,
  for as long as that machine stands,
  because the tree read asks the provider's listing at the moment it runs.
  A round that commits evidence naming its machine and pushes at once therefore
  meets a finding until it destroys that machine.
  The durable way out is not this scan:
  a log written with every label reduced to its two-letter prefix and a short tag
  made for that log would name no machine at all,
  and that belongs to the helper a round runs a guest command through.

The scan checks additions relative to the base.
For live labels it also searches files the branch inherited unchanged.
An empty listing cannot establish whether a label belongs to a running machine.
Keep machine labels out of the evidence when writing it.
