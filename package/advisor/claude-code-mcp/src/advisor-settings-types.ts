/**
 Advisor settings shape after defaults are applied.

 @module
 */

//region Types

/**
 Advisor settings after defaults are applied.
 */
export type AdvisorSettings = {
  /**
   Whether the advisor tool is enabled.
   */
  readonly enabled: boolean;
  /**
   Ordered reviewer models, each tried in turn until one answers.
   */
  readonly reviewerModels: readonly string[];
};

//endregion Types
