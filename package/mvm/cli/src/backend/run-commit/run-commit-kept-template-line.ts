/**
 The one plain line a `run-commit` prints at its start about what it starts from
 and at its end about what it kept, or why it kept nothing.

 @module
 */

import type { RunCommitPort, } from './port.ts';

//region Shapes

/**
 What one run knows about the template it saved or did not save.
 */
export type RunCommitTemplateState = {
  saved: boolean;
  noKeepReason?: string;
};

//endregion Shapes

//region Lines

/**
 The line one run prints when its machine starts: from the template an earlier
 run left, or from nothing with why none stands.

 @param port - chosen provider port

 @param templateName - worktree template name

 @param templatePresent - whether a template stood before this run

 @returns the line

 @example
 ```ts
 const line = runCommitStartLine({ port: gcloudRunCommitPort, templateName: 'wt-a', templatePresent: false });
 ```
 */
export function runCommitStartLine({
  port,
  templateName,
  templatePresent,
}: {
  readonly port: RunCommitPort;
  readonly templateName: string;
  readonly templatePresent: boolean;
},): string {
  if (templatePresent) {
    return `mvm: starts from the prepared machine kept for ${templateName} on the ${port.kind} provider; ${
      port.keptTemplateLifetimeOf?.(templateName,)
        ?? `it stays until you remove it with \`mvm --backend ${port.kind} remove-template ${templateName}\``
    }`;
  }
  return `mvm: starts from nothing on the ${port.kind} provider, because ${
    port.noKeptTemplateReason ?? 'no template for this name is kept there yet'
  }`;
}

/**
 The line one run prints when its machine is gone: what was kept for the next
 run and until when, or nothing kept and why.

 @param port - chosen provider port

 @param templateName - worktree template name

 @param templateState - whether this run saved a template and why not

 @returns the line

 @example
 ```ts
 const line = runCommitEndLine({ port: gcloudRunCommitPort, templateName: 'wt-a', templateState: { saved: true } });
 ```
 */
export function runCommitEndLine({
  port,
  templateName,
  templateState,
}: {
  readonly port: RunCommitPort;
  readonly templateName: string;
  readonly templateState: RunCommitTemplateState;
},): string {
  if (templateState.saved) {
    return `mvm: kept the template ${templateName} on the ${port.kind} provider for the next run of this name; it holds the machine as this command left it, and the next run resets the checkout to the pushed commit; ${
      port.keptTemplateLifetimeOf?.(templateName,)
        ?? `it stays until you remove it with \`mvm --backend ${port.kind} remove-template ${templateName}\``
    }`;
  }
  return `mvm: kept nothing from this run on the ${port.kind} provider, because ${templateState.noKeepReason
    ?? port.noKeptTemplateReason
    ?? 'the run ended before it could save a template'}`;
}

//endregion Lines
