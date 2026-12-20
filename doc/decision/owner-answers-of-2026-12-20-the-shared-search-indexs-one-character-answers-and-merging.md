# Owner answers of 2026-12-20: one-character answers and merging in the shared Search index

The owner answered two questions through the question tool on 2026-12-20;
the answers came back at 16:06 (-05:00).
Each answer is given with the text of the option chosen,
because the answer covers what that text says and nothing more.
The questions followed [the measurements of one-character answers and of merging][record],
with the reviews that record holds and the runs on the crate it reports.
They settle the first two things that [the answers on the shape][shape] left open.

## How the answer to a one-character search is held

Three ways were put to the owner,
ranked by the session as answers kept on the snapshot,
answers filled in the background,
nothing held.
The owner chose option A,
"Keep answers on the snapshot (Recommended)".
The option's text:
"How:
every write (adding tracks,
replacing the library,
renaming folders) also makes the best 500 matches for each first character
and publishes them with the parts in the same atomic step;
a search only reads them.
Stores about 225 KB more memory,
nothing on disk;
no lock.
Pros:
first and repeated one-character search about 1 ms at a million tracks,
at any number of parts.
Cons,
paid by the background writer and never by a search:
the index's share of loading a million tracks about doubles (2 s instead of 1 s in Android-sized batches,
0.8 s instead of 0.4 s in desktop-sized ones);
100,000 tracks about 0.5 s instead of 0.06 s;
your 4,100 tracks about 0.1 s instead of 0.003 s;
replacing a library from names or renaming folders 0.2 s more at a million,
5 ms more at 4,100.
Built on an unmerged branch;
its first version was reviewed by another model and reworked for the findings;
183 crate tests pass.
I merge it if you pick this.
Ranks first:
the only choice that is fast after every change,
and it exists."

What follows from it:

- The candidate's branch,
  `feat/music-player-search-core-parts-hold-one-character-answers-on-the-snapshot`,
  is merged once the tree it makes with `main` passes its checks.
- The slower one-character search that the owner accepted as the parts shape's cost is lowered by it,
  to about 1 ms at a million generated names.
- What the option's text gives as costs to the writer are limits,
  and the work goes on lowering them.

## Merging parts

Three choices were put to the owner,
ranked by the session as never merging for now,
tail merging built in the crate,
Android adding bigger batches.
The owner chose option B,
"Build tail merging in the crate",
the second of that ranking.
The option's text:
"How:
an added batch still becomes a part at once;
when the small parts at the end add up to a set size,
the writer merges them into one part and publishes it in the same atomic way,
with no lock.
Pros:
a few hundred parts at most at any size,
for both apps,
so the Android figures above go away.
Cons:
a round to build and measure it.
The one rule built so far (a last part that grows) brought search times back
but held 255 MB against 180 MB at a million tracks and loaded 1.3 to 5 times slower,
so this needs the better design its author sketched (merge only when the tail is big enough,
with buffers of exact size),
which nobody has measured.
More code in the crate to keep right.
Ranks second:
does the job at very large sizes if it performs as designed,
which is unproven."

The option the session had recommended,
option A,
"Never merge for now (Recommended)",
is therefore not what is built.

What this answer leaves open,
because the option named it without a figure:

- the size at which the small parts at the end are merged.
  The session chooses it from a measurement,
  records it,
  and the owner may veto it.
  It chose 10,000 names on 2026-12-20
  ([the record's heading on tail merging as built](../planning/music-player-shared-search-parts-one-character-answers-and-merging.md#tail-merging-as-built-2026-12-20)).

What the option's text makes a requirement of the build:

- an added batch still becomes a part at once,
  so new tracks are searchable at once;
- a merge is published in the same atomic way as every other write,
  with no lock;
- the rule is measured against never merging and against the last part that grows,
  whose memory and load time the option's text gives as what to do better than.

From the two answers together:
a merge keeps the order,
the positions,
the titles and the paths of the tracks it joins,
so it carries the map of one-character answers over and does not make it again.

[record]: ../planning/music-player-shared-search-parts-one-character-answers-and-merging.md
[shape]: owner-answers-of-2026-12-20-the-shared-search-indexs-shape-the-desktop-and-triple-buckets.md
