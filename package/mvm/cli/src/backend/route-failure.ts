/**
 The tagged failure a container route throws, so the virtual provider can move
 to the next price up without parsing a provider's words.

 @module
 */

//region Failure kinds

/**
 What kind of failure one container route's create ended with.
 */
export type ContainerRouteFailureKind =
  | 'capacity'
    | 'name-taken'
    | 'outage'
    | 'quota'
    | 'request';

/**
 A container route failure carrying the kind of refusal it was.
 */
export class ContainerRouteFailureError extends Error {
  /**
   Kind of refusal this error carries.
   */
  readonly kind: ContainerRouteFailureKind;

  /**
   @param kind - kind of refusal

   @param message - message a person reads

   @param cause - underlying error, when there was one
   */
  constructor({
    cause,
    kind,
    message,
  }: {
    readonly cause?: unknown;
    readonly kind: ContainerRouteFailureKind;
    readonly message: string;
  },) {
    super(
      message,
      cause === undefined ? undefined : { cause, },
    );
    this.name = 'ContainerRouteFailureError';
    this.kind = kind;
  }
}

/**
 Reads the failure kind one container route threw, defaulting to `request` for
 an unclassified error.

 @param error - what a container route create threw

 @returns the failure kind

 @example
 ```ts
 kindOfContainerRouteFailure(new ContainerRouteFailureError({ kind: 'capacity', message: 'full' })); // 'capacity'
 ```
 */
export function kindOfContainerRouteFailure(error: unknown,): ContainerRouteFailureKind {
  return (error instanceof ContainerRouteFailureError)
    ? error.kind
    : 'request';
}

//endregion Failure kinds
