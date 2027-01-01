/**
 Types and the error class of one mirror publish.
 
 @module
 */

//region Shapes

/**
 One `aws` invocation, as the publish would send it.
 */
export type AwsCommand = readonly string[];

/**
 Runs one `aws` invocation and answers its standard output.

 @param argv - the argument vector, whose first word is the program

 @returns the command's standard output
 */
export type AwsCommandRunner = (argv: AwsCommand,) => Promise<string>;

/**
 Everything one mirror publish needs from its command line.
 */
export type AwsPublishOptions = {
  readonly build: string;
  readonly bucket: string;
  readonly releaseAssets: string;
  /**
   Whether to upload every served file, rather than only those the bucket's own manifest does not already record.
   */
  readonly rewriteAll: boolean;
};

/**
 A publish that cannot do what it was asked: the tree is a different build, a
 release asset is absent, or a key that must exist afterwards does not.
 */
export class AwsPublishError extends Error {
  /**
   Build the failed publish was for.
   */
  readonly build: string;

  /**
   Build one publish failure.

   @internal

   @param build - build id the publish was for, named in the message

   @param message - what the publish found, naming the path or key it is about

   @param options - standard error options; `cause` chains the CLI's failure
   */
  constructor(
    build: string,
    message: string,
    options?: Readonly<ErrorOptions>,
  ) {
    super(
      `${build}: ${message}`,
      options,
    );
    this.name = 'AwsPublishError';
    this.build = build;
  }
}

//endregion Shapes
