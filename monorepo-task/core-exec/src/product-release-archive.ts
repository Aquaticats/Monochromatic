/**
 Runs the `package` and `check` subcommands of a product's release archive step program.

 @module
 */

import {
  failWith,
  runStep,
} from './github-actions-step-support.ts';
import { checkReleaseArchive, } from './ide-release-check-archive.ts';
import { packageReleaseArchive, } from './ide-release-package.ts';
import type { ReleaseProduct, } from './product-release-layout.ts';

/**
 Runs one subcommand of a product's archive program. Reads the subcommand from `process.argv[2]`.

 @param product - The product released

 @param programFileName - The entry program's file name, named in the refusal of an unknown subcommand

 @throws {@link StepExitError} With status 1 for an unknown subcommand or a failed step

 @example
 ```ts
 await runProductReleaseArchive({ product: IDE_RELEASE_PRODUCT, programFileName: 'ide-release-archive.ts', });
 ```
 */
export async function runProductReleaseArchive({
  product,
  programFileName,
}: {
  readonly product: ReleaseProduct;
  readonly programFileName: string;
}): Promise<void> {
  /**
   The subcommands of this program, one per step.
   */
  const steps: Readonly<Record<string, () => Promise<void>>> = {
    package: async function packageProduct(): Promise<void> {
      await packageReleaseArchive(product,);
    },
    check: async function checkProduct(): Promise<void> {
      await checkReleaseArchive(product,);
    },
  };
  await runStep(async function productReleaseArchive(): Promise<void> {
    /**
     The subcommand the workflow passes.
     */
    const name = process.argv[2] ?? '';
    /**
     The work of that subcommand.
     */
    const work = Object.hasOwn(
      steps,
      name,
    )
      ? steps[name]
      : undefined;
    if (work === undefined) {
      failWith({
        message: `::error::${programFileName} takes one of the subcommands ${Object.keys(steps,)
          .join(', ',)}, not '${name}'. Name one in the step's run line.`,
        status: 1,
      },);
    }
    await work();
  },);
}
