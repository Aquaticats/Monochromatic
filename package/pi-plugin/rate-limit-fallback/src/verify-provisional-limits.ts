/**
 The pair the built package advertises before a session binds is what the installed Pi answers today,
 composed by that release rather than held as a copy this package wrote.
 @module
 */

import assert from 'node:assert/strict';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { InMemoryCredentialStore, } from '@earendil-works/pi-ai';
import { ModelRuntime, } from '@earendil-works/pi-coding-agent';
import {
  PI_FALLBACK_CONTEXT_WINDOW,
  PI_FALLBACK_MAX_TOKENS,
  virtualModelDefinitions,
} from '../dist/final/node/index.mjs';

//region The provider this control composes

/**
 Provider id the probe's config declares, which nothing else in the check uses.
 */
const PROBE_PROVIDER = 'provisional-limits-probe';

/**
 Model id the probe declares with no window and no output limit of its own.
 */
const PROBE_MODEL = 'declares-no-limits';

/**
 Model id of the control beside it, which declares a window and an output limit of its own.
 */
const DECLARING_MODEL = 'declares-both';

/**
 Window the control declares for itself.

 Made up: no release publishes it, and it is the input that shows this control reads a declaration
 rather than repeating one composition. Boundary: the window a provider's catalog states for a model,
 which is the field Pi replaces with its fallback when a model states none.
 */
const CONTROL_CONTEXT_WINDOW = 200_000;

/**
 Output limit the control declares for itself, made up for the same reason.
 */
const CONTROL_MAX_TOKENS = 8_000;

//endregion The provider this control composes

/**
 Verify the pair the built package advertises before a session binds is the pair the installed Pi
 answers now.

 The build step `src/generate-pi-fallback-limits.ts` writes that pair out of the installed release, and
 the bundle carries it (rule `OLR`: a limit someone else owns is read from its owner, never typed).
 This control asks the same question again, in the package's verification home, so a bundle built
 against another release than the one installed is a failure here instead of a window nobody notices:
 the installed release composes a provider whose model declares neither limit
 (`@earendil-works/pi-coding-agent` dist/core/provider-composer.js, `modelFromJson`), and both virtual
 models the built extension registers must carry what that returns.

 The control model beside it carries a pair of its own, so a release that answered the probe with one
 fixed pair for every declaration would fail here rather than make the comparison agree.

 @param cwd - disposable verification home, where the probe's `models.json` is written

 @throws AssertionError when the built pair differs from what the installed Pi answers

 @example
 ```ts
 await verifyProvisionalLimits({ cwd });
 ```
 */
export async function verifyProvisionalLimits({ cwd, }: { readonly cwd: string; },): Promise<void> {
  /**
   File Pi reads its models from, inside the disposable home this check owns.
   */
  const modelsPath = join(
    cwd,
    'provisional-limits-models.json',
  );
  await writeFile(
    modelsPath,
    `${JSON.stringify(
      {
      providers: {
        [PROBE_PROVIDER]: {
          baseUrl: 'http://127.0.0.1:0/v1',
          api: 'openai-completions',
          // The interesting part: the first model declares no contextWindow and no maxTokens, which
          // is the case Pi's own fallback exists for; the second declares a pair, which the probe
          // must report instead of repeating the fallback.
          models: [
            { id: PROBE_MODEL, },
            {
              id: DECLARING_MODEL,
              contextWindow: CONTROL_CONTEXT_WINDOW,
              maxTokens: CONTROL_MAX_TOKENS,
            },
          ],
        },
      },
      },
      null,
      2,
    )}\n`,
  );
  /**
   Registry composed from Pi's own reader, with no network and no credentials.
   */
  const probe = await ModelRuntime.create({
    credentials: new InMemoryCredentialStore(),
    modelsPath,
    refreshOnCreate: false,
    allowModelNetwork: false,
  },);
  /**
   Model Pi composed for the window-less declaration.
   */
  const composed = probe.getModel(
    PROBE_PROVIDER,
    PROBE_MODEL,
  );
  assert.ok(
    composed,
    'Pi did not compose the probe model, so this control measured nothing',
  );
  // Control: the composed model really did take Pi's fallback rather than a value the probe file set.
  assert.ok(
    composed.contextWindow > 0,
    'Pi composed no window for a model that declares none',
  );
  assert.ok(
    composed.maxTokens > 0,
    'Pi composed no output limit for a model that declares none',
  );
  /**
   Model Pi composed for the declaration that states both limits.
   */
  const declaring = probe.getModel(
    PROBE_PROVIDER,
    DECLARING_MODEL,
  );
  assert.equal(
    declaring?.contextWindow,
    CONTROL_CONTEXT_WINDOW,
    'Pi composed a window other than the one the control declared, so this control cannot report a difference',
  );
  assert.equal(
    declaring?.maxTokens,
    CONTROL_MAX_TOKENS,
    'Pi composed an output limit other than the one the control declared, so this control cannot report a difference',
  );
  assert.notEqual(
    composed.contextWindow,
    CONTROL_CONTEXT_WINDOW,
    'Pi composed one pair for both declarations, so this control cannot tell a fallback from a declaration',
  );
  assert.notEqual(
    composed.maxTokens,
    CONTROL_MAX_TOKENS,
    'Pi composed one pair for both declarations, so this control cannot tell a fallback from a declaration',
  );
  // The module the build wrote is the pair this release answers: a stale bundle fails here, and so
  // does a hand-typed number that reached the module without the step that reads Pi.
  assert.equal(
    PI_FALLBACK_CONTEXT_WINDOW,
    composed.contextWindow,
    'the built package carries a window the installed Pi does not answer',
  );
  assert.equal(
    PI_FALLBACK_MAX_TOKENS,
    composed.maxTokens,
    'the built package carries an output limit the installed Pi does not answer',
  );
  /**
   Pool definitions the built extension registers before any session binds.
   */
  const beforeABind = virtualModelDefinitions();
  assert.ok(
    beforeABind.length > 0,
    'the built extension registers no virtual model to check',
  );
  for (const definition of beforeABind) {
    assert.equal(
      definition.contextWindow,
      composed.contextWindow,
      `${definition.id} must advertise the window Pi composes for a model that declares none`,
    );
    assert.equal(
      definition.maxTokens,
      composed.maxTokens,
      `${definition.id} must advertise the output limit Pi composes for a model that declares none`,
    );
  }
  process.stdout
    .write(`PASS provisional limits: before a session binds, the built package and both virtual models advertise what the installed Pi answers for a model that declares none (${String(composed.contextWindow,)} tokens, ${String(composed.maxTokens,)} output)\n`,);
}
