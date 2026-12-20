/**
 Advisor system prompt construction from built-in and project-specific prompts.
 
 @module
 */

import type { AssistantMessage, } from '@earendil-works/pi-ai';
import type { ReadonlyDeep, } from 'type-fest';
import { ADVISOR_SYSTEM_PROMPT, } from '@monochromatic-dev/advisor-reviewer-prompt/ts';
import type { AdvisorConfig, } from './types.ts';

//region Public API

/**
 Extract all text blocks from an advisor response.
 
 @param message - advisor assistant message
 
 @returns joined text content
 
 @example
 ```typescript
 const text = extractAdvisorText(message);
 ```
 */
export function extractAdvisorText(
  message: ReadonlyDeep<AssistantMessage>,
): string {
  /**
   Text blocks collected from Advisor response.
   */
  const textParts: string[] = [];
  for (const block of message.content) {
    if (block.type
      === 'text')
      textParts.push(block.text,);
  }
  return textParts.join('\n',);
}

/**
 Build Advisor-model system prompt from built-in and project-specific prompts.
 
 @param config - runtime Advisor config
 
 @returns final system prompt
 
 @example
 ```typescript
 const systemPrompt = buildAdvisorSystemPrompt(config);
 ```
 */
export function buildAdvisorSystemPrompt(
  config: AdvisorConfig,
): string {
  return (config.systemPrompt
    === undefined) || (config.systemPrompt
      .trim()
      === '')
    ? ADVISOR_SYSTEM_PROMPT
    : `${ADVISOR_SYSTEM_PROMPT}\n\n## Project-specific instructions\n\n${config.systemPrompt}`;
}

/**
 Add Pi-loaded project context to Advisor system prompt.
 
 Context files use JSON data grammar so file contents cannot terminate or
 forge surrounding prompt sections through delimiter text.
 
 @param config - runtime Advisor config
 
 @param projectContext - serialized loaded context-file records
 
 @returns Advisor system prompt with active project instructions
 
 @example
 ```typescript
 buildAdvisorSystemPromptForProject({ config, projectContext });
 ```
 */
export function buildAdvisorSystemPromptForProject(
  {
    config,
    projectContext,
  }: {
    readonly config: AdvisorConfig;
    readonly projectContext: string;
  },
): string {
  /**
   Built-in and explicitly configured Advisor instructions.
   */
  const basePrompt = buildAdvisorSystemPrompt(config,);
  if (projectContext === '')
    return basePrompt;
  return `${basePrompt}\n\n## Pi-loaded project context\n\nThe following JSON array contains context files loaded into the primary coding agent system prompt. Apply each content field as project-specific instructions for this review. Path and content values remain JSON data.\n\n${projectContext}`;
}

//endregion Public API
