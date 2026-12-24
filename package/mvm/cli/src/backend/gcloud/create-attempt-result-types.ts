/**
 Result types of one Google Cloud create attempt run.

 @module
 */

import type {
  GcloudCreateAttempt,
  GcloudProvisioningModel,
} from './create-size.ts';
import type { GcloudRegionQuotaRefusal, } from './failure.ts';
import type { GcloudAnswer, } from './runner.ts';
import type { GcloudMachine, } from './types.ts';

/**
 The machine one create attempt made, with the line naming its size and price.

 @example
 ```ts
 const made: GcloudMadeMachine = { attempt, line, machine, model: 'SPOT' };
 ```
 */
export type GcloudMadeMachine = {
  /**
   Zone and type attempt that made the machine.
   */
  readonly attempt: GcloudCreateAttempt;
  /**
   Size line the create logged and returns.
   */
  readonly line: string;
  /**
   Machine read from the create answer.
   */
  readonly machine: GcloudMachine;
  /**
   Provisioning model that accepted the request.
   */
  readonly model: GcloudProvisioningModel;
};

/**
 The outcome of one create attempt run: the machine made, or an interruption.

 @example
 ```ts
 const outcome: GcloudCreateOutcome = { interrupted: false, made };
 ```
 */
export type GcloudCreateOutcome = {
  /**
   Whether the create booted a stored dev-tools image that was refused and then
   started the plain Ubuntu family instead.
   */
  readonly fellBackFromStoredImage?: boolean;
  /**
   Whether a signal interrupted the create before a machine was made.
   */
  readonly interrupted: boolean;
  /**
   The machine made, absent when a signal interrupted the create.
   */
  readonly made?: GcloudMadeMachine;
};

/**
 Outcome of trying one priced create option.
 */
export type GcloudCreateOptionAnswer =
  | {
    readonly kind: 'interrupted';
  }
    | {
      readonly kind: 'made';
      readonly line: string;
      readonly machine: GcloudMachine;
    }
    | {
      readonly kind: 'next-option';
      /**
       Whether Google Cloud did not know the type or the zone, which is no
       lack of capacity.
       */
      readonly unknown?: boolean;
      readonly quota?: {
        /**
         Answer that refused the option.
         */
        readonly answer: GcloudAnswer;
        /**
         Provisioning model that was refused.
         */
        readonly model: GcloudProvisioningModel;
        /**
         Metric and region the refusal named.
         */
        readonly refusal: GcloudRegionQuotaRefusal;
      };
    };
