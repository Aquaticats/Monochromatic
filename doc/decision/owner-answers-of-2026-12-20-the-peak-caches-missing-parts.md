# Owner answers of 2026-12-20: the peak cache's missing parts

The owner gave one instruction and one answer on 2026-12-20 about the music player's peak cache,
whose store was built on `main` on 2026-12-19 from a design made outside the repository on 2026-12-18.
An answer covers only what its option's text said;
the text is quoted under its heading.

## The five parts that are built now

At about 09:51 (-05:00) the owner wrote:
"Still missing from the cache plan:
page-at-a-time reads,
read-ahead while scrolling,
keystore notices,
Android's locks,
and resuming the saved track before the whole folder is walked.
Do them."
The message came with a review of `main` against the cache plan,
written by a session that built and ran neither app.
Its resume finding read,
"Resume:
the desktop still walks the whole opened folder before it opens the saved track."
The [current implementation](../planning/music-player-peak-cache-repo-plan.md#current-state-on-main-checked-2026-12-20)
distinguishes the desktop fix from the separate Android launch path in the design.
That review lists more that `main` lacks:
holding the cache in memory at idle,
trying a folder's locks as it is listed,
a new unit at a mount point inside the opened folder,
the reference crate's tests,
overwriting the old `decisions.db` before it is deleted,
and comments that still name `DecisionCache`.
The owner named none of those in the instruction.

## Trying a folder's locks as it is listed

The question,
answered through the question tool at about 10:06 (-05:00),
said that resume and one keystore notice depend on this part:
without it,
a launch where the keystore does not give the secret still walks the whole opened folder
before the saved track opens,
and the notice "The last track couldn't be reopened" cannot be timed as the design says.
The owner chose "Build it once page reads merge (Recommended)".
The option's text:
"How:
a round makes the listing report each finished folder to the cache service,
which tries that folder's time locks at once (skipping folders that hold only one subfolder),
and resume takes the secret from whichever answers first,
keystore or lock.
Pros:
resume and that notice work without a keystore,
as the design describes.
Cons:
one more round in the desktop cache service,
so read-ahead while scrolling either waits behind it or is merged with it."
The two options not chosen were "Build it after the five parts are merged" and "Leave it out".

The other parts of the review's list stay as they were:
not named,
and not started.
