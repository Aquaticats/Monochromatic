/**
 How a `sizes` listing is laid out, in the words every backend shares, so one
 command reads the same whichever provider it asks.

 The number of rows is a choice this build makes, recorded here because nothing
 else decides it: the project's own worked example of the listing prints "the
 four cheapest of the sizes that fit"
 (`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
 Decision 3), and a listing longer than that hides the marked row among rows a
 person cannot compare, while the create only ever takes the first. The header
 names how many sizes fit in all, so nothing is hidden by the cut.

 The mark has two channels rather than one: a leading `*` puts the marked row in
 a column of its own, and the trailing label says in words what the star means,
 because a terminal that drops colour and a reader who cannot see the glyph both
 still get the answer.

 @module
 */

//region The listing's shape

/**
 How many sizes a listing prints, counting the one a create would take, so the
 marked row and at most three alternatives are on screen at once.
 */
export const LISTED_SIZES = 4;

/**
 What follows the row of the size a create would take, in words, so the mark does
 not rest on the leading glyph alone.
 */
export const TAKEN_MARK = '  <- the one a create would take';

/**
 What stands in the first column of a row that is not the one a create would take,
 so both columns are the same width and the sizes line up.
 */
export const NOT_TAKEN_MARK = '  ';

//endregion The listing's shape
