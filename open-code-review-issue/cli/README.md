# @monochromatic-dev/open-code-review-issue-cli

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

Create GitHub Issues from validated OpenCodeReview structured output.
The command ingests review output only;
it never launches OpenCodeReview.

## What it does

The command reads a review file in one of the shapes under [Accepted input](#accepted-input),
creates a publication plan for the repository you name,
and prints or creates public GitHub Issues from it.
The recordings use an invented repository `https://github.com/example/review-demo`
and a labelled stand-in `gh` on `PATH`;
its `--version` answer is `gh version 2.97.0 (stand-in)` and its other answers are sample GitHub data.
The sample `review.json` holds one ordinary bug and one security finding,
and each recording shows it with `cat` before the command that reads it.

Preview the publication plan without creating anything;
the security finding's content stays out of the plan:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/preview-plan-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-plan-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-plan-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-plan-in-zsh-still-light.svg">
<img src="asset/readme/preview-plan-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: open-code-review-issue shows review.json and the stand-in GitHub CLI version, then prints a redacted publication plan that keeps the security finding content out.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/preview-plan-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-plan-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-plan-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-plan-in-bash-still-light.svg">
<img src="asset/readme/preview-plan-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: open-code-review-issue shows review.json and the stand-in GitHub CLI version, then prints a redacted publication plan that keeps the security finding content out.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/preview-plan-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-plan-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-plan-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-plan-in-fish-still-light.svg">
<img src="asset/readme/preview-plan-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: open-code-review-issue shows review.json and the stand-in GitHub CLI version, then prints a redacted publication plan that keeps the security finding content out.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/preview-plan-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-plan-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-plan-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-plan-in-pwsh-still-light.svg">
<img src="asset/readme/preview-plan-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: open-code-review-issue shows review.json and the stand-in GitHub CLI version, then prints a redacted publication plan that keeps the security finding content out.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Create the ordinary finding and withhold the security finding:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/apply-ordinary-findings-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/apply-ordinary-findings-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/apply-ordinary-findings-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/apply-ordinary-findings-in-zsh-still-light.svg">
<img src="asset/readme/apply-ordinary-findings-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: open-code-review-issue shows review.json, creates the ordinary finding as an issue through the stand-in GitHub CLI, and withholds the security finding.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/apply-ordinary-findings-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/apply-ordinary-findings-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/apply-ordinary-findings-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/apply-ordinary-findings-in-bash-still-light.svg">
<img src="asset/readme/apply-ordinary-findings-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: open-code-review-issue shows review.json, creates the ordinary finding as an issue through the stand-in GitHub CLI, and withholds the security finding.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/apply-ordinary-findings-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/apply-ordinary-findings-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/apply-ordinary-findings-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/apply-ordinary-findings-in-fish-still-light.svg">
<img src="asset/readme/apply-ordinary-findings-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: open-code-review-issue shows review.json, creates the ordinary finding as an issue through the stand-in GitHub CLI, and withholds the security finding.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/apply-ordinary-findings-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/apply-ordinary-findings-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/apply-ordinary-findings-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/apply-ordinary-findings-in-pwsh-still-light.svg">
<img src="asset/readme/apply-ordinary-findings-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: open-code-review-issue shows review.json, creates the ordinary finding as an issue through the stand-in GitHub CLI, and withholds the security finding.">
</picture>
</a>

</details>

Choose findings interactively in an invented project folder with a `node_modules` folder,
as a project has,
so the logger notice does not appear there;
ordinary and security findings are in separate pickers and a final confirmation comes before creation:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/select-findings-interactively-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/select-findings-interactively-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/select-findings-interactively-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/select-findings-interactively-in-zsh-still-light.svg">
<img src="asset/readme/select-findings-interactively-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: open-code-review-issue shows review.json, lets you confirm the ordinary finding, leave the security finding unchecked, and confirm the batch before the issue is created.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/select-findings-interactively-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/select-findings-interactively-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/select-findings-interactively-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/select-findings-interactively-in-bash-still-light.svg">
<img src="asset/readme/select-findings-interactively-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: open-code-review-issue shows review.json, lets you confirm the ordinary finding, leave the security finding unchecked, and confirm the batch before the issue is created.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/select-findings-interactively-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/select-findings-interactively-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/select-findings-interactively-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/select-findings-interactively-in-fish-still-light.svg">
<img src="asset/readme/select-findings-interactively-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: open-code-review-issue shows review.json, lets you confirm the ordinary finding, leave the security finding unchecked, and confirm the batch before the issue is created.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/open-code-review-issue/cli/asset/readme/select-findings-interactively-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/select-findings-interactively-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/select-findings-interactively-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/select-findings-interactively-in-pwsh-still-light.svg">
<img src="asset/readme/select-findings-interactively-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: open-code-review-issue shows review.json, lets you confirm the ordinary finding, leave the security finding unchecked, and confirm the batch before the issue is created.">
</picture>
</a>

</details>

## Safety model

Issue creation is explicit and create-only.
The command does not update,
reopen,
close,
or deduplicate Issues from earlier runs.
A repeated input can create duplicates.
Response header names are parsed onto a `nullRecord` from `@monochromatic-dev/null-record-core`,
so a header name such as `__proto__` stays an own property.

Security-classified findings are disclosure-gated.
An OpenCodeReview `security` category is not proof that public disclosure is safe.
Follow [`SECURITY.md`](../../../SECURITY.md) for unresolved suspected vulnerabilities.

Issue bodies retain OpenCodeReview content as active GitHub Markdown.
Headings,
HTML,
links,
mentions,
and fences can affect rendering or notifications.
Code-derived title fallbacks can expose source or secrets in Issue titles and notifications.
Review every preview before publication.

## Prerequisites

- Node.js supported by the workspace.
- GitHub CLI 2.97.0 or newer on `PATH`.
- An authenticated GitHub CLI session with access to the destination repository.
- OpenCodeReview structured JSON or JSONL produced separately.

## Accepted input

Every invocation requires exactly one positional input.
Interactive mode accepts either:

- shell-quoted complete JSON from `ocr review --format json`,
  `ocr scan --format json`,
  or `ocr session comments --json`;
- a named file containing one of those shapes or an OCR session JSONL transcript.

Non-interactive mode requires the named-file form.
Named files must be strict UTF-8 without a byte-order mark.
`-` never means standard input.
Piped,
redirected,
and TTY-pasted standard input are never ingestion sources.
Omitting the positional input is command misuse and exits with status `2` before any prompt.

## Modes

Exactly one mode is required.

### Interactive

```bash
open-code-review-issue --interactive ./review.json \
  --repo https://github.com/OWNER/NAME
```

Short form `-i` is available.
To pass generated JSON as one shell-safe positional argument:

```bash
open-code-review-issue --interactive "$(ocr review --format json)" \
  --repo https://github.com/OWNER/NAME
```

A literal JSON argument must quote the complete JSON value:

```bash
open-code-review-issue --interactive \
  '{"status":"complete","comments":[{"path":"src/a.ts","content":"Finding.","start_line":1,"end_line":1}]}' \
  --repo https://github.com/OWNER/NAME
```

Interactive mode requires TTY standard input and TTY standard output.
TTY input is used only for finding selection and explicit decisions.
It presents ordinary and security findings separately,
requires explicit disclosure decisions,
and confirms the final batch before mutation.

### Non-interactive preview

```bash
open-code-review-issue --non-interactive ./review.json \
  --repo https://github.com/OWNER/NAME
```

Preview mode performs no Issue creation and prints one exact JSON publication plan.

### Non-interactive publication

Create only when no security-gated finding exists:

```bash
open-code-review-issue --non-interactive --apply ./review.json \
  --repo https://github.com/OWNER/NAME
```

Create only non-security findings:

```bash
open-code-review-issue --non-interactive --apply --non-security-only ./review.json \
  --repo https://github.com/OWNER/NAME
```

Create all findings after asserting that every security finding is safe to disclose publicly:

```bash
open-code-review-issue --non-interactive --apply --all ./review.json \
  --repo https://github.com/OWNER/NAME
```

`--all` authorizes public disclosure.
Do not use it for an unresolved suspected vulnerability.

## Finding OCR input

Generate a named JSON file with:

```bash
ocr review --format json > review.json
ocr scan --format json > scan.json
```

Inspect saved sessions or export one session's comments with:

```bash
ocr session list --json
ocr session comments --json <session-id> > comments.json
```

OCR session transcripts are commonly persisted at:

```text
~/.opencodereview/sessions/<encoded-repo-path>/<session-id>.jsonl
```

When positional input is omitted or a named path does not exist,
the command prints these generation instructions.
It also scans that sessions root without reading transcript contents
and suggests the most recently modified JSONL path when one exists.

## Repository selection

`--repo` accepts only `https://github.com/OWNER/NAME`.
Without it,
the command infers a repository only when the working directory is exactly a Git worktree root.
A subdirectory or non-worktree directory requires `--repo`.

## Exit statuses

- `0` for success or clean pre-publication cancellation;
- `1` for validation,
  preflight,
  GitHub,
  partial-publication,
  or handled interruption failures;
- `2` for command invocation misuse;
- `130` for a forced second publication interrupt.

## Development

```bash
pants --no-pantsd export-codegen //package/open-code-review-issue/cli:buildAndTest
pants --no-pantsd export-codegen //package/open-code-review-issue/cli:lint
pants --no-pantsd export-codegen //package/open-code-review-issue/cli:lint.types
```

The integration suite invokes the built binary with disposable fixtures and a fake `gh` executable.
Live verification changes a disposable repository and requires explicit authorization.
