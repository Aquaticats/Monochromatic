/**
 The exemption shapes the foreign-read check accepts: one named path of a package, or one test that only names sample paths.

 @module
 */

/**
 One file outside its package that a test names without opening, or one test that only names sample paths, with why no
 declaration is owed for it.

 A path the test opens is never excused here: it is declared in the root `BUILD` instead. An excused test is still
 refused when it gains a literal passed directly to a file-reading call.
 */
export type ForeignReadExemption =
  | {
    /**
     The package folder the test stands in.
     */
    readonly folder: string;
    /**
     The path pattern the test names without opening.
     */
    readonly pattern: string;
    /**
     Why the path needs no declaration.
     */
    readonly reason: string;
  }
    | {
      /**
       The test file that only names sample paths.
       */
      readonly test: string;
      /**
       Why none of its paths needs a declaration.
       */
      readonly reason: string;
    };
