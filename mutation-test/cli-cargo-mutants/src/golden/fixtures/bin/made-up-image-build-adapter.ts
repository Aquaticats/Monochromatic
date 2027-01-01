#!/usr/bin/env node
/**
 Made-up image build adapter for golden scenarios.

 Turns made-up memory and CPU limits into a Podman build call; it is not a copy of a product package.
 */
import { join } from 'node:path';

import {
  buildLimitArguments,
  CargoMutantsToolingError,
  parseContainerLimitOptions,
  runPodman,
} from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

/**
 Limits and the remaining image build arguments of this invocation.
 */
const {
  limits,
  rest,
} = parseContainerLimitOptions({
  options: process.argv.slice(2),
  acceptPidsLimit: false,
});

if (rest.length > 0)
  throw new CargoMutantsToolingError(`Only --memory and --cpus are accepted, got ${rest.join(' ')}.`);

/**
 Image tag of the made-up snapshot image.
 */
const imageTag = process.env.MADE_UP_IMAGE_TAG ?? 'development';

await runPodman({
  args: [
    'build',
    '--http-proxy=false',
    '--pull=never',
    ...buildLimitArguments(limits),
    '--file',
    join(
      import.meta.dirname,
      '..',
      'made-up-image.Containerfile',
    ),
    '--tag',
    `localhost/made-up-test:${imageTag}`,
    join(
      process.cwd(),
      'made-up-image-context',
    ),
  ],
  capture: false,
  allowFailure: false,
});
