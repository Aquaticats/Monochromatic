/**
 Shapes one Google Cloud `run-commit` option attempt reads and returns: its
 accumulated attempt state, candidate disk state, and the outcome of trying one
 priced option.

 @module
 */

import type { GcloudAnswer, } from './runner.ts';
import type { GcloudCreateOption, } from './create-size.ts';
import type { GcloudRegionQuotaRefusal, } from './failure.ts';

//region Shapes

/**
 State accumulated across the create attempts.
 */
export type GcloudRunCommitAttemptState = {
  readonly refusals: string[];
  /**
   Whether an option was refused for a type or zone Google Cloud does not know.
   */
  unknownRefused?: boolean;
  /**
   Whether a stored dev-tools image was refused and the plain family took over.
   */
  fellBackFromStoredImage?: boolean;
  interrupted?: NodeJS.Signals;
  made?: {
    readonly line: string;
    readonly option: GcloudCreateOption;
  };
};

/**
 Candidate disk this run created, when any.
 */
export type GcloudRunCommitCandidate = {
  created: boolean;
  /**
   Whether any disk create was asked for, so a removal has something to look for.
   */
  asked: boolean;
  zone: string;
};

/**
 Outcome of trying one priced `run-commit` option.
 */
export type GcloudRunCommitOptionAnswer =
  | {
    readonly kind: 'interrupted';
  }
    | {
      readonly kind: 'made';
      readonly line: string;
    }
    | {
      readonly kind: 'next-option';
      /**
       Place that had no room for the boot disk, which every other option there
       would need too: the option's zone, or its region when the region's disk
       quota is full.
       */
      readonly noDiskRoomIn?: string;
      readonly quota?: {
        /**
         Answer that refused the option.
         */
        readonly answer: GcloudAnswer;
        /**
         Metric and region the refusal named.
         */
        readonly refusal: GcloudRegionQuotaRefusal;
      };
    };

//endregion Shapes
