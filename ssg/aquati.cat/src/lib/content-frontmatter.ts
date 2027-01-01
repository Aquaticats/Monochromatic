/**
 Frontmatter schemas and diagnostics for MDX posts.
 
 @module
 */

import * as v from 'valibot';

import {
  parseFrontmatter,
  type ParsedFrontmatter,
} from './frontmatter.ts';
import type { LoadedPost, } from './content-types.ts';

//region Schema

/**
 Valibot schema for the author-written portion of MDX post frontmatter.
 
 Covers only the fields the human writes in the YAML header.
 Publication and update dates are derived from git history at build
 time rather than stored in frontmatter; see `./git-dates.ts`.
 */
export const postFileFrontmatterSchema: v.GenericSchema<{
  title: string;
  description: string;
  tags: string[];
}> = v.object({
  title: v.string(),
  description: v.string(),
  tags: v.array(v.string(),),
},);

/**
 Coerces string, number, or Date inputs into a Date instance.
 Lets the same schema validate both native `Date` objects (from freshly
 derived dates) and ISO strings (from JSON-deserialized cache entries).
 */
const coerceDateSchema = v.pipe(
  v.union([
    v.string(),
    v.number(),
    v.date(),
  ],),
  v.transform(function toDate(input,) {
    return new Date(input,);
  },),
  v.date(),
);

/**
 Valibot schema for the fully-resolved post frontmatter used downstream
 (rendering, RSS, sort keys).
 
 Combines the author-written file schema with `published`/`updated`
 dates resolved by `./git-dates.ts`. {@link coerceDateSchema} accepts
 both native `Date` objects (from freshly derived dates) and ISO
 strings (from JSON-deserialized cache entries).
 */
export const postFrontmatterSchema: v.GenericSchema<
  {
    title: string;
    description: string;
    tags: string[];
    published: string | number | Date;
    updated: string | number | Date;
    publishedOffsetMinutes: number;
    updatedOffsetMinutes: number;
  },
  {
    title: string;
    description: string;
    tags: string[];
    published: Date;
    updated: Date;
    publishedOffsetMinutes: number;
    updatedOffsetMinutes: number;
  }
  > = v.object({
    title: v.string(),
    description: v.string(),
    tags: v.array(v.string(),),
    published: coerceDateSchema,
    updated: coerceDateSchema,
    publishedOffsetMinutes: v.number(),
    updatedOffsetMinutes: v.number(),
  },);

//endregion Schema

//region Diagnostics

/**
 Names the field and the problem of one validation issue.
 
 @param issue - valibot issue to describe
 
 @returns dotted field path plus the issue message
 
 @example
 ```ts
 describeIssue({ path: [{ key: 'title' }], message: 'Invalid type' });
 // 'title: Invalid type'
 ```
 */
function describeIssue(issue: v.BaseIssue<unknown>,): string {
  /**
   Dotted field path of the issue, or a generic name for an issue at the root.
   */
  const path = (issue.path ?? [])
    .map(function keyOf(
      item: v.IssuePathItem,
      index: number,
    ) {
      return 'key' in item ? String(item.key,) : String(index,);
    },)
    .join('.',);
  return `${path === '' ? 'frontmatter' : path}: ${issue.message}`;
}

/**
 Describes a frontmatter failure with the MDX file it came from.
 
 @param detail - what went wrong, in the failing library's own words
 
 @param filePath - MDX file the frontmatter came from
 
 @returns diagnostic naming the file and what to change
 */
function frontmatterMessage(
  {
    detail,
    filePath,
  }: {
    readonly detail: string;
    readonly filePath: string;
  },
): string {
  return `Frontmatter of ${filePath} could not be read: ${detail}. Fix that file's frontmatter block; git history remains the source of truth for rendered dates.`;
}

/**
 Builds an error that names the MDX file a frontmatter failure came from.
 
 A bare valibot or YAML error names only a field or a YAML line, which leaves
 the operator bisecting the content directory by hand.
 
 @param error - failure raised by the YAML parser or the frontmatter schema
 
 @param filePath - MDX file the frontmatter came from
 
 @returns error naming the file, the field, and the underlying cause
 
 @example
 ```ts
 throw frontmatterError({ error, filePath: 'src/content/en/post.mdx' });
 ```
 */
function frontmatterError(
  {
    error,
    filePath,
  }: {
    readonly error: unknown;
    readonly filePath: string;
  },
): Error {
  if (v.isValiError(error,)) {
    return new Error(
      frontmatterMessage({
        detail: error.issues
          .map(describeIssue,)
          .join('; ',),
        filePath,
      },),
      { cause: error, },
    );
  }

  if (Error.isError(error,)) {
    return new Error(
      frontmatterMessage({
        detail: error.message,
        filePath,
      },),
      { cause: error, },
    );
  }

  return new Error(
    frontmatterMessage({
      detail: 'an unrecognized value was thrown',
      filePath,
    },),
    { cause: error, },
  );
}

/**
 Parses frontmatter, naming the file when the YAML is unparsable.
 
 @param raw - full file content including frontmatter
 
 @param filePath - MDX file the content came from
 
 @returns parsed YAML data and remaining body
 
 @throws when the YAML block cannot be parsed

 @example
 ```ts
 parseFrontmatterForFile({ raw: '---\ntitle: Hello\n---\nbody', filePath: 'post.mdx', });
 ```
 */
export function parseFrontmatterForFile(
  {
    raw,
    filePath,
  }: {
    readonly raw: string;
    readonly filePath: string;
  },
): ParsedFrontmatter {
  try {
    return parseFrontmatter(raw,);
  }
  catch (error) {
    throw frontmatterError({
      error,
      filePath,
    },);
  }
}

/**
 Validates author-written frontmatter, naming the file when a field is wrong.
 
 @param rawData - parsed YAML frontmatter record
 
 @param filePath - MDX file the frontmatter came from
 
 @returns validated author-written frontmatter
 
 @throws when a required field is missing or mistyped

 @example
 ```ts
 validateFrontmatter({
   rawData: { title: 'Hello', description: 'A post', tags: ['note'], },
   filePath: 'post.mdx',
 });
 ```
 */
export function validateFrontmatter(
  {
    rawData,
    filePath,
  }: {
    readonly rawData: Readonly<Record<string, unknown>>;
    readonly filePath: string;
  },
): LoadedPost['fileData'] {
  try {
    return v.parse(
      postFileFrontmatterSchema,
      rawData,
    );
  }
  catch (error) {
    throw frontmatterError({
      error,
      filePath,
    },);
  }
}

//endregion Diagnostics
