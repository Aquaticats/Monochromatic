# Owner answers of 2026-12-20: the shared Search index's shape, the desktop, and triple buckets

The owner answered three questions through the question tool at about 11:34 (-05:00) on 2026-12-20.
Each answer is given with the text of the option chosen,
because the answer covers what that text says and nothing more.
The questions followed three things:
[the proposal on shapes without a concurrency lock][shapes],
its gate review,
and [the triple-bucket measurement][triples].

## The shape of the shared index

The owner's instruction of the same day asked for as few concurrency locks in code as possible,
preferably none
([the earlier answers' section "Concurrency locks"][earlier]).
Four shapes without a lock were put to the owner,
ranked by the session as one owner thread,
immutable parts,
whole copy,
thread-bound object.
The owner chose "Immutable parts",
the second of that ranking.
The option's text:
"How:
each append builds a part that never changes;
one writer publishes the new list of parts atomically (the arc-swap crate;
the tantivy search library holds its searcher the same way),
and a search reads a snapshot.
Stays for good:
a part list,
a rule for merging parts,
and a second path that merges results across parts,
which tests must keep equal to the whole index (the measuring program did not check that).
Pros:
no search ever waits for a writer.
Cons:
the first keystroke is slower while parts exist:
a warm one-letter search took 3.2 ms against 1.7 ms at 16 parts;
a cold one 14 to 24 ms against 10 to 12 ms,
and 31 to 47 ms against 11 to 18 ms at 100 parts;
merging at the end took about 0.6 s with both in memory (317 MB).
Longer searches did not differ beyond noise.
Ranks second:
it pays on first keystrokes to avoid a wait that only happens during loading."

The option the session had recommended,
"One owner thread",
is therefore not built.

What this answer leaves open,
because the option named it without saying how it works:

- the rule for merging parts,
  and what bounds their number;
- how a part's one-character answers are held once the index's cache mutex is gone,
  which decides what the first keystroke costs;
- how every track's display path is swapped across parts;
- what makes the writer one writer.
  An append that says how many tracks it expects to find,
  refused on another count,
  was part of another option's text and is the session's suggestion here.

The owner accepted the slower first keystroke as this shape's cost.
That figure is a limit,
and the work goes on lowering it.

The first two of these the owner settled later the same day:
[the answers on one-character answers and on merging](owner-answers-of-2026-12-20-the-shared-search-indexs-one-character-answers-and-merging.md).
The swap of display paths is built,
and the type orders its writers itself.

## The desktop

The owner chose "Right after the shape (Recommended)".
The option's text:
"How:
step 2 builds the shape in search-core with its tests;
the desktop's service switches to it in its own round,
before Android binds to it.
Pros:
one shape and one test suite for both apps from the start;
every lock around the index goes;
the desktop's writer no longer waits behind readers (55 ms median at a million tracks today).
Cons:
a regression in the desktop's Search could come from this before a phone has run the shape;
step 2 grows by one round.
Ranks first because it is the only way all the locks go now."

## Triple buckets

The owner chose "No triples (Recommended)".
The option's text:
"How:
the shared index stays as it is,
and Android's triple buckets go with its Kotlin index in step 7.
Pros:
less memory,
faster appends,
one layout for both apps.
Cons:
gives up about 2 ms on some searches of three letters and more at a million tracks,
if that gain is real.
Ranks first because nothing measured at your library's size speaks for triples."

[shapes]: ../planning/music-player-shared-search-index-without-concurrency-locks.md
[triples]: ../planning/music-player-shared-search-on-uniffis-jni-backend/triple-buckets-on-the-real-library-2026-12-20.md
[earlier]: owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
