/**
 One crate's test job: its matrix entry in the `test-crate` job of `.github/workflows/cargo-publish.yml`.

 @module
 */

/**
 One crate's test job, which its publish job and its release job require to have passed.
 */
export type TestLeg = {
  readonly crate: string;
  readonly version: string;
  readonly directory: string;
  /**
   The runner the test job asks GitHub for: `ubuntu-latest` or the labels of the Namespace machine with the kept
   build cache.
   */
  readonly runner: string | readonly string[];
  /**
   Whether the test job prepares the Namespace machine and its kept caches before it tests the crate.
   */
  readonly namespaceMachine: boolean;
  /**
   Name of the crate's own speed check job, empty for none; the test job runs no speed task when its own check covers
   them.
   */
  readonly speedCheck: string;
};
