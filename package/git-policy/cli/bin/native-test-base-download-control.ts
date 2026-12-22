#!/usr/bin/env node
/**
 Run the control of the gate base image's download step, and report what it found.

 The control (`native-test-base/browserslist-data-download-control.py`) runs the step's own program against a name whose
 first addresses never answer a connect and a later one serves the file, against a name no address of which answers, and
 against the four answers the step names its own refusals for. It needs a network namespace of its own and a name
 resolver of its own, which a container gives it: this runner builds the control's image on the gate's base image and
 starts it with no network, so nothing of this machine's network, routes or firewall is served by it.

 The verdict is the control's own: this runner prints the control's lines and exits with its status.
 */
import { resolve, } from 'node:path';

import {
  buildLimitArguments,
  parseContainerLimitOptions,
  runLimitArguments,
} from './container-limits.ts';
import { ensureTestBase, } from '@monochromatic-dev/test-container-core/ts/native-test-base.ts';
import {
  NativeVerificationError,
  runCommand,
} from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';

/**
 Option that names an existing gate base image instead of asking for the one this host builds, which saves the pull and the
 build when a run has just made that image.
 */
const baseImageOptionName = '--base-image';

/**
 Milliseconds the control's container may run before it and everything it started are stopped: room for the three cases
 that can spend the step's own 60-second bound each, the case that reads a body over its limit, and the container's start.
 */
const controlDeadlineMilliseconds = 600_000;

/**
 Repository path of the control's Containerfile, beside the program and the control it copies.
 */
const controlContainerfilePath = resolve(
  import.meta.dirname,
  '..',
  'native-test-base',
  'control.Containerfile',
);

/**
 Build context of the control's image: the folder holding the step's program and the control.
 */
const controlContextPath = resolve(
  import.meta.dirname,
  '..',
  'native-test-base',
);

/**
 Repository of the control's image; its layers are cached by the content of the two files copied into it, so a rebuild
 after either changes copies the new one and a rebuild that changes nothing costs no layer.
 */
const controlImageTag = 'localhost/git-policy-native-test-base-control:latest';

/**
 Container limits from the `--memory`, `--cpus` and `--pids-limit` options, and the arguments left over, which hold the
 base image option.
 */
const {
  limits: containerLimits,
  rest: remaining,
} = parseContainerLimitOptions({
  options: process.argv
    .slice(2),
  acceptPidsLimit: true,
});

/**
 Index arguments left once the limit options are taken, which are the base image option and its reference and nothing
 else.
 */
const [firstRemaining, secondRemaining, ...moreRemaining] = remaining;
if ((moreRemaining.length > 0) || ((firstRemaining !== undefined) && (firstRemaining !== baseImageOptionName)))
  throw new NativeVerificationError(`Only ${baseImageOptionName} <reference>, --memory <size>, --cpus <count> and --pids-limit <count> are accepted, got ${remaining.join(' ')}.`);
if ((firstRemaining === baseImageOptionName) && ((secondRemaining === undefined) || (secondRemaining === '')))
  throw new NativeVerificationError(`${baseImageOptionName} needs an image reference.`);

/**
 The gate base image this host builds, absent when the run named one.
 */
const builtBase = firstRemaining === undefined
  ? await ensureTestBase({ limits: containerLimits, })
  : undefined;
if (builtBase !== undefined)
  console.log(`Found or built the gate base ${builtBase.tag} (${builtBase.id}) on ${builtBase.cachyosImage} (${builtBase.cachyosImageId}).`);

/**
 The gate base image the control's image starts from: the one the run named, else the one this host builds for the
 CachyOS image the resolver names, which carries the Python the step runs.
 */
const baseImage = builtBase === undefined
  ? secondRemaining ?? ''
  : builtBase.id;
if (baseImage === '')
  throw new NativeVerificationError(`${baseImageOptionName} needs an image reference.`);

await runCommand({
  command: 'podman',
  args: [
    'build',
    '--pull=never',
    '--build-arg',
    `CONTROL_BASE_IMAGE=${baseImage}`,
    ...buildLimitArguments(containerLimits),
    '--tag',
    controlImageTag,
    '--file',
    controlContainerfilePath,
    controlContextPath,
  ],
});

/**
 What the control's container answered, which is the control's own lines and its verdict.
 */
const control = await runCommand({
  command: 'podman',
  args: [
    'run',
    '--rm',
    '--init',
    '--network=none',
    ...runLimitArguments({
      limits: containerLimits,
      withPidsLimit: true,
    }),
    controlImageTag,
  ],
  capture: true,
  allowFailure: true,
  deadlineMilliseconds: controlDeadlineMilliseconds,
});

if (control.stdout
  .trim()
  !== '')
  console.log(control.stdout
    .trimEnd());
if (control.stderr
  .trim()
  !== '')
  console.error(control.stderr
    .trimEnd());
if (control.status !== 0) {
  console.error(`The control of the gate base image's download step refused what the step did (status ${String(control.status ?? 'none')}, signal ${control.signal ?? 'none'}).`);
  process.exitCode = control.status ?? 1;
}
