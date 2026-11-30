/**
 The pool's provisional window is Pi's own fallback, composed by the installed release rather than
 restated by this package.
 @module
 */

import assert from 'node:assert/strict';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { InMemoryCredentialStore, } from '@earendil-works/pi-ai';
import { ModelRuntime, } from '@earendil-works/pi-coding-agent';
import { virtualModelDefinitions, } from '../dist/final/node/index.mjs';

//region The provider this control composes

/**
 Provider id the probe's config declares, which nothing else in the check uses.
 */
const PROBE_PROVIDER = 'provisional-limits-probe';

/**
 Model id the probe declares with no window and no output limit of its own.
 */
const PROBE_MODEL = 'declares-no-limits';

//endregion The provider this control composes

/**
 Verify the window the pool advertises before a session binds is Pi's own fallback for a model that
 declares no window.

 The extension cannot read a member at that moment: Pi composes each provider's catalog while
 extensions load, and the model registry arrives only with `session_start`. So the pair it advertises
 is Pi's placeholder, and this control holds it to Pi rather than to a comment: the installed release
 composes a provider whose model declares neither limit
 (`@earendil-works/pi-coding-agent` dist/core/provider-composer.js, `modelFromJson`), and the pool's
 pair must equal what that returns.

 @param cwd - disposable verification home, where the probe's `models.json` is written

 @throws AssertionError when the pool's provisional pair differs from Pi's own fallback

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
          // The interesting part: this model declares no contextWindow and no maxTokens, which is the
          // case Pi's own fallback exists for.
          models: [{ id: PROBE_MODEL, },],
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
    .write(`PASS provisional limits: before a session binds, both virtual models advertise Pi’s own fallback for a model that declares none (${String(composed.contextWindow,)} tokens, ${String(composed.maxTokens,)} output)\n`,);
}
