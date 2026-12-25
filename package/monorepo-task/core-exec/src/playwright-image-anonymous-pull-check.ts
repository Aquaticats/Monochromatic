#!/usr/bin/env node

/**
 The "Check that anyone can pull it" step of `.github/workflows/playwright-image.yml`: asks `ghcr.io` for the manifest of
 `<IMAGE>:<TAG>` the way a person without a login (or `prepare:playwright`) would, and records the answer in the job
 summary.

 A refusal (HTTP 401, 403 or 404) fails the run: the package is private or the tag is missing, so every machine builds
 the image for itself until somebody acts, and a warning on a green run is not read. Failing undoes nothing that was
 published, and running the job again repeats only the cheap steps, because the tag is then found. Any other answer
 (`000` when nothing answered, a rate limit, a fault of the registry) says neither way, so it only warns.

 No credentials of ours are sent. Reads `IMAGE`, `TAG` and `RUNNER_TEMP` from the environment and appends to
 `GITHUB_STEP_SUMMARY`. Imports only `node:` modules and sibling files that do, because the workflow runs it before any
 dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/playwright-image-anonymous-pull-check.ts
 ```
 */

import {
  curlFlags,
  errorCodeOf,
  makeBodyFile,
  manifestAddress,
  manifestHeadersConfig,
  repositoryOf,
  request,
  tokenAddress,
  tokenOf,
} from './playwright-image-registry-requests.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The answer of a request that succeeded.
 */
const HTTP_OK = '200';

/**
 The answers with which the registry says that a person without a login cannot have what was asked for: no
 credentials, not allowed, not there.
 */
const HTTP_REFUSALS: ReadonlySet<string> = new Set([
  '401',
  '403',
  '404',
],);

/**
 What an anonymous request for the tag left.
 */
type AnonymousAnswer = {
  /**
   The HTTP status that decides, as `curl` printed it.
   */
  readonly status: string;
  /**
   What the summary and the message show: the status, with the registry's error code after it when there is one.
   */
  readonly shown: string;
  /**
   Whether the status is the one of the request for the manifest, which alone shows that the tag can be pulled.
   */
  readonly ofManifest: boolean;
};

/**
 Asks for the manifest with a bearer token, reporting what the registry answered.

 @param repository - Repository path in the registry

 @param tag - Tag to ask for

 @param bearer - The anonymous bearer token

 @param flags - Options for `curl`

 @returns The HTTP status, as `curl` printed it

 @example
 ```ts
 const answer = await askManifest({ repository, tag, bearer, flags, },);
 ```
 */
async function askManifest(
  {
    repository,
    tag,
    bearer,
    flags,
  }: {
    readonly repository: string;
    readonly tag: string;
    readonly bearer: string;
    readonly flags: readonly string[];
  },
): Promise<string> {
  say(`::add-mask::${bearer}`,);
  return (await request({
    flags,
    input: manifestHeadersConfig(bearer,),
    head: true,
    output: '/dev/null',
    address: manifestAddress({
      repository,
      tag,
    },),
  },)).httpStatus;
}

/**
 Finds what the anonymous request answers, as a person without a login would see it.

 @param repository - Repository path in the registry

 @param tag - Tag to ask for

 @returns The status of the last request made, and whether that was the request for the manifest

 @example
 ```ts
 const answer = await anonymousAnswer({ repository, tag, },);
 ```
 */
async function anonymousAnswer(
  {
    repository,
    tag,
  }: {
    readonly repository: string;
    readonly tag: string;
  },
): Promise<AnonymousAnswer> {
  /**
   Options for every request of this step; `curl` stays quiet.
   */
  const flags = curlFlags({ showError: false, },);
  /**
   File the token response is written into.
   */
  const body = await makeBodyFile();
  /**
   How the token request ended; a failure only shows in its status.
   */
  const tokenAnswer = await request({
    flags,
    head: false,
    output: body,
    address: tokenAddress(repository,),
  },);
  if (tokenAnswer.httpStatus === HTTP_OK) {
    /**
     The bearer token of the anonymous request, empty when the response has none.
     */
    const bearer = await tokenOf(body,);
    if (bearer === '')
      return {
        status: tokenAnswer.httpStatus,
        shown: tokenAnswer.httpStatus,
        ofManifest: false,
      };
    /**
     What the request for the manifest answered.
     */
    const status = await askManifest({
      repository,
      tag,
      bearer,
      flags,
    },);
    return {
      status,
      shown: status,
      ofManifest: true,
    };
  }
  /**
   What the first refused request answered: the registry's error code for a private package.
   */
  const code = await errorCodeOf(body,);
  return {
    status: tokenAnswer.httpStatus,
    shown: code === '' ? tokenAnswer.httpStatus : `${tokenAnswer.httpStatus} (${code})`,
    ofManifest: false,
  };
}

/**
 Records the anonymous answer in the job summary and fails when the registry refuses a person without a login.

 @throws {@link StepExitError} With status 1 when the answer is a refusal

 @example
 ```ts
 await checkAnonymousPull();
 ```
 */
async function checkAnonymousPull(): Promise<void> {
  /**
   The image, with its host.
   */
  const image = requiredEnvironment('IMAGE',);
  /**
   The tag to look for.
   */
  const tag = requiredEnvironment('TAG',);
  /**
   What the registry answered anonymously.
   */
  const answer = await anonymousAnswer({
    repository: repositoryOf(image,),
    tag,
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_STEP_SUMMARY',
    text: `## Playwright image\n- image: \`${image}:${tag}\`\n- anonymous pull check: HTTP ${answer.shown}\n`,
  },);
  if (answer.ofManifest && (answer.status === HTTP_OK)) {
    say(`anyone can pull ${image}:${tag}`,);
    return;
  }
  if (!HTTP_REFUSALS.has(answer.status,)) {
    say(
      `::warning title=Cannot tell whether the Playwright image is public::An anonymous request for ${image}:${tag} answered HTTP ${answer.shown}, which says neither that anyone can pull it nor that nobody can. Run the job again to ask again.`,
    );
    return;
  }
  say(
    `::error title=Playwright image is not public::An anonymous request for ${image}:${tag} answered HTTP ${answer.shown}, so nobody without a login can pull it: the package is private or the tag is missing, and prepare.playwright builds playwright.Dockerfile on every machine until that is fixed. The owner makes the package public once: open it from https://github.com/orgs/Aquaticats/packages, then Package settings, Danger Zone, Change visibility, Public. For a missing tag, run this workflow again.`,
  );
  throw new StepExitError(1,);
}

await runStep(checkAnonymousPull,);
