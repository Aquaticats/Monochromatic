Path note (2026-12-17):
the closure modules this record cites as `src/closure_*.rs` or `closure_*.rs`
now stand in `src/closure/` under the same file names.

# Second-pass reads of released versions

Status:
unapproved and non-final.
Only the owner declares work complete.
This file is the package's record of the reads a later agent made of a released version,
what each found,
what a round changed for it,
and what was left.

A read recorded here is a second pass by another agent,
not an independent review:
the model that wrote it is the vendor of some of this package's authors,
and `AGENTS.md` rule `IRW` holds that only a reviewer from another vendor,
or the owner,
is independent.

## 0.5.2-alpha.24, read on 2026-11-27

The read covered the release commit `40710212ed`,
with the released binaries and fixture trees only:
nothing was built,
no test suite was run,
and no file of this repository was written.
Its counts were one Medium finding and nine Low findings.
It was written at 2026-11-27T23:30:37-05:00 in a scratch folder that expires a day after its last change,
so what this file uses from it is restated here,
reproduced from the release's own source and from runs of it.

Its binaries,
by sha256 of the x86_64 Linux archive's program,
so a later round can tell whether it measured the same code:

- `0.5.2-alpha.24`:
  `0903b914f51cb9ebe68cd8ac2fca53868f9008213f27cc768a1b406f77860994`.
- `0.5.2-alpha.22`:
  `e115b2bf54f8bd97c4c161d9f1e59510468a024db5ed3ed7c1b1b21535bef27b`.

Seven of its findings belonged to the round recorded here,
and the rest belonged to the round that fixes the Markdown line break:
its Lows 5,
7 and 8 and the third part of its Low 9 are that round's,
and they are under "The round on the Markdown line break" in this section.

### What the round changed

#### A dead line's edit is read once, and the list answers the repeat from an index

The read measured a list of dead key lines whose edited text reads as a `uses` line at 1,000,
2,000 and 3,500 lines:
`0.5.2-alpha.24` took 9.3,
23 and 41 times `0.5.2-alpha.22`'s time,
and doubling the lines multiplied the time by about 3.7,
which is the square and not the list.
Two costs made it.

The repeat check looked for the edited line by walking every entry of the list,
and built two identity texts for each of them,
once per dead key line.
It now asks an index of what the list holds,
built once when the list is read,
and a dead key line's own edit is read once:
the sentence about the edit and the check that no other dead line's edit gives the same line read that one answer.

A six-word `file-uses` text asks how long the longest name of the package folder is,
and the reader listed the whole folder for each of a line's two readings:
1,000 such lines over a folder of 5,000 entries cost 175 times `0.5.2-alpha.22`'s time.
The answer now belongs to the package folder a list is read against,
which is listed at most once,
and the reading starts at the first name that folder could hold,
so every name it builds is one it asks about.

Measured on 2026-11-28,
three interleaved rounds on the run's own CPU time,
each figure a ratio to `0.5.2-alpha.22`'s in the same round,
with the byte-identical copy of `0.5.2-alpha.24` as the spread of one binary against itself:

- dead key lines whose edit reads as a `uses` line:
  1,000 lines cost `0.5.2-alpha.24` 7.8 times (range 3.8 to 11.0) and this release 1.01 times (0.49 to 1.34);
  2,000 lines 20.9 (18.4 to 23.2) against 0.99 (0.91 to 1.16);
  3,500 lines 44.4 (42.8 to 45.7) against 1.33 (1.32 to 1.41);
  the copy gives 8.6 (3.8 to 10.7),
  19.2 (18.6 to 20.3) and 46.4 (46.2 to 46.9).
- dead key lines whose edited text is a six-word `file-uses` line,
  over a package folder of 5,000 entries:
  500 lines cost `0.5.2-alpha.24` 124 times (86 to 143) and this release 2.22 times (1.69 to 2.55);
  1,000 lines 201 (163 to 206) against 2.95 (2.84 to 3.05);
  the copy gives 122 (88 to 131) and 191 (177 to 218).

What remains on the six-word shape is one refusal sentence per line,
because the reader that answers whether the text reads is the one that writes the refusal,
so the cost is linear in the list and no longer per entry of the folder.

The controls are `a_list_of_dead_key_lines_that_read_as_uses_scans_no_other_line` and
`a_list_of_six_word_edits_lists_the_package_folder_once` in `src/layout_allow_list_tests.rs`,
with `src/layout_allow_entries.rs`'s work counters for the names a reading builds and the folders it lists.
Each was shown able to fail by putting the old shape back:
the walk over the entries reads 40,000 of them for 200 lines,
the listing runs 100 times for 50 lines,
and the reading that offers every offset builds 10,000 names for a gap of 10,000 characters,
where the fixed reader reads none,
lists once,
and builds the two names it asks about.

#### A character a reader cannot see is named once, and every sentence says how many

The read's Low 1 found two defects in one sentence:
`any more.With` ran two sentences together,
and a character with no plain name was called `a character a reader cannot see (...)`,
where the sentence then said `where a reader cannot see it` in the same sentence.
Both are gone:
the sentence about what the edit leaves follows the one before it with a space,
and the phrase is the name and the code point alone.

The read's Low 4 found that only the take-out sentence said how many such characters a line holds.
The Delete note,
the help of a line whose folder the package does not hold,
and the note a refusal adds named the first and said nothing of the rest.
Each now says how many the line holds and names the edit for that many.

The read's Low 2 found that the file-name sentence's count covered the whole line,
so a character standing in a real folder's own name was counted,
and following the sentence named a folder that is not there.
The count for that edit is now the file names' characters alone,
and a line whose two file names hold one each says `the file names the rule prints`.

The read's Low 3 found that the note which leaves the take-out advice out,
because the character stands in the folder's own name,
did so only where the folder's text stands in the line as written.
A line that spells the folder's gap with a tab,
a no-break space or a doubled space was told to take the character out of the line.
The note now asks where the words that name the folder stand in the line,
which is the line's own text for every spelling.

The read's Low 6 found two dead key lines whose edits give one line,
each told that the line reads,
where following both is refused as a repeat.
The edited texts are compared with each other as well as with the lines as written,
so neither is told the line reads.

The controls are `a_dead_line_s_message_holds_no_two_words_run_together` (two whole sentences,
one of them asserted in full),
`a_sentence_about_three_characters_a_reader_cannot_see_names_every_one`,
`every_sentence_about_an_unseen_character_says_how_many_the_line_holds`,
`the_count_of_a_file_name_s_edit_covers_the_file_names_characters_only`,
`a_refusal_leaves_the_folder_s_own_character_out_of_its_advice_under_every_spelling_of_its_space`,
and `two_dead_key_lines_whose_edits_give_one_line_are_not_each_told_it_reads`.
Each was shown able to fail by putting the old sentence back,
and each region of `README.md` this round changed was rendered from its Markdown once.

The read's Low 9,
first two parts,
was that three of those controls could not fail:
the cost control's bound left two names of room,
the callback count could not see work done outside the callback,
and the sentence controls built counts of one and two only,
with no file-name test holding a second unseen character on its line.
The bound is now the package folder's own longest name,
the count of names built is compared with the count of names asked about,
the same line at twice the gap must ask about the same names,
and the sentence controls hold three characters and a folder character beside a file-name character.

### What this round did not do

- The read's Markdown findings (its Lows 5,
  7 and 8,
  and the third part of its Low 9) are the round
  `monochromatic-lint-alpha-24-read-the-line-break-fix-settles-in-one-pass-and-keeps-the-line-limit`'s.
- The read's claim 8 and its claim 9 (the list comparison) were argued or measured elsewhere and are not repeated here.
- A defect the round met while building a fixture for the sentence probes is left for a round of its own,
  because it is no part of these findings.
  A package whose `mod` line declares a module file through `#[path]`,
  where the file's own name holds a zero-width space,
  is reported as an unreadable module tree:
  the file is there and readable,
  and the finding reads `cannot read <package>/src/f/o<U+200B>ne.rs: No such file or directory (os error 2)`.
  The same package with a space in that file's name is read,
  and so is one that declares a folder whose name holds the same character.
  Reproduce it with a package holding `src/f/mod.rs` with `#[path = "o<U+200B>ne.rs"] pub mod one;`,
  the file itself at `src/f/o<U+200B>ne.rs`,
  and `rust/file-order-in-folder` selected for the package's Rust files.
  The read did not meet it,
  and this round neither fixed it nor could say whether an older release shares it.
- The reader still builds the refusal sentence of a text it only asks about,
  which is the linear cost the six-word shape keeps.
  Dropping it would need a reader that answers whether a text reads without writing what to do about it,
  and no measurement here says the sentence is what a person waits on.

### The round on the Markdown line break

The round `monochromatic-lint-alpha-24-read-the-line-break-fix-settles-in-one-pass-and-keeps-the-line-limit`
took the join of `markdown/semantic-line-breaks`:
the read's Low 5,
Low 7 and Low 8,
the third part of its Low 9,
and the three shipped defects of the line-break proposal.

The reproduction used a debug build of this branch at `4cf7cc74b8`,
whose `src` is byte-identical to release commit `40710212ed`
(`git diff --stat 40710212ed HEAD -- package/linter/monochromatic-lint/src` is empty),
over fixture files in a scratch folder with one configuration that selects
`markdown/semantic-line-breaks` at error severity for `**/*.md` and `**/*.rs`.
Each fixture was checked once,
fixed twice,
and the debug note `fix loop changed the source in N pass(es)` counted.
Every claim below marked as a run is from that invocation.

#### A join that spends a second pass, or the whole budget (Low 5)

The read's finding,
quoted:

> One pass did not settle in twelve shapes:
> eight needed two to six changing passes where alpha.23 needed one,
> and four chains of fifteen lines hit the loop's ten-pass limit,
> left a finding after the first run,
> and changed on the second.

Reproduced,
three shapes of the read on the built executable:

- `One two, *held,*` followed by `four five.`:
  the first `--fix` exited `0` after **2 changing passes**,
  and the second changed nothing.
  The joined line `One two, *held,* four five.` is broken again on the next pass,
  which is why the first pass could not be the last.
- `clause one, x, y` followed by `next line here.`:
  **2 changing passes**,
  the second changing nothing.
  Both breaks sit on one line,
  so their fragments answer one and the same join range,
  and the grouped editor refuses a whole fix that starts where an accepted one starts.
- Fifteen lines,
  each ending `*x,*`:
  **10 changing passes,
  stopped as `Limit`**,
  the run exited `1` with one finding still reported on line 11,
  and the second `--fix` needed **5 more changing passes** before it settled.

Two mechanisms in the source,
read at `40710212ed`:

- `src/markdown_break_points.rs`,
  `ends_at_break_point`,
  stripped the closing brackets and quotes but not `*`,
  `_` or `~`,
  while `src/markdown_prose_context.rs`,
  `delimiter_tail`,
  reads a text node inside those delimiters through the closing one.
  So the rule wants a line to end after `*held,*` and the join did not know it.
- `src/markdown_fragment_joins.rs`,
  `fragment_joins`,
  asked each fragment on its own,
  and two fragments of one line answer the same line ending.
  `src/edits.rs`,
  `conflicts_before`,
  then rejects the second whole fix,
  because its edit starts where the accepted one starts.

Changed,
in the code:

- `ends_at_break_point` now trims the emphasis closers as well as the brackets and quotes,
  so a fragment that ends inside `*`,
  `_` or `~` stays alone.
- `fragment_joins` answers one join per line ending:
  the first fragment keeps it and a later fragment that answers the same range gets none,
  so the pass applies both breaks and the one join together.

The joins module's tests gained `an_emphasis_closed_break_point_ends_its_line`
and `two_fragments_ending_at_one_line_ending_give_one_join`,
and the rule's tests gained `a_fragment_ending_inside_closing_emphasis_stays_and_the_fix_settles`,
`two_breaks_sharing_a_line_ending_settle_in_one_pass`
and the changing-pass control `both_shapes_change_one_pass_and_no_more`,
which runs the fix loop itself and requires one changed pass on each shape and on both in one document.
The control's red is the old count of 2 and the old `Limit`:
before the fix the same fixtures give the numbers in the list above.

After the fix,
the same three fixtures changed **1 pass** each,
and the second `--fix` changed nothing in any of them.
The fifteen-line chain settles in one pass with no finding left.

#### The joined Rust doc line over the limit (Low 7)

The read's finding,
quoted:

> The width the join computes is the projection's,
> so the excess is three at column 0 and grows with the host indent (135 at twelve spaces).

Reproduced on three Rust files,
each a doc comment whose fragment is `the` and whose following word is 115 `x` characters,
so the projection is 119 characters wide and the join is accepted:

- the comment at column zero gives a joined host line of **123** characters,
- four spaces of module indentation give **127**,
- twelve spaces give **135**.
  At those two indents the following word's own line is already 123 and 131 characters wide,
  and no fix writes it:
  it is the author's line and the join would only have added the fragment to it.

After the fix no joined line is written in any of the three,
and each file keeps only the lines its author wrote.

The host file is what MD1 bounds,
and the README already said the joined line stays under 120 characters,
so the code was the record that was wrong.

Changed,
in the code:

- `MarkdownSource` carries `host_prefix_chars`,
  the characters the host writes before each line of a projection,
  which a physical Markdown file leaves at zero.
- `VirtualSource::host_prefix_chars` answers the widest prefix of the mapping's lines,
  which is the comment marker and the host indent of a Rust doc comment,
  and `run_check.rs` records it on the virtual document.
- `fragment_join` counts it in the width beside the indent the fix writes,
  so the bound is the line a reader of the host meets.

The tests gained `the_indent_the_fix_writes_is_part_of_the_width`,
`the_host_prefix_is_part_of_the_width`,
`a_joined_line_exactly_at_the_limit_is_declined`,
and the end-to-end `a_joined_doc_line_stays_under_the_limit_in_its_host_file`,
which fixes a Rust doc comment at three host indents and requires that no line of the result passes the limit,
and that the same width one character further is declined.

The way not taken keeps the code and corrects the README's number,
and it costs the rule writing lines over the limit it enforces,
which the owner's own bound in `AGENTS.md` rule MD1 forbids,
so this round took the brief's pick:
the width is the host line's.
The veto stays open.
`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
decision 3,
records that an earlier round refused a host-aware bound and asks the owner for a veto;
that note now says what the shipped code does and that the owner has not been asked since.

#### The quote marker the README said was not written (Low 8)

The read's finding,
quoted:

> README line 148 says "A line break inside a blockquote carries no `>`",
> and both releases write `> ` on the line they insert.

Reproduced:
`> One two, so we` followed by `stop here.` fixes to `> One two,` and `> so we stop here.` in one pass.

The package's own records support the code:

- `src/markdown_prose_context.rs`,
  `continuation_prefix`,
  copies `>` and explains that a line without the marker is only a lazy paragraph continuation
  that a later edit can move out of the quotation.
- `src/markdown_semantic_breaks_tests.rs`,
  `a_break_in_a_quotation_keeps_the_marker_of_every_depth`,
  requires the marker on every inserted line at every depth.
- `src/run_command_whitespace_fix_tests.rs`,
  `a_blockquote_break_keeps_the_marker_at_the_same_depth`,
  names the reason:
  the raw text keeps the quotation,
  and a later edit cannot move the line out of it.
- The code has copied the marker since `3af7894e01`,
  2026-10-04T20:35:38-04:00.

Changed,
in the README,
which was the record that was wrong:

- The bullet that said a blockquote break carries no `>` leaves the section "What `--fix` leaves alone",
  because the fix is not withheld there.
- The join paragraph states that a line broken inside a block quote is written with the paragraph's own markers,
  and why laziness alone is not enough.
- The `whitespace` fix class says what else a written line takes:
  the Rust comment marker,
  and the quote markers of the container the paragraph sits in,
  both of them container syntax and not tokens of the text.
  So "the fix changes whitespace only" is stated with that exception.

The same claim stood in a handover record,
`doc/handover/unified-linter-cutover.md`,
and it keeps its text with an in-place note giving what the tool does and since when.

#### Controls that would stay green (the third part of Low 9)

The read,
quoted:

> every fragment in the join tests is one word,
> so a limit of two words written as one stays green;
> the too-long line in the tests is 124 wide,
> so `>=` written `>` stays green;
> the indent is the literal 0 in every call;
> a single trailing space is joined and held by no test.

All four are reproduced by reading the tests at `40710212ed`,
and each is closed by an assertion that the edit it names turns red:

- `two_words_are_a_fragment_and_three_are_a_clause` joins a two-word fragment and leaves a three-word one,
  so `FRAGMENT_WORDS = 1` fails it.
- `a_joined_line_exactly_at_the_limit_is_declined` puts a joined line of exactly the limit and one of one less,
  so `width >= JOINED_LINE_LIMIT` written `>` fails it.
- `the_indent_the_fix_writes_is_part_of_the_width` and `the_host_prefix_is_part_of_the_width` ask the join
  with a non-zero indent and a non-zero host prefix,
  so dropping either from the width fails them.
- `one_trailing_space_still_joins` joins a fragment whose line ends in one space,
  so `HARD_BREAK_SPACES = 1` fails it.

#### The three shipped defects of the line-break proposal

`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
section "Shipped defects reproduced here",
names three defects of the shipped code.
This round answers them and decides none of that proposal's options.

**The boundary test does not climb emphasis delimiters** is the mechanism of Low 5 above,
and the fix is the same one.

**The join does not ask about an author's line** reproduced on a copy of
`package/git-policy/cli/src/native/worktree_clone_add_route/mod.rs`:
the check reports nothing,
and `--fix` changes no byte.
Its seventh line ends at `family,` and its eighth is the word `the` alone,
and no break of this pass cuts that word,
so no join reaches it.
`Aaa bbb, ccc ddd eee` followed by `the` and `fff ggg hhh.` fixes to four lines with `the` still alone.
The code and the README agree on that restriction,
which the README states as one fragment per break of the same pass,
and the tests hold it:
`a_fence_beside_a_fragment_keeps_its_bytes` is the same rule with a fence below.
What the README's first sentence promised was wider than the mechanism,
so it now names the restriction in that sentence instead of only in the next.
Joining an author's lone line is what the proposal's option C needs,
and that is the owner's to decide.

**The README's "never rewrites a line the author wrote"** reproduced on
`Owns the record family, the` followed by `managed lock's words, the finder.`:
the fix writes three lines and the author's second line gains `the` at its start.
The code is right,
because joining is the point of the fragment it cuts,
and the README sentence is not true of it.
The README now says that every word stays where it is,
that the line a fragment joins to gains that fragment at its start,
and that the fragment's own line ending becomes the space between them.
A test's doc comment said the same untrue thing about author-written lines,
and now says it about its own fixture,
whose tail holds three words and so carries no join.

#### What this round did not change

- The allow-list reader's findings,
  the read's Medium 1 and Lows 1 to 4 and 6.
  Another round owns them.
- Any option of the line-break proposal:
  what the rule reports for a line break at no semantic boundary stays the owner's to decide,
  and this round changed only what is a defect under the rule as it stands.
- The ten-pass budget of the fix loop,
  which no shape of this round reached after the fix.
- The width's refusal of a fragment whose following line is already long,
  which is the same bound and not a new one.

#### Clippy findings that no finding of the read named

`lint:types` runs `cargo check --locked` and then `cargo clippy --locked --all-targets -- -D warnings`,
and this crate denies `implicit_return`,
`shadow_same` and `shadow_unrelated`.
The round's own code drew five of them:
four closures that returned their tail expression,
and one test that named two results `remaining`.
Four more stood in lines of `4cf7cc74b8` that the read did not mention:
`markdown_prose_context.rs`,
the `all` closure of `continuation_indent`;
`markdown_semantic_breaks.rs`,
the `map` closure that adds each break's separator;
`markdown_fragment_joins.rs`,
a `written` rebound from `written`;
and a `&` before a `repeat` in a `format!` argument of the join tests.
A run of the same command with those four files at `4cf7cc74b8` reports three of them,
all in the lib:
`error: `written` is shadowed`,
and `error: missing `return` statement` twice.
The fourth is in a test file,
and that target did not compile in that run because the rest of the branch stayed in place,
so that one is read and not measured.
The task was red before this round and is green after it.
All nine are fixed,
because a check that stays red for any reason stops showing the next regression.

#### Checks run

Each once,
in this branch's worktree,
in its own capped scope:

- `mise run //package/linter/monochromatic-lint:lint:rustfmt`:
  `cargo fmt --check` printed its own command and nothing else,
  so no file needed formatting.
- `mise run //package/linter/monochromatic-lint:lint:types`:
  exit `0`,
  and both commands finished with no warning and no error.
- `mise run //package/linter/monochromatic-lint:test`:
  exit `0`,
  `1208 tests run: 1208 passed, 3 skipped`,
  and the output names every test this round added.
- `mise run //package/linter/monochromatic-lint:test:host`:
  exit `100`.
  The package defines that task as the closure check's host-only run
  (`cargo nextest run --test closure_binary --run-ignored only`),
  one test named `host_real_run_over_wg_quicker_exempt`,
  so it names no test of this round.
  It fails because the Dylint driver for the active toolchain and `dylint_driver` 6.4.0 are not on this machine:
  "the Dylint driver for toolchain `nightly-x86_64-unknown-linux-gnu` ... is absent
  (cargo-dylint is 6.4.0),
  and `dylint_driver` 6.4.0 with its dependencies is not in the cargo cache,
  so `cargo dylint` would have to download it,
  which this linter does not do".
  The message names the one command that fills those caches,
  and it needs network access this round does not have.
  The closure check reads no line this round changed.
- The installed `monochromatic-lint 0.5.2-alpha.24` over this README,
  this file and the other documents the round changed:
  no finding,
  exit `0`.
- A render of every Markdown passage the round changed,
  through `pandoc --from gfm --to html`,
  read by eye.

#### Open for the owner

- The bound a join uses.
  The shipped code now counts the host line,
  including the marker and the host indent.
  An earlier round refused that bound,
  and the proposal's decision 3 asks for the veto.
  The way not taken is the projection's width with a corrected README,
  which costs a rule that writes lines over the limit it enforces.
- Whether the join should reach a line the author wrote alone.
  Today it reaches only a fragment a break of the same pass cut,
  which is why the wrapper's lone `the` stays.

## 0.5.2-alpha.25, read on 2026-11-28

The read covered release commit `6f52a414fc` with the released binaries and fixture trees only:
nothing was built,
no test suite was run,
and no file of this repository was written.
Its counts were no High finding,
no Medium finding,
and eight Low ones.
Three of those findings and one change the read found no claim for belong to this round;
the other five findings and two controls belong to the round that answers the allow-list reader,
and the closure rule of issue 6667 belongs to neither.

The read was written at `2026-11-28T06:22:20-05:00` in a scratch folder that expires a day after its last change,
so what this section uses from it is restated here
from the release's own source and from runs of both released binaries.

Its binary,
by sha256 of the x86_64 Linux archive's program,
so a later round can tell whether it measured the same code:

- `0.5.2-alpha.25`:
  `34ca8f26d618be2cbfce78bfd209aec0ae2d1c2faf7f00f4144374df37de485a`.
- `0.5.2-alpha.24`,
  the comparison arm every reproduction of the Markdown part below was run against:
  `0903b914f51cb9ebe68cd8ac2fca53868f9008213f27cc768a1b406f77860994`.

Special characters are written `<U+XXXX>` in this section and `<BOM>` for the byte order mark,
and the linter's own spelling in a sentence it prints is `\u{...}`.
`git diff --stat 6f52a414fc main -- package/linter/monochromatic-lint/src` was empty when the allow-list round began,
so the released binary is the tree that round started from.

### The Markdown line-break findings

#### A delimiter that closes nothing is not the rule's line end (the read's Low 3)

The read's finding,
quoted:

> The test for a fragment that "ends at a break point" trims characters of a text
> (`*`,
> `_`,
> `~`,
> brackets,
> quotes) and not delimiters of a tree,
> so it declines seven joins that `0.5.2-alpha.24` made and that nothing would break again.

Reproduced on both released binaries,
one file per shape,
each `One two, <fragment>` followed by `four five.`:

- `(*held,*)`,
  `"*held,*"`,
  `held,*`,
  `held,__`,
  `snake_case,_`,
  `x*,*` and `**held**,**`:
  `0.5.2-alpha.24` wrote the fragment onto the following line in one changing pass,
  and `0.5.2-alpha.25` kept the author's line ending,
  also in one pass.
- `*held,*`,
  `**held,**`,
  `_held,_`,
  `~~held,~~`,
  `***held,***`,
  `**_held,_**`,
  `*held;*`,
  `*held.*` and `~held,~`:
  both releases wrote the same text,
  `0.5.2-alpha.24` in two changing passes and `0.5.2-alpha.25` in one.
- A second `--fix` changed no byte in any of the sixteen shapes on either release.

Two mechanisms in the source,
read at `6f52a414fc`:

- `src/markdown_break_points.rs`,
  `ends_at_break_point`,
  trimmed `*`,
  `_`,
  `~`,
  the brackets and the quotes from the end of a fragment
  and called the fragment an ending whatever stood there,
  so a star that closes nothing read as an emphasis closer.
- `src/markdown_break_points.rs`,
  `break_offsets`,
  and `src/markdown_prose_context.rs`,
  `delimiter_tail`,
  decide that question with the parsed tree:
  the break moves past the brackets and quotes its own text node ends at
  and past an emphasis,
  a strong emphasis or a strikethrough that ends there,
  and then needs a space or a tab at that position.

Changed,
in the code:

- `ends_at_break_point` takes the parsed source,
  the paragraph and the fragment's byte range,
  finds the last break point of that range
  and asks `break_position` where the rule's own break lands:
  the text node's trailing bracket and quote run,
  then the delimiter chain that ends there.
  It answers yes only when that position reaches the fragment's end.
- `fragment_joins` and `fragment_join` take the parsed source and the paragraph
  instead of raw text and a host-prefix number,
  because the tree answers where the rule breaks
  and the width is the source's own prefix.
- The `*`,
  `_` and `~` trim disappears with no replacement character list:
  a delimiter counts only where the tree closes a node.

The two lists are held at both levels:

- `src/markdown_fragment_joins_tests.rs`,
  `an_emphasis_closed_break_point_ends_its_line` holds the nine shapes that stay,
  and `a_delimiter_that_closes_nothing_leaves_the_fragment_joinable` holds the seven that join.
  The fixtures are parsed now,
  so the answer under test is the rule's own tree answer.
- `src/markdown_semantic_breaks_tests.rs`,
  `a_fragment_ending_inside_closing_emphasis_stays_and_the_fix_settles` holds the nine
  with one pass and no finding left,
  and `a_delimiter_that_closes_nothing_joins_in_one_pass` requires exactly one changing pass
  and no finding left on each of the seven.

Each control was shown able to fail by putting the old code back:

- The `0.5.2-alpha.25` character trim makes both join-list controls fail on `(*held,*)`:
  `"One two, (*held,*)\nfour five.\n"` against `"One two, (*held,*) four five.\n"`,
  and `"One two,\n(*held,*)\nfour five.\n"` against `"One two,\n(*held,*) four five.\n"`.
- A body answering `false` for every fragment drops the keep list:
  `an_emphasis_closed_break_point_ends_its_line` fails on `*held,*`,
  and `a_fragment_ending_inside_closing_emphasis_stays_and_the_fix_settles` fails at its own check.

After the change a joined fragment keeps the author's line ending
until the join removes it,
and the rule reports nothing on the joined line,
which is why one pass settles.

#### The line limit bounds joins, and a break may write a longer line (the read's Low 4)

The read's finding,
quoted:

> A break the fix writes inside a deep quote or list can be 120 characters or more,
> because the continuation prefix is written before a tail that was a lazy line;
> only a join bounds a width,
> and the release note says the fix keeps the line limit.

Reproduced on both released binaries,
which write the same bytes in all three shapes,
each in one changing pass with a second `--fix` changing nothing:

- `> > > Start of it` followed by `c,` and 116 characters:
  the fix writes `> > > ` before that tail,
  a line of **122** characters.
- a list three levels deep,
  `- a`,
  `  - b`,
  `    - c start`,
  then `d,` and 116 characters:
  the fix writes six spaces before the tail,
  a line of **122**.
- an ordered item numbered `100.`,
  `100. start` then `c,` and 115 characters:
  the fix writes five spaces,
  a line of **120**.

The code is right and the release note was the sentence that overreached:
`src/markdown_semantic_breaks.rs` writes the paragraph's continuation prefix before the rest of the author's line,
and only `src/markdown_fragment_joins.rs`,
`fragment_join`,
compares a width with the limit.
Changed,
in `README.md`:

- The join paragraph says the limit bounds joins,
  and says what a break may write,
  with these three shapes as its example:
  a third-level quote writes `> > > ` before a tail of 119 characters,
  a list item two levels deep writes six spaces before that tail,
  and an item numbered `100.` writes five spaces before a tail of 118.
- It says the tail is the author's own clause,
  so no count shortens it,
  and the rule reports nothing on the line it wrote.

Whether such a tail could be written as a lazy line,
with no prefix at all,
was measured rather than argued:
`pandoc --from gfm --to html` renders each marked output of the three shapes and its lazy variant
to byte-identical HTML,
and each marked output renders like its input,
so laziness changes nothing a reader sees today.
What it would take is a `continuation_prefix` that writes nothing for a break whose tail was the
author's own lazy line,
and it would cost the raw structure:
a blank line planted before the tail stays inside the quotation and the list item in the marked form,
and moves the tail to a top-level paragraph in the lazy one.
That fragility is what `src/markdown_prose_context.rs`,
`continuation_prefix`,
and the README's own paragraph about laziness already name,
so this is a suggestion to weigh and no change of this round.

#### Which prefix of a comment run a join counts (a change no claim accounted for)

The read's section "Changes that no claim accounts for",
quoted:

> The width of a join counts the widest prefix of the doc comment run (`processors.rs` lines 96 to 102),
> so a run that holds lines of different indent declines joins the line's own prefix would allow.
> The README says only that the marker and indentation count.

Reproduced on both released binaries with a rustdoc run of four lines:
`/// One two, so we`,
then `/// ` and 109 characters,
then `    /// Third four, so we`,
then `    /// ` and 87 characters,
then `pub struct A;`.
A break is planned after `two,`,
and the fragment's own line carries four characters of prefix
while another line of the same run carries seven:

- `0.5.2-alpha.24` joins the column-zero fragment,
  and the joined line is **119** characters.
- `0.5.2-alpha.25` declines it,
  leaving `/// so we` alone,
  and joins the deeper fragment instead,
  whose joined line is 101 characters.

So the shipped code counts the widest prefix of the run,
which is a deliberate bound:
`src/processors.rs`,
`host_prefix_chars`,
whose doc comment says the widest prefix is a bound no written line can pass.
The README was the record that was incomplete.
Changed,
in `README.md`:

- The width counts the widest prefix the host writes before the lines of the comment run,
  not the joined line's own.
- A run whose lines sit at two depths declines a join its own line's prefix would allow,
  and the line that absorbs a fragment keeps the prefix it was written with.

What counting the joined line's own prefix would take,
and what it would cost:
`MarkdownSource` carries one number,
so it would have to carry the projection's per-line prefix widths,
which `src/processors_docs.rs`,
`line_doc`,
already keeps as the line's `prefix`,
and answer them by line offset.
It cannot write a joined line over the limit,
because the sum counted is the host line's own width:
the run's margin only decides how much of a line's indent sits in the prefix and how much in the text,
so prefix plus text is the same number either way,
and the absorbing line keeps its own prefix.
Its cost is a bound that differs between lines of one run,
so the same words join or stay depending on which line of the run absorbs them.
The widest prefix was kept because one number per projected source is what the round before this one built,
and no record asks for a per-line bound.

#### The host-width controls hold a mixed run and a `///` marker (the third control of the read's Low 5)

The read's third control,
quoted:

> every fixture line has the same prefix and the marker is `//!` only,
> so `VirtualSource::host_prefix_chars` written as the first line's prefix,
> the last line's,
> or the shortest stays green.

That was true of the tests this round started from:
`src/run_command_whitespace_fix_tests.rs`,
`a_joined_doc_line_stays_under_the_limit_in_its_host_file`,
ran one prefix per fixture,
`//! ` at three depths,
and the read's own plant showed such a fixture stays green under a first-line prefix.
Changed:

- That test now runs `/// ` and `    /// ` as well as `//! ` and the deeper `//! `,
  so both markers stand at the binary's surface.
- `the_widest_prefix_of_a_comment_run_bounds_the_join` is new
  and runs through the same entry point.
  Its run holds two lines at column zero,
  a middle line four spaces deeper,
  and the word line at column zero,
  so the widest prefix stands neither first nor last
  and the shortest reading gives four characters.
  A word that fills the joined line to 119 characters counted at the widest prefix is written,
  the same word at 120 is declined,
  and the same text with the middle line at column zero joins at that length,
  so the decline is the widest prefix and not the word's length.

Shown able to fail:
`VirtualSource::host_prefix_chars` written as the first line's prefix makes
`the_widest_prefix_of_a_comment_run_bounds_the_join` fail,
while `a_joined_doc_line_stays_under_the_limit_in_its_host_file` stays green,
which is the gap the read named.

#### What the Markdown round did not do

- The read's Lows 1,
  2,
  6,
  7 and 8,
  and the first two controls of its Low 5,
  are the allow-list reader's and belong to the round
  `monochromatic-lint-alpha-25-read-a-spaced-folder-is-listed-once-and-each-unseen-character-gets-its-own-advice`.
- Issue 6667 and the closure rule belong to the round
  `monochromatic-lint-a-package-the-closure-rule-did-not-check-never-ends-as-clean`.
- No option of the line-break proposal was decided,
  and no mutation campaign was run:
  the mutants this round's lines would draw are named under "Checks run".
- A fragment ending in an abbreviation (`e.g.`) still keeps its line,
  although the rule does not break there.
  That predates this round and no finding names it.

#### Checks run

Each once,
in this branch's worktree,
in its own capped scope:

- `mise run //package/linter/monochromatic-lint:lint:rustfmt`:
  `cargo fmt --check` printed its own command and nothing else.
- `mise run //package/linter/monochromatic-lint:test`:
  exit `0` with `1219 tests run: 1219 passed, 3 skipped` at commit `69bc666b56`,
  and the output names every test this round added.
- `mise run //package/linter/monochromatic-lint:lint:types`:
  exit `0`,
  both `cargo check --locked` and `cargo clippy --locked --all-targets -- -D warnings`.
  The first run was red on `clippy::shadow_unrelated`,
  for a second `text_start` this round had put beside the existing one in `fragment_join`;
  the binding is now `text_from`,
  and the task is green.
- `mise run //package/linter/monochromatic-lint:test:host`:
  exit `100`.
  The package defines that task as the closure check's host-only run
  (`cargo nextest run --test closure_binary --run-ignored only`),
  so it names one test,
  `host_real_run_over_wg_quicker_exempt`,
  and no test of this round.
  It fails because the Dylint driver for the active toolchain and `dylint_driver` 6.4.0 are not on this machine:
  "the Dylint driver for toolchain `nightly-x86_64-unknown-linux-gnu` ... is absent
  (cargo-dylint is 6.4.0),
  and `dylint_driver` 6.4.0 with its dependencies is not in the cargo cache,
  so `cargo dylint` would have to download it,
  which this linter does not do".
  The message names the one command that fills those caches,
  and it needs network access this round does not have.
  The closure check reads no line this round changed.
- The installed `monochromatic-lint 0.5.2-alpha.25` over this README and this file:
  exit `0`,
  no finding.
  Its first run over the same two files was red:
  the join paragraph had commas inside a line,
  and the new section had commas and a colon inside a line,
  which `markdown/semantic-line-breaks` reports at three lines of the README and at 14 lines of the section,
  and every one of those lines was rewritten to end at its clause.
- A render of every Markdown passage the round changed,
  through `pandoc --from gfm --to html`,
  read by eye.
- The two released binaries for every reproduction above,
  each in its own capped scope,
  over fixture files in a scratch folder only.

No mutation run was made.
A run of the package's Markdown and processors scopes would be expected to report,
among the lines this round changed:
`break_position` returning the text node's own end instead of the delimiter chain's end,
which the keep list catches on `*held,*`,
`ends_at_break_point` replaced by `true` or by `false`,
which the two lists catch between them,
the `>=` in `position >= end` written `>`,
which the keep list catches on the same shape,
and the `context.host_prefix_chars` term of the width dropped,
which `a_joined_doc_line_stays_under_the_limit_in_its_host_file` catches.

### The allow-list reader's findings

Five of its findings and two controls of a sixth belonged to the allow-list round:
its Low 1,
Low 2,
Low 6,
Low 7,
Low 8,
the first two controls of its Low 5,
and the figure the alpha.24 record gave for the walk over the entries.
Its Lows 3 and 4 and the third control of its Low 5 are the Markdown line-break round's,
and issue 6667 (the closure rule) is another round's.

#### A refusal names the edit for the unseen characters by where each one stands

The read's Low 2,
quoted:

> alpha.25 says `... holds a zero-width space at character 16 of the line, ..., and 1 more character a reader cannot see: the reader does not treat them as whitespace, so take each of them out, and write a whitespace character where one stood if it stood where one belongs.`
> The edit taken (every unseen character out,
> as the sentence says) gives `file-uses src/c dx one.rs -> two.rs`,
> and the next run says `A use between two files is written ..., which is five words; this line is 6 words.` with no folder named:
> a dead end.
> Taking out only the character the message places (the first) gives the refusal that names the folder and says renaming it takes its character out:
> right.

Reproduced on the released binary,
with `src/c d<U+200C>x` a real folder and no module file in it,
for the line `file-uses src/c<U+200B> d<U+200C>x one.rs -> two.rs`:

- the sentence read
  `... and 1 more character a reader cannot see: the reader does not treat them as whitespace, so take each of them out, and write a whitespace character where one stood if it stood where one belongs.`
- the second run over the line that edit leaves,
  `file-uses src/c dx one.rs -> two.rs`,
  read ``A use between two files is written `file-uses <folder> <file> -> <file>`, which is five words; this line is 6 words.``
  and named no folder,
  which is the dead end the read describes.
- the same line with only the placed character out,
  `file-uses src/c d<U+200C>x one.rs -> two.rs`,
  read the refusal that names the folder and says renaming it takes its character out.

Two mechanisms made the sentence:
the question whether a character stands in the folder's own name was asked of the first character only,
so a refusal whose first character stood in the name said nothing about the characters after it;
and a refusal that names no folder said to take each character out,
though it cannot know which one stands in a real folder's name.

Changed,
in `src/layout_allow_entries.rs`:

- `note_of_an_unseen_character` asks the question of every character of the line:
  `unseen_characters_in_span` counts the characters inside the folder's words,
  the sentence names the rename for those,
  and it names the take-out edit for those outside the name.
  The characters the rename takes out are named as a group (`one of them`,
  `2 of them`,
  `every one of them`),
  because a `that character` after `1 more character` reads as the wrong one.
- A refusal that names no folder names the edit for the one character it placed,
  says how many stand beside it,
  and says that a character standing in a real folder's name is taken out by renaming that folder:
  it cannot tell the two apart,
  and the next run names the folder.
- The one-character sentence says `where it stood if it stood`,
  where the release said `where it stands if it stood`,
  a change no record listed.

Before and after,
for the line `file-uses src/c d<U+200C>x on<U+200B>e.rs -> two.rs`
(the folder's character first,
a file name's second),
whose refusal names the folder:

- before:
  ``The line also holds a zero-width non-joiner (`\u{200c}`) at character 18 of the line, where a reader cannot see it, and 1 more character a reader cannot see, and that character stands in the name of the folder above: renaming that folder is the edit that takes it out.``
- after:
  ``The line also holds a zero-width non-joiner (`\u{200c}`) at character 18 of the line, where a reader cannot see it, and 1 more character a reader cannot see, and one of them stands in the name of the folder above, so renaming that folder takes it out: take out the one outside the folder's name, and write a whitespace character where it stood if it stood where one belongs.``

Before and after,
for the line whose folder the reader does not find
(`file-uses src/c<U+200B> d<U+200C>x one.rs -> two.rs`):

- before:
  `... and 1 more character a reader cannot see: the reader does not treat them as whitespace, so take each of them out, and write a whitespace character where one stood if it stood where one belongs.`
- after:
  `... and 1 more character a reader cannot see: the reader does not treat them as whitespace, so take that character out, and write a whitespace character where it stood if it stood where one belongs. A character that stands in the name of a real folder is part of that name, and renaming that folder is the edit that takes it out.`

The controls are `a_refusal_names_the_edit_for_each_character_by_where_it_stands`
(whole sentences,
for the folder's character second,
for it in the middle of three,
for it first with a file name's after it,
for one character outside the folder's name,
and for a refusal that names no folder,
with the all-in-folder sentence as its control) and the strengthened
`a_refusal_leaves_the_folder_s_own_character_out_of_its_advice`.
Each was shown able to fail by putting the release's shape back:
with the question asked of no character the new test read
`... and 1 more character a reader cannot see: the reader does not treat them as whitespace, so take each of them out, ...`,
and with the release's folder-less sentence back it read
`... so take each of them out, and write a whitespace character where one stood if it stood where one belongs.`
The same test asserted both sentences whole.

The way not taken is to teach the reader a reading that folds an unseen character into the folder's own whitespace,
so that the refusal names the folder in the line the read used.
That costs a new reading in `spaced_file_use_folder`
and a membership test that is a set of places rather than a span,
and it changes which folder a refusal names,
where this round kept the folder each refusal names exactly as it was.
The sentence now says what is true without it:
the placed character's edit,
and the rename for a character in a real folder's name.

#### A folder a dead key line names is listed once for a list

The read's Low 1,
quoted:

> a dead key line whose edited text names a real folder with a space and many files costs lines times entries;
> the record and the README say the cost is linear in the list

Reproduced on the released binary,
with `src/docs notes` a real folder holding 1,000,
5,000 and 20,000 files and no `.rs` file,
and M lines `<BOM>file-uses src/docs notes f<i>.rs -> g<i>.rs`:
100,
200 and 400 lines cost 0.050,
0.092 and 0.177 CPU seconds over 1,000 files,
0.215,
0.400 and 0.814 over 5,000,
and 0.830,
1.635 and 3.075 over 20,000,
where the same lines naming a folder of 5,000 files whose name holds no space cost 0.007 to 0.009 s
and the edit is a five-word line,
so no refusal is built.
The cost doubled with the files and with the lines,
and the source of the release made it plain:
`entry_of` called `holds_a_module_file`,
which reads the folder,
every time a refusal named such a folder,
and `dead_entry_findings` reads some lines twice.

Changed:
`PackageFolder` keeps one answer per folder for the module-file question,
as it already kept the longest name,
and `entry_of` asks it instead of the free function.
With the release's per-line call put back,
`a_list_of_six_word_edits_lists_the_package_folder_once` read
`50 six-word edits listed the folder they name 100 times for a module file`
(twice per line,
the removal reading and then the space reading);
with the answer kept per folder it reads 1.
That control now creates files in the folder it names,
which is what made the old control green:
it counted the longest-name listing only,
on a folder created empty.

Measured on 2026-11-28,
three interleaved rounds on the run's own CPU time,
each figure a ratio to `0.5.2-alpha.25`'s in the same round,
with a byte-identical copy of this release's build as the spread of every round:

- 100 lines:
  0.157 over 1,000 files (range 0.145 to 0.159),
  0.047 over 5,000 (0.046 to 0.050),
  and 0.022 over 20,000 (0.021 to 0.025).
- 200 lines:
  0.099 (0.085 to 0.119),
  0.025 (0.023 to 0.027) and 0.012 (0.012 to 0.015).
- 400 lines:
  0.058 (0.053 to 0.062),
  0.015 (0.015 to 0.016) and 0.007 (0.006 to 0.008).
- the control,
  200 lines naming a folder whose name holds no space over 5,000 files:
  1.018 (0.925 to 1.086).
- the copy over the fixed build:
  0.830 to 1.144 over the nine shapes.

So the remaining cost is the refusal sentence per line,
which is linear in the list,
and one listing of each folder the lines name,
where the release listed it once per line.
The README's two sentences now say the listing is read once for the list,
and carry these figures.

#### The count of a file name's edit covers the characters that edit changes

The read's Low 6,
quoted:

> The count in a file-name sentence is the edit's count,
> not the line's,
> and it includes a real module's name that the advice function itself leaves alone

Reproduced on the released binary:
for `file-uses src/f o<U+200B>ne.rs -> tw<U+200D>o.rs`,
where `src/f/o<U+200B>ne.rs` is a real module of the folder,
the sentence read
`... and 1 more character a reader cannot see: ... Take both such characters out of the line, then write the file names the rule prints`,
which asks for a change the same sentence undoes:
the next sentence writes the name the rule prints,
which holds that character.
For `file-uses src/g o<U+200B>n<U+200D>e.rs -> two.rs`
the sentence said `the file names` where one name holds both characters.

The session's pick,
with the veto open:
the count and the edit cover the characters the advice changes and no others,
a real module's own name left out as a folder's is,
and the noun follows the number of names.
`unseen_characters_the_file_name_edit_changes` now skips a file name a module of the folder holds
and answers both the number of characters and the number of names,
and `file_names_the_rule_prints` follows the names.
Before and after for the line above:

- before:
  `... and 1 more character a reader cannot see: ... Take both such characters out of the line, then write the file names the rule prints; ...`
- after:
  `... where a reader cannot see it: ... Take that character out of the line, then write the file name the rule prints; ...`

The control is the same test,
`the_count_of_a_file_name_s_edit_covers_the_file_names_characters_only`,
which now asserts the whole sentence for a real module first,
the whole sentence for one second,
and the one-name plural;
with the release's count back it read
`... and 1 more character a reader cannot see: ... Take both such characters out of the line, then write the file names the rule prints; ...`.

The other count,
which this round did not take,
covers every character of the line and names the edit for the file names separately:
it counts characters the sentence does not ask to change,
and a reader who counts the invisible characters in an editor still finds one the sentence never mentions.

#### Two dead key lines whose edits give one line say which lines share the edit

The read's Low 8,
quoted:

> Two or more dead key lines whose edits give one line are each told only to delete,
> and nothing says that one of them could be kept.

The release,
for `\u{feff}uses src/a -> src/b` and `\u{200b}uses src/a -> src/b`,
said of each
`The allow-list entry ... tolerates nothing any more. Delete the line so the list keeps shrinking. The line also holds a byte order mark ... at character 1 of the line, where a reader cannot see it.`
and nothing of the other line.

The package's record,
its README and `two_dead_key_lines_whose_edits_give_one_line_are_not_each_told_it_reads`
say that no such line is told it reads,
because the list refuses the second of the two edits as a repeat.
This round keeps that,
and adds to each such line's sentence which other lines share its edit and that one of them may be kept:

- before:
  ``The allow-list entry ... tolerates nothing any more. Delete the line so the list keeps shrinking. The line also holds a byte order mark or zero-width no-break space (`\u{feff}`) at character 1 of the line, where a reader cannot see it.``
- after:
  the same sentence and then
  ` The line's own edit, taking that character out, gives the same line as line 2: making that edit on one of them and deleting the rest keeps one of them.`

The edit each line names is its own:
a line edited by removing the character says `taking that character out`,
and one edited by writing a space where it stands says `writing a whitespace character where that character stands`.
The record gave no reason against naming the edit,
so the sentence stands.
The control is the same test,
which now asserts the whole message for both lines,
naming two other lines for a group of three,
naming each line's own edit where the two edits differ,
and requiring that a line alone says no such sentence;
with the sentence removed it read the release's message without the added sentence.

#### Two controls that stayed green, and the figure the alpha.24 record gave for the walk

The read's Low 5,
first two controls,
quoted:

> `a_list_of_dead_key_lines_that_read_as_uses_scans_no_other_line` stays green if the old scan is put back,
> because the counter it reads is not on that path;
> and `a_list_of_six_word_edits_lists_the_package_folder_once` stays green under the cost of point 2.

Both reproduced from the source:
the counter was incremented in `entry_holds_key` and `covers_file_use` only,
while the release's repeat question read no entry through either,
and the second control created its folder empty and counted the longest-name listing alone.

Changed:
`AllowList::entries` counts the entries it hands out (`note_entries`),
which is the path every walk over the entries takes,
and `holds_a_module_file` counts its listings,
which is the question the second control now asks of a folder that holds files.
With the release's scan put back,
the first control read `200 dead key lines read 40600 entries of the list, where the reporting hands out 3 lists`:
40,000 for the walk (200 entries per line over 200 lines)
and 600 for the three times the reporting asks for the entries (its length and its two passes).
With the counter handed no entries it read
`200 dead key lines read 0 entries of the list, where the reporting hands out 3 lists`,
so a counter that counts nothing fails the control as a scan does.
With the release's per-line call put back,
the second read 100 listings for 50 lines.

The alpha.24 record's sentence `the walk over the entries reads 40,000 of them for 200 lines`
rests on the alpha.24 round's own record commit `23ebfdb868` (2026-11-28T03:19:55-05:00),
which wrote it;
no committed counter stood on that path then,
so the earlier read could not find what produced it.
The figure is the walk's own count (200 entries per line over 200 lines)
and is now what the committed counter reads with the scan in place,
which is why the sentence is kept.
The same paragraph's `the listing runs 100 times for 50 lines` is what the release's per-line call reads,
two readings per line over 50 lines.

#### What the allow-list round did not do

- The read's Lows 3 and 4 and the third control of its Low 5,
  which are the Markdown line-break round's.
- Issue 6667 (the closure rule).
- The way not taken for the folder-less refusal,
  described above.
- A folder name whose own space the line spells with an unseen character is still no folder the reader finds;
  the refusal says what is true without it and the next run names the folder.

#### Checks run

Each once,
in this branch's worktree,
in its own capped scope:

- `mise run //package/linter/monochromatic-lint:lint:rustfmt`:
  `cargo fmt --check` printed its own command and nothing else;
  exit 0.
- `mise run //package/linter/monochromatic-lint:lint`:
  `cargo check --locked` finished with no warning and no error;
  exit 0.
- `mise run //package/linter/monochromatic-lint:lint:types`:
  `cargo check --locked` and `cargo clippy --locked --all-targets -- -D warnings`
  each finished with no warning and no error;
  exit 0.
- `mise run //package/linter/monochromatic-lint:test`:
  `1220 tests run: 1220 passed, 3 skipped`;
  exit 0,
  and the output names every control this round added or changed.
- `mise run //package/linter/monochromatic-lint:test:host`:
  exit 100,
  `1 test run: 0 passed, 1 failed, 24 skipped`,
  the failure being the closure check's host run,
  whose Dylint driver for the nightly toolchain and `dylint_driver` 6.4.0 are not in this machine's caches and would need network access.
  The task runs that one test and names none of this round's;
  the suite above is where they ran.
- The installed `0.5.2-alpha.25` over the README and this file:
  no finding,
  exit 0.

#### Open for the owner

- The count a file-name sentence speaks of.
  It now covers the characters the file-name edit changes,
  a real module's own name left out as a folder's is,
  and the noun follows the number of names.
  The other count covers every character of the line;
  it names characters the sentence does not ask to change.
- Whether a group of dead key lines whose edits give one line should name the edit at all.
  The record and the tests say no line is told it reads;
  each line now also names the lines that share its edit and says one of them may be kept.

## 0.5.2-alpha.26, read on 2026-11-28

The read covered the release commit `af531c6e82`,
whose previous release is `0.5.2-alpha.25` at `6f52a414fc`,
with the released binary and stand-in `rustup`,
`cargo` and `rustc` programs only:
nothing was built,
no test suite ran,
and no file of this repository was written.
It was written at 2026-11-28T18:03:35-05:00 in a scratch folder that expires a day after its last change,
so what this file uses from it is restated here,
reproduced from the release's own source and from runs of it.
Its counts were no High finding,
two Medium findings,
five Low findings,
and four observations that were not counted.

### The two Medium findings, and what was fixed

Medium 1 was that every non-zero answer of `rustup show active-toolchain` was read as a toolchain that is not installed:
a toolchain file rustup could not parse,
a directory that selected no toolchain at all,
and a download error after a progress note were each skipped with exit status `0`,
and each was given an install command that fills none of those causes.
The round that answered it is recorded in `what-a-failed-rustup-answer-means-2026-11-28/README.md`:
the classifier reads rustup's own words,
a skip is the one answer that names an uninstalled toolchain,
and every other failed answer is a check that could not be made,
which keeps its packages in the run and fails one that the run leaves unchecked at status `2`.
That record names the controls,
and the output each gave with the fix removed.

Medium 2 was that the driver probe could install the library's toolchain on a rustup whose auto-install is on,
although the README said the linter never installs one.
The same round put `RUSTUP_AUTO_INSTALL=0` on the probe and on the other processes,
and `the_dylint_run_has_the_documented_arguments_and_environment` and
`a_toolchain_rustup_reports_as_not_installed_is_a_missing_prerequisite` held it.
The read of `0.5.2-alpha.27` then found that five of those seven processes had no control that would fail without the line,
and that the semantic engine's `rustc --print sysroot` carried no variable at all;
the round recorded below fixed both.

### The five Low findings, and what was fixed

- Low 1,
  a literal `{outside}` in the refusal sentence of `layout_allow_entries.rs`:
  the character and the name are told apart by the edit each needs,
  and `a_refusal_names_the_edit_for_each_character_by_where_it_stands` holds that two-outside case.
- Low 2,
  a `--debug` note that said a package was checked when the failure said nothing was:
  the note is written only after both checks,
  and `a_silent_run_prints_no_checked_note` holds it in the step and in the binary tests.
- Low 3,
  the README no longer naming an unreadable `cargo dylint --version` among the checks that cannot be made:
  the list is back in the README.
- Low 4,
  no control on the cause sentence of an unreadable version:
  `an_unreadable_version_and_a_silent_run_names_the_cause` and
  `an_unreadable_cargo_dylint_version_is_a_note_and_a_recorded_cause` read it.
- Low 5,
  a duplicated paragraph in the doc of `driver_gaps`:
  the paragraph is one paragraph again.

### The observation that was answered

The read noted,
without counting it,
that 24 shell and Python scripts stood under `package/linter`.
The round recorded in `evidence-scripts-become-typescript-2026-11-28/README.md` answered it:
it found 30 tracked scripts,
rewrote six as TypeScript that print the same bytes,
and removed the other 24 as kept evidence that no task reads.
Its three other observations,
about the proposal's stale sentence,
the reach of `--fix` and `--stdin`,
and the README's tail figures,
were no findings,
and this file records none against them.

## 0.5.2-alpha.27, read on 2026-11-28

The read covered the release `0.5.2-alpha.27`,
tag `monochromatic-lint-v0.5.2-alpha.27`,
commit `d0845949d7`,
whose previous release is `0.5.2-alpha.26` at `af531c6e82`;
the merge it carries is `019122316f`.
It read the release diff,
every file that starts a process,
rustup's source at eight tags,
and the Dylint driver's own `rustup` calls,
and it ran the released binary and the `0.5.2-alpha.26` one against stand-in `rustup`,
`cargo`,
`rustc` and driver programs.
It was written at 2026-11-28T19:45:19-05:00 in a scratch folder that expires a day after its last change.
Its counts were no High finding,
three Medium findings and eight Low findings.

The binaries it ran,
by sha256 of the program and of the x86_64 Linux archive:

- `0.5.2-alpha.27`:
  program `257ac38de1c7d55670da3a97dd1540be1a4cd97bbe08ac8d19785bb036d54c7f`,
  archive `112d98923b90cdb00a0a2db95ba6758933ce3e2f4e0df6e710dadea10b96d30f`.
- `0.5.2-alpha.26`:
  program `26c491d33c382e2be23c73ba5e225da2c8fffa2b07f14bfc74fa305d92208705`,
  archive `dc39374e2482d08e68706a110b0b488dfbb0be5000a92e437370193b176357c5`.

### What it confirmed

The release note's two claims held in the released binary.
A failed `rustup show active-toolchain` answer that is not an uninstalled toolchain was a check that could not be made,
and the closure check's processes carried `RUSTUP_AUTO_INSTALL=0`,
where the `0.5.2-alpha.26` binary carried it nowhere.
It made two corrections to the note:
the `(status 2)` is shorthand for a package that is then left unchecked,
and rustup 1.27.1 and older install from `show` and do not read the variable,
so the note's second claim holds for 1.28.0 and from 1.28.1.
Its other working parts,
the Markdown line-break passages of the README and the six TypeScript evidence rewrites,
held on the fixtures it ran.

### What the round answering it fixed

- Medium 1,
  five of the seven processes that carried the variable had no control that fails without it:
  each now has one,
  and the semantic engine's `rustc --print sysroot` carries the variable too,
  with its own control.
  Each of the six controls failed with its source line removed,
  `1 test run: 0 passed, 1 failed`,
  and the stand-in's refusal was the reason.
  The record is `what-a-failed-rustup-answer-means-2026-11-28/README.md`.
- Medium 2,
  a failing `cargo metadata` was read as a cold cache whatever it said:
  cargo's first error line now decides,
  three phrases are a cold cache and anything else is a check that could not be made,
  and the captures with cargo's source lines are in `cargo-offline-failure-answers-2026-11-28/`.
  The README's two sentences that said opposite things about a failing resolve probe now say one thing.
- Medium 3,
  the README said the linter installs no toolchain while the semantic engine's `rustc` query could install the one a directory's file names:
  that query carries `RUSTUP_AUTO_INSTALL=0`,
  and both README sentences say what holds.
- Low 1,
  a comment said rustup 1.28.0 and older ignore the variable because they never install from `show`:
  it now says 1.28.0 does and 1.27.1 and older install from `show` and read no such variable.
- Low 2,
  the skip of an uninstalled toolchain advised an install for a custom toolchain and named a toolchain file the default case does not have:
  each of the three kinds now has the command that fills it,
  and a control holds each phrase.
- Low 3,
  a `rustup` that exists and cannot start,
  and one that exits `0` naming no toolchain,
  were skips:
  both are checks that could not be made now,
  and only a `rustup` that is not installed keeps the skip.
- Low 4,
  a failing `rustc --print sysroot` dropped rustc's words and became a missing-component skip:
  it is a check that could not be made now,
  quoting the compiler's own line.
- Low 5 and Low 6,
  the README and the records said every other variable is inherited and that a real `cargo dylint` run was unchanged:
  they now name the variable,
  what it stops besides a missing toolchain,
  and the fact that Dylint's own `rustup` calls inherit it.
- Low 7,
  the records of the removed scripts had an edited script's pointer at the commit before the edit,
five folders said to hold files they lack,
and a folder named the opposite of its transcript:
  the pointer now names `5c4e04684d` beside the adding commit,
  each folder's contents are stated,
  and `m11-rustup-installs-an-absent-toolchain/` holds its new name with a note in every record that kept the old one.
- Low 8,
  this index ended at the `0.5.2-alpha.25` read,
the crate README cited a handover passage that the release made stale,
and the rustup record cited `src/toolchain.rs` line 103 where line 108 holds the text:
  this entry and the one above are the index's alpha.26 and alpha.27 records,
  the citation now says line 108,
  and the handover passage is left to the coordinator (`doc/handover/` is not a round's to edit).

### What this round left

The handover passage the read named,
`doc/handover/unified-linter-cutover.md`,
still says a finding in a fenced listing keeps its report and loses its edit and that those findings stay open.
The release reports none,
and the file is the coordinator's to change.
Two prose breaks at no semantic boundary stand in files this round changed on lines it did not write:
one in `closure_cargo.rs`,
before `in each target's library directory`,
and one in `closure_driver_probe.rs`,
after `at 1.29.3)`.
Each is a one-line join,
and neither is the round's line to rewrite.

## 0.5.2-alpha.28, read on 2026-11-28

The read covered the release merge `09262944ec`,
between `d0845949d7` (alpha.27) and `139821872d` (alpha.28),
with the installed binary and fixture trees of its own:
it built nothing,
ran no test,
and wrote no file of this repository.
Its counts were one High finding by its own ranking,
which it said plainly was outside the brief's definition of High,
three Medium findings and eight Low ones.
It was written at 2026-11-28T20:31:00-05:00 in a scratch folder that expires a day after its last change,
so what this section uses from it is restated here from the release's own source and from runs of both the released binary and this branch's.

Its binary,
by sha256 of the installed copy,
which is what every reproduction here used:

- `0.5.2-alpha.28`:
  `ec211030c9cf79e70c20230fb38781391042e2f558c35151184275ac4adaddd2`.

That digest is of the file in `~/.cache/toolchain-bin`,
not of the x86_64 Linux archive's program,
and `--version` prints `monochromatic-lint 0.5.2-alpha.28`.

What it confirmed,
and what this round found still to hold:
the class reports the owner's breaks and leaves the two permitted kinds alone;
the 120 bound counts a doc comment's marker and indent exactly;
a join changed no rendering on its sample of 1,213 findings;
the two rules share no position and settle in three rounds;
`--quiet`,
`--silent`,
`--max-warnings`,
severity,
`--fix`,
suppression directives and the notices exemption behave as the release recorded;
and CRLF,
BOM and non-ASCII files report at the right line and column.

### What the round changed

#### A sentence end is a boundary whatever markup follows it (the read's M1)

The read found that a line ending a sentence and then carrying a footnote reference or an inline element was reported,
and that the join its message offers merges two sentences that no rule then reports:
the older rule breaks at no point there either,
because a `[` after the period is no separator.
`ends_at_break_point` read the tree's own answer for the last break point of the line,
and neither a footnote reference nor an inline tag is a text node,
so the answer stood before them and the line looked like one that ends in the middle of a word.
The controls are `a_line_that_ends_a_sentence_then_carries_a_footnote_reference_is_not_reported`,
whose two lines are the read's real instance at `doc/planning/music-player-repository-extraction.md` lines 550 and 551,
and `a_line_that_ends_a_sentence_then_carries_inline_html_is_not_reported`,
whose positive control is the same line with a word after the period.
The answer now also asks whether the bytes after that position hold a word,
and a text node inside an inline element's own tags is markup and not a word.
Both controls fail when the extra question is taken back out.
That answer is the one both rules ask,
so `markdown/semantic-line-breaks` now also leaves such a line ending alone instead of joining it,
which is the same repair and not a second change.

The change moves counts of this class down by the breaks whose line ends at a sentence and then markup,
three lines of the read's one sample file,
and no whole-tree run was made to re-count the tree.

#### The sentence end is read in the prose, and one break asks one question (the second-pass read of 0.5.2-alpha.30's M1, M2 and M3)

Added 2026-11-29.
A second-pass read of `0.5.2-alpha.30`,
by a reader of the coordinating session's own vendor and so not an independent review,
found the two sentences above true only for the shapes they were written on.
The round of 2026-11-29 fixed what it found in Medium 1,
Medium 2 and Medium 3.

Medium 2 is that `markdown/semantic-line-breaks` still joined two sentences on a line holding two or more breaks:
`alpha, beta, end.[^1]` then `Second sentence starts here.` came out as one line,
which is what the sentence above says it no longer does.
The words question moved the one forward-only cursor the break-point question read,
so the second fragment of a line found no text node at its own break point and answered that the line ends at none.
The fold keeps no cursor now:
`text_at`,
`carries_prose` and `last_break_point` each find their first run by binary search,
so a question asked twice,
or about an earlier byte than the question before it,
answers what the first ask answered,
and the sentence above holds for that shape too.

Medium 1 is that the last break point of a line was taken from the line's raw bytes,
so one of `. , ; : ? !` inside a footnote label (`.[^fn:1]`),
a tag's attribute (`.<sup id="fn:1">`),
a comment or a link's destination hid the sentence end before it.
`ParagraphProse::last_break_point` answers the last break point the line's own text nodes hold,
and a code span's own period stays no break point of this rule,
which the fold's own control on a code span holds.

Medium 3 is that every start tag counted as an element an end tag would close,
so a void element,
a start tag the paragraph never answers,
and text that only looks like a tag (`Option<T>`) all made every later word of the paragraph markup.
A start tag opens an element only when a later end tag of the same paragraph names it,
and the void elements are the HTML standard's own list,
cited where it stands in `markdown_paragraph_prose.rs`.

The read also showed that the words sentence above silences prose:
`Press the key. <b>Ctrl C copies it</b>`,
`Done.<span>trailing words here</span>` and `Open the file notes.<code>txt</code>` were all silent,
where the sentence was written for a marker such as `<sup>1</sup>`.
This round's pick,
with the owner's veto open,
is that a text node standing inside an inline element or a link is markup when it holds no letter and words when it holds one,
so a marker of digits stays no word and a reader's prose is read.
Three other readings were built and each was run once over the repository's tracked Markdown and its Rust doc comments
(7,779 files,
the paths `doc`,
`.agents`,
`package`,
`package-paused`,
`.out-of-scope`,
`package-deprecated`,
`.github`,
`.pi`,
`.config` and the four root Markdown files):

- Every closed element's text is markup,
which is the release's own reading:
132,626 findings,
  and it is the reading that loses the three prose lines above.
- A named marker list (`sup`,
`sub` only) is markup:
132,628 findings,
  the same finding on every file of that set as the pick,
  and it costs a list of element names this crate would have to keep,
  and it silences the words of `<sup>see the note</sup>`.
- A text node holding no letter is markup wherever it stands:
132,623 findings,
  the same two lines added as the pick and five lost,
  each a break whose remainder is a number or a code-only tail a reader reads
  (`doc/audit/tech-btf-reader-for-the-zfs-layout-checker-vet-2026-11-20.md:55` is one).
- The pick adds two findings to the release's set and loses none:
  `doc/handover/repo-review-2026-10-31.md:3050` and `:3052`,
  two breaks that a `<name>` start tag the paragraph never closes had silenced.

The records this leaves open are the owner's:
the pick above waits for a veto,
and the class's two open questions (`--max-warnings 0` and whether a whole-tree run's output is usable) are untouched.

#### A line that opens a span is the reported kind (the read's L1)

`permitted` read the line's first word before it asked what the line opens,
so `` `and` something ``,
`` `for` loops ``,
`*which* follows` and `**or** follows` were kept out of the report by the conjunction kind.
The proposal classifies a break by the first of the line's kinds that matches,
in the order `block-marker`,
`parenthesis`,
`inline-span`,
`conjunction`,
`dash`,
and the record's answer reports the span kind,
so the two kinds are now read in that order.
`a_break_before_a_span_around_a_listed_word_is_reported` fails without the ordering and has the permitted conjunction as its positive control.
This moves counts up,
by the read's rough 62 lines in 52 files of the tracked Markdown.

#### The bound counts the column the joined line has (the read's L3)

The bound used the paragraph's first continuation indent,
which a later line the old hard wrap wrote can be indented deeper than,
so a joined line of 120 to 123 characters was reported on the read's `deeper2.md` shape.
The column is now the joined line's own:
the paragraph's marker column for its first line,
which is what a list item or a quotation writes before it,
and the line's own indent for a later one.
`a_line_indented_deeper_than_the_first_continuation_is_measured_at_its_own_column` and `a_break_whose_joined_line_reaches_the_bound_at_the_deeper_indent_is_not_reported` both fail without it,
each with the one-character-shorter line as its positive control.

#### The message says what a join leaves standing (the read's L4)

The message said only that joining repairs the break.
It now says what the repair leaves behind:
a dash at the break stays in the joined line,
and joining two lines can take a later break of the same paragraph past the bound,
which silences that break's own finding instead of repairing it.
`a_join_that_leaves_a_later_break_too_long_silences_it_and_the_message_says_so` shows the silence on three lines of ten words each,
and the message's own sentence is pinned whole by `the_message_names_the_break_its_two_lines_and_the_missing_fix`.

#### A host file is indexed once, and a Rust host is not parsed for it (the read's M2)

The read found each finding in a Rust doc comment parsing its host file again:
`host_span` built a `RustSource`,
which parses the whole file,
for every label of every finding,
so a file's cost was its findings times its size.
It is now a line scan of the host,
held once on the root snapshot and shared by every finding projected through it,
and it answers with the same arithmetic `RustSource::span` answers,
through the one function both call.
`a_host_file_s_position_index_is_built_once_for_every_finding` counts the builds and the bytes they covered,
so an index built per finding covers the host's size times its findings and fails;
it does fail with the per-call index put back.

Measured on this branch's debug build,
each arm one run in its own capped scope with one CPU quota,
the class against the same file under a cheap rule in the same round,
as CPU seconds,
and the growth per doubling of the findings:

```text
doc comments  class before  cheap before  class after  cheap after
250                   1.12          0.03         0.05         0.03
500                   4.55          0.08         0.10         0.08
1000                 19.38          0.24         0.26         0.22
```

The class arm is 37,
57 and 81 times the cheap arm before the change and 1.7,
1.3 and 1.2 times after it,
and doubling the findings multiplied it by 4.06 and 4.26 before and by 2.0 and 2.6 after.
At a fixed 250 findings and a file padded to 17,890,
66,780 and 216,780 bytes,
the same arms read 1.16,
10.50 and 39.94 seconds before and 0.04,
0.08 and 0.23 after,
against a cheap arm of 0.03,
0.08 and 0.23:
the cost was the file's size times its findings,
and it is now the file's own size.
Each figure is one run,
so no spread is measured here,
and a ratio smaller than this machine's own noise would not be a finding;
these are ten to eighty times it.

#### One paragraph is folded once (the read's L8)

Each pair of a paragraph's lines walked the whole paragraph's subtree,
twice:
once for the text node a break point stands in and once for the words after the break,
so a paragraph's cost grew with the square of its length.
The second-pass read of `0.5.2-alpha.30` (its Low 3) found that shape named too widely:
a plain-text paragraph is one text node,
so the walk visited one node per pair and no square ever appeared
(alpha.29 read 0.02 s of CPU on one paragraph of 8,000 plain-text lines with a comma in each,
and alpha.30 read the same).
The shape that was costly holds an inline node in many lines,
which is the paragraph staged below:
a code span and a comma in every line.
`markdown_paragraph_prose.rs` folds the paragraph's inline nodes once,
in source order,
and it is what the sentence-end question reads as well.
Where this entry said one cursor answers every later pair,
the round of 2026-11-29 replaced that cursor with a binary search per question,
because a cursor both questions moved answered the fixer's second fragment with the wrong answer
(see "The sentence end is read in the prose" above).
Measured the same way,
one paragraph of N lines against the same bytes in two-line paragraphs of the same round,
as CPU seconds:

```text
lines  one paragraph before  pairs before  one paragraph after  pairs after
2000                  0.87          0.06                 0.07         0.06
4000                  3.25          0.10                 0.14         0.10
8000                 12.92          0.19                 0.27         0.21
```

The one-paragraph arm is 14,
33 and 68 times the two-line-paragraph arm before the change and 1.2,
1.4 and 1.3 times after it,
and doubling the lines multiplied it by 3.74 and 3.98 before and by 2.00 and 1.93 after.

The read said the same walk had slowed `markdown/semantic-line-breaks` too.
Three staged shapes of mine,
with a break in every line and a paragraph of 2,000 to 8,000 lines,
were linear on the older rule alone both before and after this change,
0.05 to 0.16 and 0.05 to 0.19 seconds as the lines quadrupled,
so the shape the read staged is not one I reproduced;
what is certain is that the guard both rules ask now takes the fold and walks the paragraph once.

The two counters that hold these costs are in `counted_work.rs`,
test builds only,
and they count work and never a clock,
because a clock would read this machine's load.
`a_paragraph_of_many_lines_is_folded_once_and_asked_in_one_pass` bounds one subtree walk per paragraph and fails at four times the steps for twice the lines when the scan restarts from the paragraph's first run,
and `a_fold_that_visits_nothing_fails_the_growth_bound` is its positive control.
The second-pass read of `0.5.2-alpha.30` (its Low 1) noted that this control counted the words question's steps and not the break-point question's,
so a break-point question that scanned from the first run passed it.
The round of 2026-11-29 counts the search's comparisons too:
with a search that reads every run from the first one the control fails at 6,322 to 25,442 comparisons when the lines double.

#### Outputs the release changed without naming them (the second-pass read of 0.5.2-alpha.30's Low 4)

Added 2026-11-29.
This entry carries the class's account from `0.5.2-alpha.28` on,
so what `0.5.2-alpha.30` also changed belongs here.
The second-pass read of that release found two groups of shapes that went silent in it and that no note of it names,
each consistent with the boundary rule above rather than a defect:

- `Ask Dr.[^1]` then `Smith about it later today.`;
`He bought pens, paper, etc.[^1]`;
  `He waited...[^1]`;
  and `The value is 3.[^1]` then `14 is the next digits in the same number.` Their footnote-free forms (`Dr.`,
  `etc.`,
  `...`,
  `3.` at a line's end) were already silent in both releases,
  and the undercount they leave is the one the proposal states for an abbreviation and an ellipsis,
  which now also covers a footnote after one.
  `He waited...<sup>1</sup>` was already silent in both.
- `Read [the docs.](/x/y)` then `in the shell and wait.`,
and the same with `[^1]` after the link:
  a period that ends a link's own text at the line's end is a boundary like any line ending in a period.
  The same shape with an absolute URL (`https://example/x`) stayed reported in `0.5.2-alpha.30`,
  because the `:` in the URL was the last break point of the line,
  and the round of 2026-11-29 silences it with the sentence end read in the prose
  ("The sentence end is read in the prose" above).

Still reported in both releases,
and unchanged:
`` Run the command `foo.` `` then `in the shell and wait.`,
with and without a footnote or a `<sup>` after the span,
and `3.14` and `notes.txt` in the middle of a line.

### Where the code and the record disagree about scope, and what this round did

Three of the read's Lows are places where the code and the proposal's own text seemed to disagree.
In each,
the proposal decides,
and the code already agreed with it:

- **L2.**
  A continuation line inside a block quote is not reported,
  and neither is a next line that starts with `<` or `|`.
  Predicate `B` is "every `A` break whose two lines the shipped join's guards allow",
  and the proposal adds:
  "every other guard is the shipped one."
  (`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
  "Report only a break a removal can join (`B`)").
  A join of a quoted line would have to delete the quotation's marker,
  so the shipped block guard refuses it and the class leaves it out,
  and the read is right that the record did not say so.
  The crate's `README.md` now names the three exemptions,
  and the `prose` doc comment no longer suggests that a quoted line's kind can decide a finding.
  No behaviour changed.
  Whether the class should report a quoted continuation is a question this round leaves to the owner:
  it needs a join that deletes the marker,
  which is a fix no release has.
- **L5.**
  A footnote definition holds its own paragraph and a tag-like element holds another,
  and the class walks both.
  The survey counted the same way:
  it visits every `Paragraph` node of `visible_nodes`,
  which is the walk the class makes,
  so its `221,759` breaks at no boundary include both kinds.
  The older rule skips them for its own reasons:
  its `paragraph_for` refuses a `FootnoteDefinition` ancestor,
  and its `is_tag_like_paragraph` skips a paragraph whose whole source is one tag.
  So the two rules differ in scope,
  and the class's side of that difference is the proposal's.
  The `README.md` now says so,
  and the module's pseudocode no longer says the class walks only the paragraphs the older rule reports nothing in.
  No behaviour changed.
- **L6.**
  A line that ends in an abbreviation or an ellipsis is a boundary here.
  The proposal says so,
  and that the survey therefore undercounts by that small class,
  in the passage that defines a break at no boundary.
  The class does exactly that,
  `ends_at_break_point` reads the final `.` as the boundary and the older rule asks for no break after an abbreviation or an ellipsis,
  and the read's own sample found every such line ending to be a sentence end.
  No behaviour changed,
  and the `README.md` now states it.

### What this round did not do

- The read's High finding,
  a package gate at `--max-warnings 0` that the class alone fails,
  and its Medium finding on 58 MiB of output for a whole-tree run:
  both are choices for the owner,
  carried by the coordinating session.
  What this round did is make the `README.md` sentence about the exit status true and name that caller's kind:
  a caller that passes `--max-warnings <N>` fails its run when warnings exceed `N`,
  and `package/git-policy/cli`'s `lint` task passes `0`.
- The read's L7,
  its record's own figures,
  is corrected in `doc/a-semantic-line-break-at-no-boundary-reported-over-the-tree/`:
  the arm B to arm A range,
  the peak memory ratio and the rounds it spans,
  the time spread,
  the claim that holding the findings was the whole extra memory,
  and the window `command.txt` named.
  No whole-tree run was made here,
  and none of those figures was measured again.
- No whole-tree run of the linter,
  no release,
  and no change to a severity,
  a threshold,
  a task or an entry of `monochromatic-lint.config.jsonc`.

### Checks run

Each once,
in this round's worktree,
in its own capped scope:

- `mise run //package/linter/monochromatic-lint:lint`:
  `cargo check --locked`,
  exit 0.
- `mise run //package/linter/monochromatic-lint:lint:types`:
  `cargo check --locked` and `cargo clippy --locked --all-targets -- -D warnings`,
  exit 0.
- `mise run //package/linter/monochromatic-lint:lint:rustfmt`:
  `cargo fmt --check`,
  exit 0.
- `mise run //package/linter/monochromatic-lint:test`:
  `1279 tests run: 1279 passed, 3 skipped`,
  exit 0.
- The installed `0.5.2-alpha.28` over the two files this round changed:
  no finding,
  exit 0.

### Open for the owner

- Whether the class counts against a package gate at `--max-warnings 0`.
  It does,
  and `package/git-policy/cli`'s task passes `0`,
  so that task is red for this class alone until either the tree is joined or the task's threshold moves.
- Whether 58 MiB of output for a whole-tree run is usable,
  and whether the root tasks should pass `--quiet`.
- Whether a continuation line of a block quote,
  and a next line that starts with `<` or `|`,
  should be in the class.
  Reporting them needs a fix that deletes the marker,
  and neither rule has one today.
- Whether a paragraph that is entirely one tag-like element should be a paragraph for this class at all,
  given that the older rule skips it.

## 0.5.2-alpha.29, read on 2026-11-28

The read covered the release `0.5.2-alpha.29`,
tag `monochromatic-lint-v0.5.2-alpha.29`,
commit `c2dbac2981`,
whose previous release is `0.5.2-alpha.28` at `139821872d`,
and it read that range whole.
It ran both released binaries against stand-in `rustup`,
`cargo` and `rustc` programs,
and it captured real cargo's own answers with the network unreachable.
Its counts were no High finding,
four Medium findings and six Low findings,
and it wrote at 2026-11-28T21:14:12-05:00 in a scratch folder that expires a day after its last change,
so what this section uses from it is restated here from this round's own source and runs.

The release turned several answers of the closure check into "a check that could not be made",
which is exit status `2`,
and the read found three states read as the wrong one.

### What it confirmed

- A cold registry is a skip with `cargo fetch --locked`,
  in every registry shape the read could build offline.
- The three rustup phrases and their source lines hold at 1.29.3,
  and each of the three toolchain kinds has its own command.
- Every process the linter starts through `cargo`,
  `rustc` or `rustup` carries `RUSTUP_AUTO_INSTALL=0`,
  and the semantic engine's `rustc --print sysroot` carries it too.
- The README's exit-status section matches the binary,
  and no exit status changed except the ones it named.
- Both released binaries gave identical findings and exit `0` over `package/jsonc-edit/core-rust`,
  so no warm state regressed.

### The Medium findings, and what was fixed

- Medium 1,
  a git dependency whose database the cargo home does not hold was "not a dependency this machine can fetch"
  and exit `2`.
  It is the same gap a cold registry is,
  and `cargo fetch --locked` fills it:
  the answer's last line says `can't checkout from '...': you are in the offline mode (--offline)`
  (cargo's `src/sources/git/source.rs:220`),
  and its first line names the dependency and not the cause
  (`src/resolver/dep_cache.rs:328`).
  Fixed:
  `closure_offline_answer::offline_stop` reads the whole answer for that phrase,
  so the package is skipped with the fetch command,
  and the message quotes the checkout line.
  The control is `a_git_checkout_the_offline_mode_refused_is_a_cold_cache`,
  which rests on `doc/cargo-offline-failure-answers-2026-11-28/git-checkout-offline.stderr`,
  a capture this round made.
  The same round proved the warm arm:
  `cargo fetch` with the offline flag off copied the `file://` database in,
  and the same `cargo metadata --offline --locked` then exited `0`.
  The read's own warm captures had failed because it ran `cargo fetch` with `CARGO_NET_OFFLINE=true`,
  which refuses a git checkout whatever the database holds.
- Medium 2,
  a lockfile a raised requirement made stale was a cold-cache skip with advice that could not help.
  The read's premise does not hold,
  and the captures show why:
  a raise that no offline version satisfies prints `failed to select a version for the requirement`
  (`raised-requirement.stderr`),
  while a lockfile cargo refuses to update is a different answer,
  `cannot update the lock file ... because --locked was passed to prevent this`,
  printed only when the version the manifest needs **is** available offline
  (`lock-would-change.stderr`).
  So cargo never refuses the lock in the state the classifier reads,
  and the verdict the release gives that state is not the defect.
  The message was:
  it offered a fetch that cannot help,
  which `raised-requirement-fetch-cannot-help.stderr` in the same folder shows failing with the line the probe read,
  and it dropped cargo's own `note:` about re-vendoring.
  Fixed:
  both arms of that phrase now name both causes and both commands,
  `cargo fetch --locked` for a cache that lacks the version the lockfile pins,
  and `cargo update` or a re-vendored source for a requirement that outgrew it,
  with the sentence that cargo's answer does not say which one it is.
  The control is `a_requirement_the_offline_copy_has_no_version_for_names_both_causes_and_both_commands`,
  which rests on `raised-requirement.stderr`.
- Medium 3,
  a package with a `Cargo.toml` and no `Cargo.lock` went from a skip to exit `2` with a message that offered no
  command,
  and no record named the state.
  Fixed:
  the verdict stays status `2`,
  the message names the state and `cargo generate-lockfile --offline` with the directory to run it in,
  and the crate README and `doc/cargo-offline-failure-answers-2026-11-28/README.md` name it.
  Cargo's own `help:` line is quoted beside it,
  and `no-lockfile-generated.Cargo.lock` and `no-lockfile-metadata-after-generate.stderr` show that the
  command it names writes a lock the same probe then accepts.
  The control is `a_lockfile_state_names_the_command_that_writes_it`,
  which holds both lockfile states and rests on `no-lockfile.stderr` and `lock-would-change.stderr`.
- Medium 4,
  no control held the third phrase,
  the one this machine's own cold Dylint driver cache prints,
  and no red was recorded for the classification controls the release added.
  Fixed:
  `an_archive_the_cache_lacks_is_a_cold_cache` holds the phrase and rests on `failed-to-download.stderr`.
  Every control the read listed was shown to fail with its rule taken out,
  and so was every control this round added:
  the phrase,
  the git checkout,
  both lockfile states at step and at binary level,
  the workspace remedy,
  the resolve probe,
  the three toolchain advices,
  the path that holds the words,
  the rustup that says nothing,
  the compiler that cannot answer at unit and at step level,
  the compiler program the bare `cargo` name selects,
  the skip that names its command,
  the coloured answer,
  and the requirement with two causes.
  Each is recorded by the round's own scratch log,
  which expires,
  so what lasts is this list and the controls themselves.

### The Low findings, and what was fixed

- Low 1,
  the compiler check's new arm had no control at step or binary level,
  and the README omitted it.
  Fixed:
  the compiler program is now its own parameter of the step
  (`compiler_program_for` and `closure_step::run_closure_step_at_with`),
  so `a_compiler_that_cannot_answer_is_named_by_a_run_that_prints_no_record` reaches the arm with a stand-in compiler,
  and its control fails when the arm reports a missing component instead.
  The README's list of checks that could not be made names `rustc --print sysroot` now.
- Low 2,
  the uninstalled-toolchain skip lost the command that printed the words.
  Fixed:
  the reason is rustup's refusal,
  `` `rustup show active-toolchain` failed (exit status: 1): ... ``,
  which keeps the sentence and names the speaker,
  and the skip's control asserts it.
- Low 3,
  a coloured cargo answer after any earlier line read a cold cache as a failure.
  Fixed:
  `cargo_error_line` and `offline_stop` read the answer without its ANSI escapes,
  in one pass,
  so `CARGO_TERM_COLOR=always` classifies like a plain answer.
  The control is `a_coloured_answer_is_read_like_a_plain_one`,
  which rests on `coloured-cold-registry.stderr`.
  A `cargo` wrapper's warning line before the error is still skipped,
  which the same control holds.
- Low 4,
  only cargo's first error line was quoted under a sentence about dependencies,
  so the remedy cargo printed was dropped.
  Fixed:
  every "could not be made" message quotes the whole of cargo's answer,
  and the two lockfile states say what they are before it.
  `a_workspace_error_keeps_the_remedy_cargo_printed` holds the workspace case,
  whose remedy has no `help:` label,
  and `a_manifest_cargo_cannot_parse_is_a_check_that_could_not_be_made` holds the position cargo prints
  below its error.
- Low 5,
  two pieces of install advice were wrong for rare arms.
  Fixed:
  `rustup toolchain install` with no toolchain named installs whatever the directory selects,
  so the advice no longer claims a toolchain file names it
  (rustup's `ActiveSource::OverrideDb` builds the same phrase),
  and a default that names a linked custom toolchain is offered the link and
  `rustup default <toolchain>` beside the install,
  because `rustup toolchain install` refuses that one
  (rustup 1.29.3's `src/config.rs`,
  `ensure_active_toolchain`).
  The controls are `a_directory_override_that_is_not_installed_is_a_missing_prerequisite` and
  `a_default_naming_a_linked_custom_toolchain_offers_the_link_and_a_new_default`.
- Low 6,
  two sentences claimed more than the code knows.
  Fixed:
  the README scopes "It installs no toolchain" to `rustup` 1.28.1 and later,
  and says that 1.27.1 and older install from `show` and read no such variable;
  the classifier's comment,
  which claimed a cold cache is the one failed resolution the package's directory fills,
  is gone with the classifier:
  `closure_offline_answer` names what each phrase covers,
  and a typo'd crate name and an unsatisfiable requirement are named as the arms they are.

### Where the code and the record disagreed, and what this round did

- The crate README said a `cargo metadata --offline --locked` failure that "says anything else"
  is status `2` "quoting cargo's first error line",
  and named a lockfile cargo refuses to update among them.
  It now names the three states that are skips,
  the lockfile states with the command that writes each,
  and the whole message that every other failure quotes.
- `doc/cargo-offline-failure-answers-2026-11-28/README.md` claimed three phrases as the cold cache and said
  "no phrase is claimed" for a git source and a replaced source.
  It now holds this round's captures of both,
  says what tells the states apart and what does not,
  and records that a raised requirement and a cold cache are not told apart by the answer.
- The `rustup` record's account of the three kinds holds;
  this round changed only the advice,
  not the classification.

### What this round did not do

- No release,
  no dependency change,
  and no change to a severity,
  a threshold,
  a task,
  or an entry of `monochromatic-lint.config.jsonc`.
- The read's remaining work,
  the class of a line break at no semantic boundary and the two open questions about it,
  belongs to the alpha.28 entry above and is untouched.
- The read's own count of "a healthy machine exits 2" for Medium 3 stands:
  this round kept that verdict,
  because the release's rule is that a check that could not be made is status `2`,
  and the state is a package the closure check cannot resolve.
  What it fixed is that the person is told what creates the lock.
- Four prose breaks at no semantic boundary stand in files this round changed on lines it did not write:
  two in `closure_cargo.rs` and `closure_driver_probe.rs` that the alpha.27 entry records,
  one in `closure_driver_tests.rs`,
  and one in `closure_step_tests.rs`.
  Each is a one-line join on another round's line,
  and the linter reports them as warnings on those lines,
  not on any this round wrote.

## 0.5.2-alpha.31, read on 2026-11-28

The read covered the release `0.5.2-alpha.31` against its previous release `0.5.2-alpha.30`,
and wrote its text at 2026-11-28T22:59:48-05:00.
Its counts were no High finding,
one Medium finding and eight Low findings.
No round had changed anything for it when this text was lifted,
so every finding under this heading was open then.
A round did change them on 2026-11-29:
the part at the end of this section,
"What the round of 2026-11-29 did for it",
says what for each finding.
What follows is the read's own text,
lifted 2026-11-28T23:16:29-05:00 by the coordinating session's script from a scratch folder that expires;
the words are the reader's,
so "I" in them is the reader.

### Medium 1: a cold git dependency with an absent or stale lock is a skip whose command cannot finish it

Where:
`src/closure_offline_answer.rs:265` and `:313`.

```rust
if trimmed.contains(GIT_CHECKOUT_OFFLINE) || trimmed.contains(GIT_LOOKUP_OFFLINE) {
```

Expected:
a skip whose command fills the gap,
as the README says of the git bullet
(`README.md:524` to `:528`,
"the same command,
which fills the git database too") and as the capture record says ("A gap a fetch fills",
`doc/cargo-offline-failure-answers-2026-11-28/README.md:66`).

Found (ran,
`s03`,
`s04`,
`s06`,
`s11`):
the record's proof is the one shape where the lock pins the git revision.
I reproduced that shape and the record holds:
a lock that pins the rev,
cold database,
`cargo fetch --locked` exits 0 and the same probe then exits 0.
Four other shapes give the same answer line and the same skip,
and the advised command cannot finish any of them,
because with `--locked` cargo resolves first and refuses to write the lock:

- the repository's own shape,
  a rev-pinned git dependency with a tracked lock whose `rev` was bumped in `Cargo.toml`
  and not in `Cargo.lock` (`s11`).
  `package/terminal/app/Cargo.toml:74` and `package/ide/app/Cargo.toml:142` pin git revs this way.
  alpha.30 gave status 2;
  alpha.31 gives a skip that says `run cargo fetch --locked ... with network access`;
  that command ends in `error: cannot update the lock file ... because --locked was passed to prevent this`
  (status 101,
  run),
  and `cargo fetch` without `--locked` exits 0.
- a lock written before the git dependency was added (`s03` G1,
  G4),
  same result.
- no Cargo.lock at all (`s03` G2,
  `s06`),
  same result (`cannot create the lock file`).
- a branch the warm git database lacks,
  with a manifest the lock does not pin (`s04` G5).
  This is the only state where the classifier's second phrase,
  `can't check for updates in offline mode (`,
  appears
  (cargo's line reads `failed to lookup reference in preexisting repository, and can't check for updates in offline
  mode (--offline)`).
  It exists only for a reference the lock does not pin,
  so `cargo fetch --locked` can never finish it.
  The README's description of the git answer ("`you are in the offline mode (--offline)` on its last") does not fit it,
  and no capture or control holds it.

Effect and rank:
the status falls from 2 to 0 on states where the lock itself is wrong,
which `--locked` exists to refuse,
and the warning's command does not end the warning.
I weighed the brief's "falls" clause.
The fall for a cold git source whose lock pins the revision is the release's intended change and is not counted here
(the skip's command works for it,
ran).
For the other shapes,
every place this repository runs the binary goes through the task `lint:monochromatic-lint`,
which `depends` on `fetch:rust-dependencies` (`mise.toml:1074` to `:1079`):
the root `lint` task (`mise.toml:1022`),
and `.github/workflows/advisory-core.yml:213`,
`task-run lint:monochromatic-lint -- "${files[@]}"`.
The other task,
`format:monochromatic-lint` (`mise.toml:1232`),
runs `--fix`,
which skips the closure step.
There is no git hook (`git config core.hooksPath` is empty;
no `.githooks`,
`.husky` or `lefthook.yml`),
and `rg` found no other use of the binary in `.github/workflows`,
`monochromatic-git-policy-cli.config.jsonc` or `file-enforcer.config.jsonc`.
`cargo fetch --locked` exits 101 on a stale lock (ran),
so the task stops before the linter runs and the fall is not seen there.
A direct run of the binary,
or a package with no tracked lock (the fetch task visits only tracked locks),
does see the skip.
So I rank it Medium:
a real fall on a reachable shape,
shadowed in the repository's own checks.
If the owner runs the binary anywhere without that dependency,
it is High.

Suggested direction,
not applied:
read the lock-refusal phrases (or a lock check) before the git phrases for the skip decision,
or say in the git skip that the lock must pin the revision,
and name `cargo fetch` without `--locked` or `cargo update` for the other shapes.

### Low 1: the stale-lockfile message names commands that can move an unrelated pin

Where:
`src/closure_offline_answer.rs:344`:
"Update it with `cargo update --offline` in {directory},
or rewrite it with `cargo generate-lockfile --offline`".

Expected:
the least change that makes the lock match the manifest.
Cargo's own `help:` line,
quoted in the same message,
says `remove the --locked flag and use --offline instead`,
which keeps existing pins.

Found (ran,
`s04` U1,
`s13`,
`s13b`):
a lock pins `libc`,
the manifest then says `libc = "0.2"` and gains a path dependency.
From these three runs,
offline cargo appears to consider only versions whose archive is cached,
and to fall back to the whole index when none is (inferred from the runs,
not read in cargo's source).
So the outcome depends on the cache:

- the pinned version's archive and a newer one's are both cached (`s13b`):
  `cargo update --offline` and `cargo generate-lockfile --offline` move `libc` from 0.2.189 to 0.2.191,
  and `cargo metadata --offline` (cargo's remedy) keeps 0.2.189.
  The next run is warm either way.
- only the pinned version's archive is cached (`s13`):
  all three keep the pin and the next run is warm.
- nothing cached (`s04` U1):
  the two named commands move the pin from 0.2.100 to 0.2.191 (the newest index entry),
  and `cargo metadata --offline` keeps 0.2.100 but exits 101 (`failed to download`) after it wrote the lock;
  both end in a cold skip.

I looked for the state where the named commands leave the next run worse (the brief's High bar) and found none:
the cost is an unrelated dependency moving to a version already downloaded,
which a diff of `Cargo.lock` shows.
The capture record's proof (`stale-lock-metadata-after-update.stderr`) used a fixture with no registry pin,
so it could not show this.
Why Low:
advice broader than needed,
never unworkable.

### Low 2: the git phrases match on any line, so a planted phrase flips verdicts both ways

Where:
`src/closure_offline_answer.rs:262` to `:268` (scan of every line,
before any other reading) and `:273` to `:277` (lock phrases before cold phrases).

Found (ran,
`s02`,
`s07`,
`s12`).
No Markdown or TOML file under `package/linter`,
nor `mise.toml`,
holds these phrases outside the linter's own README and `doc` (`rg`),
and no `Cargo.toml` under `package` holds `offline mode` (`rg`).

- falls,
  2 to a skip in alpha.31,
  with a message that says "cargo names a crate,
  an archive or a git checkout" about a line that is not cargo's:
  a folder named `you are in the offline mode (x)` under a lock refusal or an invalid edition or a workspace error;
  a manifest line `version = not-a-version # you are in the offline mode (--offline)` that cargo quotes;
  a wrapper line `warning: can't check for updates in offline mode (--offline)` before a manifest error;
  a package or dependency name holding the phrase (cargo rejects it and the name is in the first error line).
- rises,
  0 to 2 in alpha.31:
  a lock refusal in a folder named `no matching package named x` or `failed to download `x``
  (alpha.30 read the folder's phrase in cargo's first error line as a cold cache;
  alpha.31 reads the lock phrase first,
  which is the right verdict);
  a coloured answer whose first line is a wrapper line holding a cold phrase
  (alpha.30 took that first non-empty line,
  alpha.31 reads cargo's `error` line).
- unchanged in both releases,
  and the same defect class:
  a cold phrase in the first error line of a failure that is not cold
  (a manifest with `edition = "2099"` in a folder named `no matching package named x`,
  or a package named so) is a skip.

Why Low:
each needs a multi-word phrase with spaces and a parenthesis in a path,
a manifest line or a wrapper line.
No ordinary checkout of this repository reaches one.
No control holds that a quoted or wrapper line carrying a phrase stays a failure.

### Low 3: the record says the code names two arms it does not name

`doc/second-pass-reads-of-released-versions.md:1987`:
"`closure_offline_answer` names what each phrase covers,
and a typo'd crate name and an unsatisfiable requirement are named as the arms they are."
`rg -i 'typo|mistyped|unsatisf'` over `closure_offline_answer.rs`,
`closure_cargo.rs`,
`closure_driver.rs` and `closure_driver_probe.rs` finds nothing.
Ran (`s06` F1):
`libc = "=0.0.0"` (no published version) gets the two-cause message,
which offers a fetch and a `cargo update`,
and `cargo update --offline` fails with the same line (the fetch failed on the network here).
Ran (`s14` T1):
`libcc = "1"` in a home whose index holds `libc` prints the same `no matching package named` line as a
cold registry and gets the skip with `cargo fetch --locked`.
That a fetch cannot fill a name no index holds is inference;
the run could not reach a network.
The message's "either ... or ..." (`closure_offline_answer.rs:308`) has no arm for a wrong manifest.

### Low 4: "cargo's answer does not tell which cause this is" is false for the cache arm

Where:
`closure_offline_answer.rs:308`,
`doc/cargo-offline-failure-answers-2026-11-28/README.md:165` ("Nothing in the
resolution failure does") and `:175` ("the answer prefers neither"),
`doc/second-pass-reads-of-released-versions.md:1886`.

Found (ran,
`s03` SI;
the other arm in `s01` for a directory source and in `s14` R1 for a registry raise with a lock,
neither of which prints the marker):
a lock that pins `libc 0.2.191` against an index that lists only up to 0.2.189 prints
``error: failed to select a version for the requirement `libc = "^0.2"` (locked to 0.2.191)``.
The `(locked to ...)` text is cargo saying the lock pins a version the index lacks,
which is the cache arm.
The raised-requirement capture has no such text.
The skip is correct and the fetch arm is listed first;
the message could say which arm it is when the marker is present.
With the full index restored,
as a fetch would,
the same probe gives `failed to download` and a skip that `cargo fetch --locked` fills (ran).

### Low 5: message punctuation and attribution

Ran (`s01`,
`s02`):
the message of an unreadable answer ends in cargo's last line and `closure_step_package.rs:295` appends
`. The result is incomplete`,
so a lock refusal ends `use --offline instead.. The result` (two periods)
and a manifest error ends after its caret line as `^^^^^^^^^^^^^. The result`.
A git-phrase line is quoted whole with its `error: ` label
(`Cargo's line: error: cannot create the lock file ...`,
P1 in `s02`),
where every other line is quoted without it.
In the skip that a wrapper line or a quoted line triggers,
the message says `cargo names a crate, an archive or a git checkout` about text cargo did not print.

### Low 6: a directory override naming a custom toolchain gets an install command that cannot work

Where:
`src/closure_driver.rs:271` to `:275` (advice for the `Selected` kind)
and `src/closure_driver_probe.rs:416` to `:430` (the kind comes from the words alone).

Found (ran with a stand-in rustup,
`s05` R6;
read of rustup 1.29.3 `src/config.rs` `ensure_active_toolchain` and `find_override_from_dir_walk`,
`src/toolchain.rs` `with_source`):
for a directory override (the settings file) naming a custom toolchain whose link is gone,
rustup builds `override toolchain 'mine' is not installed: the directory override for '<path>' specifies an uninstalled
toolchain`.
That carries the `specifies an uninstalled toolchain` words,
so it is the `Selected` kind and the advice is `rustup toolchain install` with no toolchain named.
`ensure_active_toolchain` installs only `OverrideCfg::Official`;
for a custom override it calls `Toolchain::with_source` and returns that same refusal,
so the install cannot create it and `rustup toolchain link` is the command.
The merge's comment covers the override database for an official toolchain,
which is right
(`rustup toolchain install` with no names runs `ensure_active_toolchain`,
`src/cli/rustup_mode.rs:752`),
and not the custom case.
alpha.30's advice was wrong for the same state in a different way.
Rare,
and the message ends with "Or point that selection at an installed toolchain".

### Low 7: controls

Read only,
by comparing each rule with the assertions that hold it.
The full account is under the heading "Item 7:
the controls".
The ones that matter:
removing `GIT_LOOKUP_OFFLINE` from `offline_stop` leaves every control green,
and so does moving the lock phrases after the cold phrases.
No control holds a coloured answer behind a line printed before cargo's (the state the strip exists for),
a phrase on a quoted,
path or wrapper line staying a failure,
or the `(locked to` marker.

### Low 8: README and record details

- `README.md:514` and `:554` narrate rounds in a user document
  ("this round added it there",
  "This round reads the whole answer"),
  which reads wrong from the next release on.
- `src/closure_cargo_tests.rs:191` cites cargo `ede6cefea` while `:152`,
  `closure_offline_answer.rs:10` and `cargo --version` give `ae8f06eb4`.
- `doc/cargo-offline-failure-answers-2026-11-28/commands.txt` says the paths in the captures are the folder
  `alpha29-scratch`,
  but the captured text carries a different,
  longer scratch folder name on its first lines
  and `alpha29-scratch` on the git line.
  The captures reproduce:
  I restaged each state and got the same answers apart from paths.

### What I did not review, and why


- A real `cargo dylint`,
  a real driver build and the closure lint itself:
  forbidden to run;
  the stand-ins prove only the verdict path (skip,
  failure,
  or a run that printed a record).
- The network arms of every fetch advice (`cargo fetch --locked` for a cold registry,
  `cargo update` online):
  no network by rule.
  I proved the shape (index restored,
  then the archive-only failure) and the git arms by `file://`.
- cargo versions other than 1.102.0-nightly (`ae8f06eb4`),
  other registry kinds (git index,
  local registry,
  mirrors),
  and Windows or macOS (path forms,
  the escape reader on a Windows console).
- The real `cargo-shadow` wrapper's output (read its source only).
- The test suite,
  which I did not run;
  every statement about controls is from reading.
- The diff itself was read in full:
  all 29 changed files (source whole;
  test files by their diff and,
  in full,
  for the controls this read cites;
  the capture folder file by file;
  the README and the record by diff).
  The test files were not read line by line outside those controls.
- The seven packages and four document folders already compared by the coordinator.

### What the round of 2026-11-29 did for it

The round wrote this part at 2026-11-29T06:15:33-05:00 (`date --iso-8601=seconds`).
It is unapproved and non-final;
only the owner declares the work complete.
Each verdict below says what a fixture run through the round's own build showed,
and the control that holds it.

#### Medium 1: held, and fixed

The finding holds on all four shapes,
and one of its two sentences does not.
The round reproduced each shape with a `file://` git source and a throwaway cargo home
(`doc/cargo-offline-failure-answers-2026-11-28/git-rev-bumped-cold.stderr` and its three siblings),
reproducing the read's own log (`s11`) as it did:
the probe's answer is `can't checkout from '...': you are in the offline mode (--offline)` on all four,
and the lockfile refusal is what `cargo fetch --locked` prints afterwards,
not what the probe printed.
The four shapes are the ones the read lists:
a `rev` moved in `Cargo.toml` alone,
a lockfile written before the dependency was added,
no `Cargo.lock` at all,
and a branch the warm database lacks.
Fixed as one state:
a git cause is decided by the lockfile the package is resolved with,
read at the package directory or the nearest one above it,
and the answer's own `unable to update <url>` line is what that file is asked about.
A lock that pins the source stays the skip alpha.31 intended,
which the round measured again:
`cargo fetch --locked` exited `0` and the probe then exited `0` in the same home.
A lock that pins no revision of it,
or no lockfile at all,
is `Dependencies::Unreadable`:
status `2`,
and the message names `cargo fetch` without `--locked`,
which wrote the lock and then the source on all four shapes and was followed by a probe that exited `0`.
Controls:
`a_git_checkout_a_lock_pins_stays_a_cold_cache`,
`a_git_checkout_a_lock_pins_another_revision_is_no_cold_cache`,
`a_git_checkout_a_lock_without_the_source_is_no_cold_cache`,
`a_git_checkout_with_no_lockfile_is_no_cold_cache` and `a_git_reference_a_lock_does_not_pin_is_no_cold_cache`.
The three that hold the changed verdicts were shown red before the fix
(`a_git_checkout_a_lock_does_not_pin_is_no_cold_cache`,
`a_git_checkout_with_no_lockfile_is_no_cold_cache` and `a_git_reference_a_lock_does_not_pin_is_no_cold_cache`),
and removing the lockfile measurement from `dependencies_missing` fails all of them.

What it does to the exit statuses:
the repository's own `lint:monochromatic-lint` task depends on `fetch:rust-dependencies`
(`mise.toml:1074` to `:1079`),
which runs `cargo fetch --locked` in every package directory with a tracked lock
and throws when one fails (`mise.toml:1048` to `:1072`).
On the repository's own shape,
where a `rev` moves in `Cargo.toml` and not in `Cargo.lock`,
that fetch already failed before the linter ran,
so the task failed there in alpha.31 too and the new verdict changes nothing it sees.
A direct run of the binary over such a package,
or over one whose lock is untracked,
changes:
alpha.31 exited `0` with a skip,
and the round exits `2` and names the command that writes the lock.
Every other place this repository runs the binary goes through that task
(`mise.toml:1022`,
`.github/workflows/advisory-core.yml:213`),
and `format:monochromatic-lint` runs `--fix`,
which skips the closure step.

#### The answer picked for a wrong lock, and the ones the round did not take

The pick,
with the owner's veto open:
a git checkout whose lockfile pins no revision of the source is a check that could not be made,
status `2`,
naming `cargo fetch` without `--locked`.
The capture record's own reasoning supports it:
"a lockfile the command was told not to write" is one of the answers "a fetch changes nothing about",
and the record's last two states are failures for that reason.
The alternatives,
and what each costs:

- Keep the skip on every git shape and name `cargo fetch` without `--locked`,
  so no git shape ever fails.
  Cost:
  a lockfile the linter refuses to write is silently rewritten by whoever follows the advice,
  which is the status fall from `2` to `0` the read measured,
  and the skip then says a package was not checked for a reason a person can remove without noticing.
- Decide by the lockfile and keep the skip,
  naming the command per state.
  Cost:
  the same silence as the previous one,
  with the lockfile reading still to build.
- Fail every git checkout the offline copy lacks.
  Cost:
  the state the release set out to make a skip,
  the one the read's control proved `cargo fetch --locked` fills,
  becomes a failure,
  against the capture record's "A gap a fetch fills".
- Name a lockfile command without `--locked` in the skip and leave the verdict alone.
  Cost:
  the same silence as the first,
  and a skip whose advice changes a tracked file.

#### The eight Low findings

- Low 1,
  held and fixed.
  The stale-lockfile message named `cargo update --offline` and `cargo generate-lockfile --offline`,
  and both moved an unrelated pin from 0.2.189 to 0.2.191 in a throwaway home whose cache held both.
  `cargo metadata --offline`,
  this check's command without `--locked`,
  wrote the lock and kept 0.2.189
  (`doc/cargo-offline-failure-answers-2026-11-28/README.md`,
  "The commands the two lockfile messages name").
  The message now names that command alone,
  the no-lockfile message keeps `cargo generate-lockfile --offline`,
  and `a_lockfile_state_names_the_command_that_writes_it` holds both halves;
  it fails when the named command is swapped back.
- Low 2,
  held and fixed.
  A phrase now counts only on cargo's `error` line or a two-space-indented line of its `Caused by:` chain,
  the lockfile phrases are read before the git ones,
  and the cold phrases carry the backtick cargo prints before a name.
  Controls:
  `a_phrase_on_a_line_cargo_did_not_print_is_no_cause`,
  `a_lockfile_refusal_wins_over_a_phrase_in_a_path` and `a_cold_phrase_in_a_path_is_no_cold_cache`,
  each shown to fail with its line removed,
  and the coloured answer behind a wrapper's own line
  held beside the lookup phrase in `each_cause_is_read_from_its_own_answer`.
- Low 3,
  held and answered.
  A mistyped crate name prints the same `no matching package named` line a cold index does,
  measured 2026-11-29 in a home whose index held `libc` while the manifest asked for `libcc`
  (`doc/cargo-offline-failure-answers-2026-11-28/a-name-no-index-holds.stderr`),
  so no classifier can tell the two apart.
  The skip keeps its fetch and now says,
  beside it,
  that a name no index holds is the other state the same line reads as,
  naming the crate cargo could not find;
  `a_name_no_index_holds_is_named_beside_the_cold_index` holds it.
- Low 4,
  held and fixed.
  A line carrying `(locked to <version>)` names the cache arm,
  so that answer now names `cargo fetch --locked` alone
  (`a_locked_version_the_cache_lacks_names_the_cache_arm_alone`,
  which fails when the marker is not read),
  and the record's "Nothing in the resolution failure does" gained its exception.
- Low 5,
  held and fixed.
  The sentence a check that could not be made appends now starts its own line,
  so no message reads `instead..` or `^^^^^.`
  (`an_unreadable_answer_ends_before_the_incompleteness_sentence`,
  which fails when the full stop comes back),
  and a quoted line carries no `error: ` label.
  The message that a wrapper's line could once trigger is now the same failure as any other,
  and the sentence is the only words the linter adds.
- Low 6,
  held and fixed.
  The installed rustup 1.29.3 answered `rustup toolchain install` in a directory whose override names an
  unlinked custom toolchain with the same refusal,
  and `rustup toolchain link mine <toolchain directory>` made that directory answer
  `mine (directory override for ...)`,
  (`doc/closure-check-a-run-that-checked-nothing-2026-11-28/custom-override/`).
  Rustup's words cannot say which name they read,
  so the skip names both commands and says so
  (`a_custom_toolchain_override_is_offered_the_link_that_creates_it`).
- Low 7,
  held and fixed for the rules it names.
  Removing the lookup phrase from the classifier now fails a control,
  moving the lockfile phrases after the cold phrases now fails one,
  the coloured answer behind a wrapper line has its control,
  a phrase on a quoted,
  path or wrapper line has three,
  and the `(locked to` marker has one.
  Each was shown by removing the line and running the control,
  one at a time on a clean tree.
- Low 8,
  held and fixed.
  The two sentences that narrated "this round" now say what the binary does,
  the three constants that cited cargo `ede6cefea` cite `ae8f06eb4`,
  the cargo of the round that made their captures,
  and `commands.txt` corrects its path sentence in place while the captures stay as they were made.

#### What the round did not do

- It did not re-measure the network arms:
  every fetch it ran reached a `file://` source inside a network namespace,
  so a registry fetch is still unproven here.
- It did not change the reason `fetch:rust-dependencies` fails before the linter runs on a bumped `rev`.
  That is the owner's call,
  and the round's report says so.

## Issue 6654, checked 2026-12-15

Status:
unapproved and non-final.

The reproduction of issue 6654 does not fail on `main` at `5afd3ab824`
or on the released `0.5.2-alpha.24` and `0.5.2-alpha.30` binaries:
a package whose `src/f/mod.rs` holds `#[path = "o<U+200B>ne.rs"] pub mod one;`
and whose file is at `src/f/o<U+200B>ne.rs` is read,
with `rust/file-order-in-folder` selected for its files,
alone or beside `rust/folder-uses-links`.
The same holds for a file name holding each other character `prints_as_nothing` names
and for the same path written with the escape `\u{200b}`.

The one fault found in the conversion of a `#[path]` string into a file name is an escape warning:
`ra_ap_syntax::ast::String::value` returns an error for
`EscapeError::UnskippedWhitespaceWarning` and `EscapeError::MultipleSkippedLinesWarning`,
which Rust reports as warnings and not as errors,
such as a string continued with a backslash before a no-break space or a blank line.
The code ignored the attribute and looked for a file named after the declaration,
so a module with an ordinary name beside the real file was read instead.
`string_literal_value` in `src/layout_source_facts.rs` now unescapes through the literal's own `unescape`
and refuses the attribute only for an error whose `is_fatal` is true.
The controls are `a_path_attribute_reads_through_a_whitespace_warning_and_refuses_an_escape_error`
and `a_path_attribute_with_a_whitespace_warning_is_not_read_by_the_module_name`,
each failing before the change.
