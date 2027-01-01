/**
 Shared date result type for post history resolution.

 @module
 */

/**
 Dates derived for a single post from git history, with fallbacks.
 */
export type PostDates = {
  /**
   Author date of the oldest commit that changed the file's content.
   */
  readonly published: Date;
  /**
   Minutes east of UTC the oldest commit was authored in.
   */
  readonly publishedOffsetMinutes: number;
  /**
   Author date of the newest commit that changed the post's words and that no
   skip-list entry names.
   */
  readonly updated: Date;
  /**
   Minutes east of UTC the newest commit was authored in.
   */
  readonly updatedOffsetMinutes: number;
};
