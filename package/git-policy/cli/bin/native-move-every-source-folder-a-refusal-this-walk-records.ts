/**
 One answer to a caught value: the refusal this command records, or the news that the value is no refusal of its own.

 The every-folder walk catches the data's and the move's refusals, prints the sentence one gave and stops at the folder
 it names. Every other thrown value belongs to a caller further up, so it is thrown again whole.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { PlacementDataError, } from './native-source-folder-placement.ts';
import { SourceFolderMoveRefusalError, } from './native-source-folder-move.ts';

/**
 One caught value read for the refusal this command records.
 */
export type TheCaughtRefusal =
  | {
    /**
     The sentence the refusal gave, which the stop and the summary print.
     */
    readonly kind: 'refused';
    readonly message: string;
  }
    | {
    /**
     The value is no refusal of this command, so the walk throws it again.
     */
      readonly kind: 'not-a-refusal';
    };

/**
 Reads one caught value as the refusal this command records, or as a value it throws again.

 @param error - the caught value

 @returns the sentence a refusal gave, or the news that this command records none

 @example
 ```ts
 const refusal = refusalOf({ error });
 if (refusal.kind === 'not-a-refusal') throw error;
 console.error(refusal.message);
 ```
 */
export function refusalOf({ error, }: {
  readonly error: unknown;
},): TheCaughtRefusal {
  if ((error instanceof SourceFolderMoveRefusalError) || (error instanceof PlacementDataError)) {
    return {
      kind: 'refused',
      message: error.message,
    };
  }
  return { kind: 'not-a-refusal', };
}
