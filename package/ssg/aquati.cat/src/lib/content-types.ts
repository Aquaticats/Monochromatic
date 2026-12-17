/**
 Frontmatter and loaded-post types for MDX content.
 
 @module
 */

import type { Locale, } from '../i18n/index.ts';

import type { AuthoredDateFields, } from './frontmatter-dates.ts';

//region Types

/**
 Fully-resolved frontmatter as carried by `Post.data`.
 */
export type PostFrontmatter = {
  readonly title: string;
  readonly description: string;
  readonly tags: readonly string[];
  readonly published: Date;
  readonly updated: Date;
  /**
   Minutes east of UTC the publication commit was authored in.
   */
  readonly publishedOffsetMinutes: number;
  /**
   Minutes east of UTC the update commit was authored in.
   */
  readonly updatedOffsetMinutes: number;
};

/**
 Post loaded from disk with author-written frontmatter validated,
 but `published`/`updated` not yet resolved.
 
 Returned by {@link loadContent}. Downstream consumers receive fully-resolved
 {@link Post} objects built by {@link attachDates} after git dates are derived.
 */
export type LoadedPost = {
  /**
   Two-letter language code derived from parent directory name, validated against known locales.
   */
  readonly lang: Locale;
  /**
   Post slug derived from filename without extension.
   */
  readonly name: string;
  /**
   Validated author-written frontmatter (title, description, tags).
   */
  readonly fileData: {
    readonly title: string;
    readonly description: string;
    readonly tags: readonly string[];
  };
  /**
   Optional human-authored date fields retained only for divergence warnings.
   */
  readonly authoredDates: AuthoredDateFields;
  /**
   Raw MDX body content (frontmatter stripped).
   */
  readonly body: string;
  /**
   Absolute path to the source MDX file.
   */
  readonly filePath: string;
  /**
   SHA-256 hex digest of the raw file contents, computed during loading.
   */
  readonly contentHash: string;
};

/**
 Blog post with fully-resolved frontmatter (author-written + git-derived dates).
 */
export type Post = {
  /**
   Two-letter language code derived from parent directory name, validated against known locales.
   */
  readonly lang: Locale;
  /**
   Post slug derived from filename without extension.
   */
  readonly name: string;
  /**
   Fully-resolved frontmatter data.
   */
  readonly data: PostFrontmatter;
  /**
   Raw MDX body content (frontmatter stripped).
   */
  readonly body: string;
  /**
   Absolute path to the source MDX file.
   */
  readonly filePath: string;
  /**
   SHA-256 hex digest of the raw file contents, computed during loading.
   */
  readonly contentHash: string;
};

//endregion Types
