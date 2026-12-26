#!/usr/bin/env node

/**
 The first step of `.github/actions/release-rust-tests/action.yml`: names the crates of one released product, as the
 `packages` output the Rust tests prepare and test steps read, from the checked-out commit.

 Reads `RELEASED_PRODUCT` (an id of `product-release-products.data.ts`) and writes `packages` to `GITHUB_OUTPUT`.
 Imports only `node:` modules and sibling files that do, because the action runs it with the runner's own Node.

 @example
 ```bash
 RELEASED_PRODUCT=ide node package/monorepo-task/core-exec/src/product-release-tests-packages.ts
 ```
 */

import { commitOf, } from './ci-push-checks-git.ts';
import { runProgram, } from './ci-push-checks-program-run.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';
import { releasedProductNamed, } from './product-release-products.data.ts';
import { testedCratesOfProduct, } from './product-release-tested-crates.ts';

await runStep(async function nameTheProductsCrates(): Promise<void> {
  /**
   The product id the workflow gives this action.
   */
  const product = releasedProductNamed(requiredEnvironment('RELEASED_PRODUCT',),);
  /**
   The commit the checkout holds.
   */
  const commit = await commitOf({
    runner: runProgram,
    revision: 'HEAD',
  },);
  if (!commit.present)
    failWith({
      message: '::error::HEAD is not a commit in this checkout, so the product\'s crates cannot be read; check the checkout step before this action.',
      status: 1,
    },);
  /**
   The product's crate folders, ordered.
   */
  const { crates, } = await testedCratesOfProduct({
    product,
    commit: commit.value,
    runner: runProgram,
  },);
  /**
   The crates as one space-separated value, as the prepare and test steps read PACKAGES.
   */
  const packages = crates.join(' ',);
  say(`The ${product.title}'s crates at ${commit.value}: ${packages}`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `packages=${packages}\n`,
  },);
},);
