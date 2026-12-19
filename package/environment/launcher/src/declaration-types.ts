/**
 Shared names, types and the error of the environment declarations.

 @module
 */

//region Constants

/**
 Gitignored declaration written by `chromapm install`.
 */
export const TOOL_ENVIRONMENT_RELATIVE: string = '.cache/chromapm.env.json';

/**
 Gitignored declaration written by `file-enforcer`.
 */
export const PACKAGE_BIN_DIRS_RELATIVE: string = '.cache/package-bin-dirs.json';

/**
 Committed declaration owned by this package.
 */
export const REPOSITORY_DECLARATION_RELATIVE: string =
  'package/environment/launcher/repository-declaration.json';

//endregion Constants

//region Types

/**
 Repository declaration committed with this package.
 */
export type RepositoryDeclaration = {
  /**
   Checkout-relative directories placed at the front of `PATH`.
   */
  readonly pathEntries: readonly string[];

  /**
   Root variables whose values may carry `{{root}}` or `{{home}}`.
   */
  readonly variables: Readonly<Record<string, string>>;
};

//endregion Types

//region Error

/**
 Raised when a declaration is absent, unsafe, unreadable or malformed.
 */
export class EnvironmentDeclarationError extends Error {
  /**
   Creates one declaration failure.

   @param message - message text naming the declaration concern

   @example
   ```ts
   throw new EnvironmentDeclarationError({ message: 'declaration is absent' });
   ```
   */
  public constructor({ message, }: { readonly message: string; },) {
    super(message,);
    this.name = 'EnvironmentDeclarationError';
  }
}

//endregion Error
