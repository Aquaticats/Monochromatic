/**
 The shapes a caller reports a secret value's source with, and the text of one file it read.

 `secret-values-in-the-files-of-this-machine.ts` re-exports these at the path callers knew.

 @module
 */

import type { SecretValue, } from './secret-value-masking.ts';

//region Types

/**
 One source the values came from, and how many it gave.
 */
export type SecretValueSourceReport = {
  /**
   What the source is, named for a reader: the store's file name, Pi's file, a shell start-up file, the age identity, or the
   driver's own environment.
   */
  readonly source: string;

  /**
   How many values it gave, which is a count and never a value.
   */
  readonly count: number;
};

/**
 A source that holds values and could not be read, so a run says which of its values are not masked.
 */
export type UnreadSecretValueSource = {
  readonly source: string;

  /**
   Why it could not be read, in words that never hold a value.
   */
  readonly cause: string;
};

/**
 What reading one group of sources found.
 */
export type ValuesAndTheirSources = {
  readonly values: readonly SecretValue[];
  readonly sources: readonly SecretValueSourceReport[];
  readonly unread: readonly UnreadSecretValueSource[];
};

/**
 The text of a file, or why it is not there to read.
 */
export type TextOfAFile =
  | { readonly text: string }
    | { readonly absent: true }
    | { readonly cause: string };

//endregion Types
