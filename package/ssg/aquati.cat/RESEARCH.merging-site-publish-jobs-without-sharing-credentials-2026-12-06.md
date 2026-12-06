# Research: merging more site-publish jobs without handing a credential to code that does not need it

## Status

**Unapproved and non-final.**
Written by a Pi run on the project's virtual writer (DeepSeek) on 2026-12-06.
It changes no workflow,
action or code:
the project decides what to build after reading it.

What was done:
the four questions of the brief were researched against the sources each one is owned by,
two runs of the seven-job shape of [site-publish.yml][] and the two runs of the merged shape were measured with `gh run view <id> --json jobs`,
the workflow file was read whole,
and `zizmor` 1.33.1 was run on it.

What was checked of this file itself:
`mise run lint:monochromatic-lint -- <this file>` reports no finding,
and the file was rendered with `pandoc --from=gfm` and its links read back from the HTML,
because a Markdown file ships only after a rendered check (rule `VB7`).

What is open:
no run of the merged workflow has gone past its `build` job yet,
so the tail of the merged shape is arithmetic on the measured steps of the older shape and not a measurement of its own;
the saving of a cache entry and of a container image pull is not measured on a runner,
and both are named as unmeasured wherever they appear;
one text-fragment check could not be done the way [AGENTS.md][] rule `TXF` asks (see "Limits of this research").

Added 2026-12-06T10:26:43-05:00 by the coordinating session:
publish run 47661713872 of the merged shape has since passed every job in 4 minutes 6 seconds,
its origin wait taking 1 second and `verify`'s checkout and setup about 10 seconds
(`TODO.site-update-decisions-and-open-questions.md`,
"Faster publishes by merging jobs").
The statements in this file that no merged run has gone past `build` were true when it was written.

## What this file rests on and how I read it

The workflow.
[site-publish.yml][] at `HEAD` of this branch,
whole,
including its header comments,
which state why each job boundary is where it is,
and which record the owner's answer of 2026-12-06 ("Neither now") that keeps `release`,
`aws` and `fastly` apart.

The runs.
Four runs of this workflow,
all read on 2026-12-06 with `gh run view <id> --repo Aquaticats/Monochromatic --json jobs`,
and every duration in this file is a subtraction of two of their timestamps:

- `47653454693`,
  commit `a9be157252`,
  the seven-job shape,
  dry run off,
  whole run 233 s.
- `47658896262`,
  commit `5aefad2552`,
  the seven-job shape,
  dry run off,
  whole run 401 s,
  the run the brief names.
- `47660682514`,
  commit `47a5320abe`,
  the merged shape (one `build` job and four skipped ones),
  failed inside `build` after 101 s.
- `47661060157`,
  commit `37ce0f6507`,
  the merged shape,
  dry run,
  `build` alone at 161 s.

Each figure below is one of those answers' `completedAt` fields minus its `startedAt`.
Not one of them is a clock this run read.

The earlier measurements of the same workflow that other sessions recorded,
quoted where this file relies on them:
[the CI plan of 2026-12-06](../../../doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md),
"What separate jobs cost,
measured 2026-12-06T12:32Z",
and the repository's [CI caching policy](../../../doc/decision/ci-caching.md).
The starting session measured the inside of two steps from the log of `47658896262` and its numbers are used in "A job image that already holds the tools":
the sweep's tool install took 20.7 s,
of which `apt-get update` about 5.8 s,
the `apt-get install` of the browser's system libraries about 10 s (fetch about 5 s,
including `fonts-noto-cjk` at 61 MB),
the 198 MB Chrome download about 3 s,
and caddy and the agent-browser package about 2 s;
and the Node and pnpm setup step was Node download 1.2 s,
pnpm install 1.9 s,
filtered dependency install 3.7 s.

GitHub's documentation.
Read as pages on 2026-12-06 and quoted with a `#:~:text=` fragment on the quoted words,
and every one of those fragments was checked twice:
the words were found in the fetched page,
and again in the text `agent-browser` rendered of that page.
The page sources behind the fragments are pinned as files in [github/docs at `65078419f0c9`](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c)
wherever a line range is more precise than a fragment.

The runner's source.
[actions/runner at `59540b3eb0`](https://github.com/actions/runner/tree/59540b3eb0fc69115cf94026fb3e68786b49af02),
cited by file and line,
wherever GitHub's documentation is silent about what a step actually gets.

Two marks are used throughout:
a sentence whose source is named is a **fact**,
and a sentence whose reason is my own reading of those facts is called an **inference** where it stands,
and again in "Inferences that no source states".

## What a job boundary isolates

### A job gets a fresh machine

"If you use a GitHub-hosted runner,
each job runs in a fresh instance of a runner image specified by `runs-on`" ([workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=each%20job%20runs%20in%20a%20fresh%20instance%20of%20a%20runner%20image),
source [`data/reusables/actions/jobs/choosing-runner-github-hosted.md`](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/data/reusables/actions/jobs/choosing-runner-github-hosted.md#L5)),
and "with the exception of single-CPU runners,
each GitHub-hosted runner is a new virtual machine (VM) hosted by GitHub" ([GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners#:~:text=each%20GitHub-hosted%20runner%20is%20a%20new%20virtual%20machine)).
Two jobs of one workflow therefore share no filesystem,
no process table and no environment.
What a job writes can reach a later job only through what GitHub itself carries:
an artifact ("share that data with another job in the same workflow",
[workflow artifacts](https://docs.github.com/en/actions/concepts/workflows-and-actions/workflow-artifacts#:~:text=share%20that%20data%20with%20another%20job%20in%20the%20same%20workflow)),
a job output,
a cache,
or a service the job calls.

### A job's own permissions belong to the job

`permissions` is set for a workflow or for a job,
never for a step:
"By specifying the permission within a job definition,
you can configure a different set of permissions for the `GITHUB_TOKEN` for each job,
if required" ([workflow syntax `jobs.<job_id>.permissions`](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=configure%20a%20different%20set%20of%20permissions%20for%20the%20GITHUB_TOKEN%20for%20each%20job)).
There is no `steps[*].permissions` key in the syntax reference ([the section list of that page](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/workflows-and-actions/workflow-syntax.md#L471-L560)).
That is the first reason a credential cannot be fenced to one step:
the permission that mints it is a job's.

### `id-token: write` is an ability of every step of its job

GitHub documents the request token as an environment variable pair on the runner:
"Bearer token for the request to the OIDC provider",
beside `ACTIONS_ID_TOKEN_REQUEST_URL`,
under "Methods for requesting the OIDC token",
which begins "Custom actions can request the OIDC token using ... the following environment variables on the runner"
([OpenID Connect reference](https://docs.github.com/en/actions/reference/security/oidc#:~:text=Bearer%20token%20for%20the%20request%20to%20the%20OIDC%20provider.),
source [`content/actions/reference/security/oidc.md`](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/security/oidc.md#L592-L599)).

The runner shows when they are added,
and to what.
Every script step's environment is assembled by `ScriptHandler`,
and every script step of a job whose endpoint carries a `GenerateIdTokenUrl` gets both variables:

```csharp
// src/Runner.Worker/Handlers/ScriptHandler.cs, actions/runner at 59540b3eb0
var systemConnection = ExecutionContext.Global.Endpoints.Single(...);
if (systemConnection.Data.TryGetValue("GenerateIdTokenUrl", out var generateIdTokenUrl) && !string.IsNullOrEmpty(generateIdTokenUrl))
{
    Environment["ACTIONS_ID_TOKEN_REQUEST_URL"] = generateIdTokenUrl;
    Environment["ACTIONS_ID_TOKEN_REQUEST_TOKEN"] = systemConnection.Authorization.Parameters[EndpointAuthorizationParameters.AccessToken];
}
```

([`ScriptHandler.cs` lines 315 to 319](https://github.com/actions/runner/blob/59540b3eb0fc69115cf94026fb3e68786b49af02/src/Runner.Worker/Handlers/ScriptHandler.cs#L315-L319)),
and that dictionary is what the step's process is started with ([line 343 of the same file](https://github.com/actions/runner/blob/59540b3eb0fc69115cf94026fb3e68786b49af02/src/Runner.Worker/Handlers/ScriptHandler.cs#L343)).

So the answer to the brief's question is yes:
in a job with `id-token: write`,
every step can mint a token for that job's subject and audience,
whatever the step needs,
including a step that runs only a shell command of the repository.
The permission that page names is the job's,
and the token it mints names the job's `sub` claim.

### A step inherits the job's environment, and can write the next step's

A job's `env` map is "a map of variables that are available to all steps in the job" ([workflow syntax `jobs.<job_id>.env`](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=A%20map%20of%20variables%20that%20are%20available%20to%20all%20steps%20in%20the%20job.),
source [`workflow-syntax.md` line 561](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/workflows-and-actions/workflow-syntax.md#L560-L561)).
A step's own `env` is narrower:
it "sets variables for steps to use in the runner environment" ([`jobs.<job_id>.steps[*].env`](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=Sets%20variables%20for%20steps%20to%20use%20in%20the%20runner%20environment.),
source [`workflow-syntax.md` line 1056](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/workflows-and-actions/workflow-syntax.md#L1055-L1057)),
which is the only thing a step-level `env:` buys:
the value is absent from the other steps' own environments.

It buys nothing else,
and three documented mechanisms carry it onward:

- A step can write a variable for every later step of the job:
  "You can make an environment variable available to any subsequent steps in a workflow job by defining or updating the environment variable and writing this to the `GITHUB_ENV` environment file.
  The step that creates or updates the environment variable does not have access to the new value,
  but all subsequent steps in a job will have access" ([workflow commands](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands#:~:text=You%20can%20make%20an%20environment%20variable%20available%20to%20any%20subsequent%20steps%20in%20a%20workflow%20job),
  source [`workflow-commands.md` line 842](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/workflows-and-actions/workflow-commands.md#L842)).
- A step can put a folder on the next step's `PATH`:
  a written path is "automatically made available to all subsequent actions in the current job" ([workflow commands](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands#:~:text=automatically%20makes%20it%20available%20to%20all%20subsequent%20actions%20in%20the%20current%20job),
  source [`workflow-commands.md` line 1026](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/workflows-and-actions/workflow-commands.md#L1025-L1026)).
- The runner holds both through the job,
  not through the step:
  the `GITHUB_ENV` writer stores each pair in the job's own variable table (`context.Global.EnvironmentVariables[name] = value` at
  [`FileCommandManager.cs` line 209](https://github.com/actions/runner/blob/59540b3eb0fc69115cf94026fb3e68786b49af02/src/Runner.Worker/FileCommandManager.cs#L199-L210)),
  which is the table every later step's environment is built from.

The rest of a step's surroundings are shared by every step of the job:
the same machine,
the same operating-system user,
the checkout and `$RUNNER_TEMP`,
the Docker socket,
and any process a step leaves running,
because the runner ends a job's leftover processes once,
at job completion ("Cleaning up orphan processes" and "Terminate orphan process" at
[`JobExtension.cs` lines 893 to 930](https://github.com/actions/runner/blob/59540b3eb0fc69115cf94026fb3e68786b49af02/src/Runner.Worker/JobExtension.cs#L891-L930)),
not between steps.
GitHub's own hardening guide warns of the same reach in the opposite direction:
"The individual jobs in a workflow can interact with (and compromise) other jobs.
For example,
a job querying the environment variables used by a later job,
writing files to a shared directory that a later job processes,
or even more directly by interacting with the Docker socket and inspecting other running containers and executing commands in them"
([Secure use reference](https://docs.github.com/en/actions/reference/security/secure-use#:~:text=The%20individual%20jobs%20in%20a%20workflow%20can%20interact%20with%20(and%20compromise)%20other%20jobs.),
source [`secure-use.md` line 131](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/security/secure-use.md#L131)),
and the same page advises a job-level variable when a secret has to decide whether a step runs,
because a secret cannot be used in an `if:` directly:
"consider setting secrets as job-level environment variables,
then referencing the environment variables to conditionally run steps in the job"
([Using secrets in GitHub Actions](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets#:~:text=consider%20setting%20secrets%20as%20job-level%20environment%20variables),
source [`use-secrets.md` line 193](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets.md#L193)).
That advice widens a value's reach on purpose;
the narrower declaration is a step's `env:`,
which is where `release` names the three secrets it uses ([site-publish.yml][] lines 283 to 286).

An inference follows,
and I state it as one:
a step-level `env` secret in an otherwise honest job keeps the value out of the other steps' own environments,
which is worth having,
but it is not a boundary.
Code in a later step of that job runs as the same user on the same machine,
can append to the same `GITHUB_ENV` file,
can write the checkout the next task reads,
and can read the runner's files;
what it cannot do is read the earlier step's environment dictionary,
which ended with that step's process.
GitHub states no guarantee on this point in either direction,
which is the silence the brief asked about.

### An environment is a gate on a job

`jobs.<job_id>.environment` is set on a job,
and its secrets are scoped to it:
"These secrets are only available to workflow jobs that use the environment.
Additionally,
workflow jobs that use this environment can only access these secrets after any configured rules (for example,
required reviewers) pass" ([Managing environments for deployment](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments#:~:text=These%20secrets%20are%20only%20available%20to%20workflow%20jobs%20that%20use%20the%20environment.),
source [`manage-environments.md` line 82](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments.md#L82)).

An environment also changes what an OIDC token says:
"The subject claim includes the environment name when the job references an environment" ([OpenID Connect reference](https://docs.github.com/en/actions/reference/security/oidc#:~:text=The%20subject%20claim%20includes%20the%20environment%20name%20when%20the%20job%20references%20an%20environment.),
source [`oidc.md` line 125](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/security/oidc.md#L125-L130)).
This matters for the `release` job:
it is the only job with `environment: site-publish` ([site-publish.yml][] line 231),
so it is the only job whose OIDC subject would carry that environment,
and today it asks for no token at all.

## Prior art for separating build and publish

### PyPI trusted publishing, and the pypa publish action

PyPI's own page explains trusted publishing as a short-lived credential minted from an OIDC token,
and gives the reason:
"PyPI's normal API tokens are long-lived,
meaning that an attacker who compromises a package's release token can use it until its legitimate user",
while the minted token "is only valid for 15 minutes from time of creation" ([PyPI trusted publishers](https://docs.pypi.org/trusted-publishers/),
read 2026-12-06).

The publish action's advice to split build and publish is not a credential argument,
and saying so is the useful part of this precedent:
"It is strongly advised to separate jobs for building the OS-specific wheels from the publish job.
This allows one to (1) test exactly the same artifacts that are about to be uploaded to PyPI,
(2) prevent parallel unsynchronized jobs from publishing only part of the dists asynchronously ...,
and (3) make an atomic upload to PyPI" ([`README.md` lines 76 to 83](https://github.com/pypa/gh-action-pypi-publish/blob/291acab77c1c711c0667da4695ad2f428dcf00f3/README.md#L76-L83)).
The job boundary PyPI's users draw separates a builder from a publisher to keep the artifact set and its timing honest,
and the credential is a consequence of the split,
not its stated reason.

### npm provenance and trusted publishing

npm's trusted publishing page says an OIDC relationship replaces stored tokens:
"Trusted publishing creates a trust relationship between npm and your CI/CD provider using OIDC ... the npm CLI automatically detects OIDC environments and uses them for authentication before falling back to traditional tokens"
([npm trusted publishers](https://docs.npmjs.com/trusted-publishers),
read 2026-12-06),
and its provenance page keeps the same shape:
provenance is generated for the workflow that publishes,
so the publishing job is the one that must hold the token ([Generating provenance statements](https://docs.npmjs.com/generating-provenance-statements),
read 2026-12-06).
Neither page states a reason to split build from publish.

### SLSA, and GitHub's reusable-workflow isolation

The one external standard that states the rule this research is about is SLSA's build level three:
"Build platform implements strong controls to:
prevent runs from influencing one another,
even within the same project;
prevent secret material used to sign the provenance from being accessible to the user-defined build steps" ([SLSA v1.0 build levels](https://slsa.dev/spec/v1.0/levels),
read 2026-12-06).
Its stated benefit is the sentence that answers the owner's question:
"Greatly reduces the impact of compromised package upload credentials by requiring attacker to perform a difficult exploit of the build process".

GitHub's own translation of that idea is the reusable workflow,
and the isolation it claims is between the build and its caller:
"Reusable workflows can provide isolation between the build process and the calling workflow,
to meet SLSA v1.0 Build Level 3"
([Artifact attestations](https://docs.github.com/en/actions/concepts/security/artifact-attestations#:~:text=Reusable%20workflows%20can%20provide%20isolation%20between%20the%20build%20process%20and%20the%20calling%20workflow),
source [`artifact-attestations.md` line 20](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/concepts/security/artifact-attestations.md#L20)).
That isolation is about the build's instructions,
and not about credentials:
a called workflow is still a job of the same run,
"the `github` context is always associated with the caller workflow",
and "the called workflow is automatically granted access to `github.token` and `secrets.GITHUB_TOKEN`" ([reusing workflow configurations, line 120](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/workflows-and-actions/reusing-workflow-configurations.md#L118-L120)).
Its one open door to this workflow's secrets is that a caller must name them,
because "Secrets are not automatically passed to reusable workflows" ([Using secrets in GitHub Actions](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets#:~:text=Secrets%20are%20not%20automatically%20passed%20to%20reusable%20workflows.),
source [`use-secrets.md` line 172](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets.md#L172)).
The SLSA generator the brief names as prior art is archived:
its README is now one paragraph that recommends "GitHub artifact attestations,
a built-in solution for generating SLSA provenance on GitHub"
([slsa-github-generator `README.md`](https://github.com/slsa-framework/slsa-github-generator/blob/0e6b7f6378de8afbc8b31f7f6f820efc6d186552/README.md#L1-L14)),
so the reusable-workflow generator is not a live precedent,
and its successor is GitHub's own.

### GitHub's hardening guide

The guide's secrets section begins with the exposure model that decides this question:
"Any user with write access to your repository has read access to all secrets configured in your repository.
Therefore,
you should ensure that the credentials being used within workflows have the least privileges required" ([Secure use reference](https://docs.github.com/en/actions/reference/security/secure-use#:~:text=Any%20user%20with%20write%20access%20to%20your%20repository%20has%20read%20access%20to%20all%20secrets),
source [`secure-use.md` line 33](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/security/secure-use.md#L33)),
and it also says "You can use required reviewers to protect environment secrets.
A workflow job cannot access environment secrets until approval is granted by a reviewer"
([the same section](https://docs.github.com/en/actions/reference/security/secure-use),
source [`secure-use.md` lines 294 to 295](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/security/secure-use.md#L294-L295)),
which is the arrangement `release` uses without a reviewer,
at the owner's request of 2026-12-04 recorded in the workflow's header.
Its advice about a leaked secret in a command line is the reason this workflow passes the Fastly token in `env`:
"Command-line processes may be visible to other users (using the `ps` command)" ([Using secrets in GitHub Actions](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets#:~:text=Command-line%20processes%20may%20be%20visible%20to%20other%20users),
source [`use-secrets.md` line 197](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets.md#L197)).

### OpenSSF Scorecard's token check

"The highest score is awarded when the permissions definitions in each workflow's yaml file are set as read-only at the top level and the required write permissions are declared at the run-level",
and the reason given is that "attackers may use a compromised token with write access to,
for example,
push malicious code into the project" ([Scorecard `docs/checks.md`, Token-Permissions](https://github.com/ossf/scorecard/blob/4c48271472229429091d1e65621856a377c13982/docs/checks.md#L661-L680)).
The rule is about the shape of the file:
default closed,
open per job.
`site-publish.yml` already does this (`permissions: {}` at line 78,
then a block per job),
so the check adds nothing here beyond confirming that "per job" is the granularity the checker expects.

### zizmor's audits, and what it says about this file

`zizmor` 1.33.1 was run on 2026-12-06,
offline,
with the auditor persona:

```sh
# run in the worktree root of this branch
zizmor --offline --persona=auditor --format=plain .github/workflows/site-publish.yml
```

It exited 13.
Its findings are help and info findings except one warning,
and the warning is this question exactly:
`secrets-outside-env` at line 471,
"`FASTLY_API_TOKEN: ${{ secrets.FASTLY_API_TOKEN }}` ... secret is accessed outside of a dedicated environment".

The audit's own reasoning is the strongest prior art for the direction the project is already going:
"configuring secrets at the environment level ensures that they're only exposed to jobs that meet the environment's protection rules,
mitigating the risk of secrets being exposed to untrusted code or compromised workflows" ([zizmor `docs/audits.md`, `secrets-outside-env`](https://github.com/zizmorcore/zizmor/blob/a6491b7b3705ffa879e15440ed04d14dbcbee3e7/docs/audits.md#L1626-L1664)),
and its remediation is "secrets should be configured at the environment level,
and only the job or jobs that need a secret should use the corresponding environment" (same section).

Two of its other audits bear on the options this file weighs.
`secrets-inherit`:
"The latter should almost never be used,
as it ... violates the Principle of Least Authority and makes it impossible to determine which exact secrets a reusable workflow was executed with"
([`docs/audits.md` line 1582](https://github.com/zizmorcore/zizmor/blob/a6491b7b3705ffa879e15440ed04d14dbcbee3e7/docs/audits.md#L1582-L1600)),
which is what any reusable-workflow answer here must avoid.
`cache-poisoning`:
it "detects two common cache-poisoning primitives in GitHub Actions:
potentially compromised reads from caches,
within release workflows" and names "release workflows" as the typical sink because "they frequently contain valuable credentials"
([`docs/audits.md` line 330](https://github.com/zizmorcore/zizmor/blob/a6491b7b3705ffa879e15440ed04d14dbcbee3e7/docs/audits.md#L330-L400)).

Its other findings on this file are not defects to fix under this research,
and I list them so a later reader does not read the log as a half-done review:
`undocumented-permissions` (one) and `misfeature` for `shell: node {0}` (three) are help findings the workflow's header answers in prose,
`self-repository` (seven) is the `$.` spelling of `./.github/actions`,
and `anonymous-definition` (five) fires on each job that carries no `name:` line,
which this workflow omits by choice.

## Where the wall time of this workflow goes

### The merged shape, measured

Run `47661060157` is the only green run of the merged shape,
and it was a dry run,
so its five credential jobs were skipped and the run is one job of 161 s:

- `build`,
  161 s:
  `Set up job` 0 s,
  the whole-history checkout 43 s,
  `Set up the pinned Node` 2 s,
  the stamp 0 s,
  the LFS pull 2 s,
  `Set up node, pnpm and the task CLI` 7 s,
  `Install the tools the build and the sweep run` 37 s,
  `Build the site` 18 s,
  the manifest 1 s,
  `Upload the build` 2 s,
  `Serve the checked-in Caddy block` 0 s,
  `Sweep the build` 46 s,
  `Upload the sweep report` 0 s.

Run `47660682514` is the same shape on the commit before that one,
`47a5320abe`,
and it failed in `Write the build manifest` after 101 s;
its checkout was 46 s,
its tool install 18 s and its build step 24 s.
Those two samples put the tool install at 18 and 37 s in the merged job,
which is a wider spread than the 17 and 21 s the same install took in the `sweep` jobs of the older shape.

### The seven-job shape, measured twice

Run `47653454693`,
233 s whole:

- `version` 12 s (checkout 6 s),
  `build` 77 s (checkout 44 s,
  setup 7 s,
  tools 1 s,
  build 18 s,
  upload 3 s),
  `sweep` 72 s (checkout 3 s,
  download 1 s,
  setup 6 s,
  tools 17 s,
  sweep 41 s),
  `release` 16 s (checkout 3 s,
  node 2 s,
  download 1 s,
  release 4 s,
  upload assets 3 s),
  `wait-origin` 27 s (the wait step 25 s),
  `aws` 25 s (checkout 3 s,
  setup 5 s,
  downloads 3 s,
  OIDC 1 s,
  task 9 s),
  `fastly` 27 s (checkout 3 s,
  setup 10 s,
  download 2 s,
  task 7 s),
  `verify` 18 s (checkout 3 s,
  setup 7 s,
  five-name check 5 s).

Run `47658896262`,
401 s whole,
is the same shape on a slow morning for the origin:
its `wait-origin` wait step was 166 s,
and its `aws` task 40 s instead of 9 s.
Every other step of it is within a few seconds of the first run's.

### What each job repeats, and what the boundaries themselves cost

Per-job fixed costs,
from the same four runs:

- `Set up job` 0 to 3 s per job,
  `Complete job` 0 to 1 s.
- The gap between one job ending and the next starting:
  1 to 4 s between sequential jobs (2,
  1,
  4,
  2 s in `47653454693`;
  2,
  2,
  3,
  2 s in `47658896262`),
  and about 2 s from a job to the two that run beside each other.
- `Set up node, pnpm and the task CLI`:
  7,
  6,
  5,
  10,
  7 s in `47653454693` and 7,
  7,
  6,
  7,
  7 s in `47658896262`,
  so about 34 to 35 s of machine time across five jobs;
  its inside was measured from the log as Node 1.2 s,
  pnpm 1.9 s and the filtered dependency install 3.7 s.
- A sparse checkout:
  2 to 6 s in every job that takes one,
  which is five jobs of the older shape (15 s in `47653454693`,
  17 s in `47658896262`) and four of the merged one,
  against 43 to 53 s for the build's whole-history checkout.
- An artifact download:
  1 to 4 s.

The project's own CI plan measured the checkout side of the same workflow on an earlier run:
"`site-publish.yml` ran 8 jobs with 7 checkouts in run 47640041787,
237 s of checkout and 16 billed minutes.
Its AWS and Fastly jobs each hold their own cloud role,
a separation that keeps one credential out of the other job" ([the CI plan of 2026-12-06](../../../doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md),
"What separate jobs cost,
measured 2026-12-06T12:32Z").

The origin wait is not overhead and no merge removes it:
25 s in `47653454693` and 166 s in `47658896262`,
both measured from the moment `release` ended.
Everything after `aws` is therefore the origin's own install time in the slow run,
and job overhead in the fast one.

## Options that keep every credential where it is now

### A job image that already holds the tools

**How it works.**
`jobs.<job_id>.container` runs every step of a job in a container of a named image ([workflow syntax `jobs.<job_id>.container`](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=Use%20jobs.%3Cjob_id%3E.container%20to%20create%20a%20container%20to%20run%20any%20steps%20in%20a%20job),
source [`data/reusables/actions/jobs/section-running-jobs-in-a-container.md`](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/data/reusables/actions/jobs/section-running-jobs-in-a-container.md)).
An image carrying Node,
pnpm,
`pagefind`,
`caddy`,
`agent-browser` and the browser's system libraries would replace the two install steps in `build`,
and part of the setup step in each credential job.

**What it would save.**
The measured basis is the two steps it removes:
`Install the tools the build and the sweep run` at 18 and 37 s in the merged shape (17 and 21 s in the older `sweep` jobs,
plus 1 s in the older `build` job),
and the inside of that step measured from the log as about 16 s of `apt-get` (the update and the browser's system libraries,
whose fetch includes `fonts-noto-cjk` at 61 MB),
about 3 s of Chrome download and about 2 s of packages.
An image removes all of it,
the `apt-get` half above all,
which no cache can.
Of the 7 s setup step,
the Node download (1.2 s) and the pnpm install (1.9 s) also go,
while the 3.7 s filtered dependency install stays,
because the image cannot carry the workspace's `node_modules` for the commit being published.
So the ceiling is about 18 to 40 s in `build`,
and about 3 s in `verify`,
the only credential job whose setup is on the critical path,
since `aws` and `fastly` run beside each other.

**What it gives up.**
- A container pull per job,
  which is unmeasured here;
  the repository has already found the Playwright image insufficient for this workflow (workflow header,
  "The sweep runs on the runner itself"),
  so this would be a new image,
  built,
  published and pinned by digest.
- The tools would come from the image instead of from the per-run SHA-256 check `repo-tools-setup` does,
  unless the image build runs the same check and the image is pinned by digest;
  the caching policy's rule "Never cache a path whose bytes are shipped,
  attested,
  or published" ([CI caching policy](../../../doc/decision/ci-caching.md)) is about shipped bytes,
  and the tools are not shipped,
  but the property that each run verifies its own copy would still move from the run to the image build.
- The image becomes the thing every job trusts,
  so a defect in it reaches all five.

**Does it move a credential nearer other code?**
No,
because the container is the job's,
so each credential keeps its own job and its own VM.
A container inside a job is not a boundary between steps:
a `jobs.<job_id>.container` job runs every step in that one container,
and a step that starts its own `docker run` shares the checkout and the Docker socket with the rest.

### A cached copy of the tools between runs

**How it works.**
`actions/cache` restores a directory under a key,
and the tool install already lands in one:
`repo-tools-setup` puts archive tools in `$RUNNER_TEMP/repo-tools-bin` (`installRepositoryTools` in `package/monorepo-task/core-exec/src/repo-tools-setup.ts`)
and each npm tool under a `--prefix` inside a folder made per tool,
`mkdtemp(join(RUNNER_TEMP, 'tool-'))` (`installOneTool` in the same file,
and `repo-tools-setup-npm-installs.ts`).
A key over `hashFiles('toolchain.lock.json')` would restore them,
and `cache-hit` would skip the install,
but the folder a restored npm tool must sit in is random per run,
so a cache would have to restore into a fixed path and put that path on `PATH` itself,
in place of the two `GITHUB_PATH` entries the step writes today.
`actions/cache` is allowed by the repository's action policy (GitHub-owned,
and the policy read on 2026-12-06 allows `actions/*` with SHA pinning:
`gh api repos/Aquaticats/Monochromatic/actions/permissions/selected-actions` answered `{"github_owned_allowed":true,"patterns_allowed":["docker/*","jdx/*","actions/*","changesets/*"],"verified_allowed":true}`).

**What it would save.**
At most the download part of the step:
about 3 s of Chrome plus about 2 s of packages by the log measurement,
so roughly 5 s of the 18 to 37 s,
because the ~16 s of `apt-get` runs again on every job,
and the folder and `PATH` entries a restore would have to replace are the step's own.
Against that,
the repository's own cache policy measured a restore that cost as much as the install it replaced:
"Linux:
install 8 to 9 s without a cache;
restore 7 s plus install 8 s with one" ([CI caching policy, "pnpm store (not cached)"](../../../doc/decision/ci-caching.md)),
and it requires that "entries must pay for their restore and their share of the 10 GB cap",
with saves only from `main` (the amendment of 2026-12-06 in the same file).
A search for something to cache inside the 7 s setup step finds the same conclusion:
the step is 3.1 s of Node and pnpm plus 3.7 s of dependency install,
and the pnpm store cache that exists for exactly that install measured a loss.

**What it gives up.**
- The per-run SHA-256 verification of each tool against `toolchain.lock.json`,
  unless the restore is verified after it lands,
  which gives back most of what the restore saved.
- The cache is shared by ref,
  and GitHub says of it:
  "Any run that can read a cache restores its contents as-is,
  so you should treat restored files as untrusted input and never store secrets or other sensitive data in a cache",
  and "Poisoned caches can lead to code execution in trusted workflows" ([Dependency caching](https://docs.github.com/en/actions/concepts/workflows-and-actions/dependency-caching#:~:text=Any%20run%20that%20can%20read%20a%20cache%20restores%20its%20contents%20as-is),
  source [`dependency-caching.md` line 32](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/concepts/workflows-and-actions/dependency-caching.md#L32)),
  and `zizmor`'s `cache-poisoning` audit calls a release workflow the typical sink for that reason.

**Does it move a credential nearer other code?**
It puts bytes that a workflow run can write into a step that a credential job runs before its credential is used,
which is the poisoning path both sources name.
The other jobs of this workflow would not be writing that key,
so the practical risk is small,
but the rule this research is about is exactly "code that does not need the credential must not be able to reach it",
and a cache restored into `release`,
`aws` or `fastly` is code running beside the credential.

### Reusable workflows for the shared checkout and setup

**How it works.**
The four copies of the sparse-checkout list and the setup step move into a `workflow_call` workflow that each job calls.
A called workflow is a job,
not a step:
"Reusable workflows are called directly within a job,
and not from within a job step.
You cannot,
therefore,
use `GITHUB_ENV` to pass values to job steps in the caller workflow" (workflow-configuration reference,
[`reusing-workflow-configurations.md` line 66](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/workflows-and-actions/reusing-workflow-configurations.md#L66)),
and the caller can only pass `name`,
`uses`,
`with`,
`secrets`,
`strategy`,
`needs`,
`if`,
`concurrency` and `permissions` ([the same page, lines 68 to 90](https://github.com/github/docs/blob/65078419f0c9041fbb2540a2d561b490af7d558c/content/actions/reference/workflows-and-actions/reusing-workflow-configurations.md#L68-L90)).

**What it would save.**
Nothing in wall time.
It replaces four copies of a list with one,
and the list is already held equal by `package/ssg/aquati.cat/publish/site-publish-sparse-checkout.unit.test.ts`.

**What it gives up.**
- A fourth indirection in a workflow whose comments are the record of why each boundary sits where it does.
- `secrets: inherit` is the shortcut such a refactor tempts a caller into,
  because the secrets that used to sit on a job now have to be named at the call,
  and `zizmor`'s `secrets-inherit` audit names the shortcut as a violation of least authority ("zizmor's audits,
  and what it says about this file").

**Does it move a credential nearer other code?**
No,
if each credential keeps a job of its own,
which is what a called workflow is.
The isolation GitHub claims for a reusable workflow is between a build and its caller,
and a called workflow in this repository's own organization still receives `github.token` and whatever secrets the caller names.

### Cut a credential job's own setup

**How it works.**
Two of the four credential jobs do work they do not need:

- `release` reads nothing from the checkout:
  its one long step reads `package/ssg/aquati.cat/dist/site-build.json` from the downloaded artifact,
  runs `tar`,
  `sha256sum`,
  `gpg` and `gh`,
  and writes its notes file ([site-publish.yml][] lines 280 to 341).
  The checkout is there for `./.github/actions/task-cli-setup`,
  which is a local action and therefore needs the repository ([the action](../../../.github/actions/task-cli-setup/action.yml)).
  Replacing that with the runner's Node,
  or keeping the action but calling it without the checkout,
  would let `release` start from its artifact alone.
- `verify` runs one `task-run` task and one inline Node wait.
  The five-name check could be a `shell: node {0}` step,
  the shape the wait step and the release step already use,
  and the job would need no checkout and no dependency install.

**What it would save.**
`release`:
0 to 2 s of `Set up the pinned Node` and 3 to 6 s of checkout,
so 5 to 6 s,
and it is on the critical path of every run,
because nothing starts until the release exists.
`verify`:
2 to 3 s of checkout and 6 to 7 s of setup,
so 8 to 10 s,
but only when the origin installs faster than the mirrors write:
in `47653454693` the five-name check could have run about 10 s sooner,
and in `47658896262` it would have saved nothing,
because the origin answered 106 s after `aws` had finished.

**What it gives up.**
`release` would run on the runner's own Node instead of the pinned one,
and `verify`'s check would move from a package task,
where `publish/site-publish-workflow-task-invocations.unit.test.ts` guards its options,
into a workflow script.

**Does it move a credential nearer other code?**
No. Both changes remove work from a job;
neither adds code to a job that holds a credential.

### Run a credential's step in a container inside a merged job

**How it works.**
One job takes over two jobs' work,
and the credentialed step runs as `docker run` with the secret in `-e`,
so the other steps do not have it in their own environments.

**What it would save.**
Not established,
because the one merge it makes possible measured both ways:
`aws` took 25 s in `47653454693` (12 s of it setup,
checkout and downloads,
9 s the task) and `fastly` took 27 s in the same run (17 s of the same,
7 s the task),
and they run beside each other,
so the pair costs `max(25, 27) = 27 s`.
One job doing both pays one setup (5 to 10 s,
the two that were measured),
one checkout (3 s),
the two artifact downloads (3 s),
the job's own 4 s,
and then the two tasks one after another (9 s and 7 s),
so about 30 to 36 s:
a loss of 3 to 9 s.
In `47658896262` the same pair costs `max(60, 23) = 60 s`,
and the same sum would have been about 40 s because the AWS task alone took 40 s there:
a saving of about 20 s.
Which way it falls depends on how much the bucket upload has to send,
which `publish:aws` already shortens by skipping the files the bucket records.

**What it gives up.**
The credential's containment,
which is the whole reason the jobs are apart:
- `id-token: write` is the job's,
  so every step of the merged job can mint the token (`ScriptHandler.cs` lines 315 to 319 above).
- `aws-actions/configure-aws-credentials` does not keep the assumed role to itself:
  with its default `output-env-credentials`,
  it exports `AWS_ACCESS_KEY_ID`,
  `AWS_SECRET_ACCESS_KEY` and `AWS_SESSION_TOKEN` through `core.exportVariable`
  ([`src/helpers.ts` lines 92 to 104](https://github.com/aws-actions/configure-aws-credentials/blob/8d5ef864865e3413d35dfb24a39631c6d584c1b3/src/helpers.ts#L92-L104)),
  and `core.exportVariable` is the `GITHUB_ENV` writer the workflow-commands page documents,
  so those three values are in the environment of every later step of that job.
  A merged `aws` + `fastly` job would therefore hand the Fastly step an AWS credential,
  and the AWS step a job-level Fastly token,
  whichever order they run in.
- `docker run` inside a step shares the workspace,
  the temporary folder and the Docker socket with the rest of the job (`ContainerActionHandler.cs` mounts `_runner_file_commands`,
  `_github_workflow`,
  the home directory and the workspace,
  [lines 186 to 198](https://github.com/actions/runner/blob/59540b3eb0fc69115cf94026fb3e68786b49af02/src/Runner.Worker/Handlers/ContainerActionHandler.cs#L186-L198)),
  so the container is a process boundary and not a trust boundary.

**Does it move a credential nearer other code?**
Yes,
and this is the one option of the five that does.

### Start a credential-free job's setup earlier

**How it works.**
`verify` already does its checkout and setup before its wait,
which is why the fold of 2026-12-06 cost nothing:
in `47658896262` the wait ran 166 s while `aws` took 60 s beside it,
so the 9 s of setup that used to follow the wait now sits inside it.

**What it would save.**
Nothing beyond the fold that has happened,
unless `verify`'s setup moves out of `verify` altogether,
which is the previous option's second half.
`build` already starts first,
and no other credential-free job exists.

**What it gives up.**
Nothing.

**Does it move a credential nearer other code?**
No.

### Cut the publish task's own work

**How it works.**
`publish:aws`'s upload step took 9 s in `47653454693` and 40 s in `47658896262`,
and `publish:fastly`'s took 7 s and 6 s.
A task that uploads its files concurrently,
or in fewer requests,
would shorten the `aws` job,
which ends last before `verify` in both runs.

**What it would save.**
Unmeasured:
no record splits either 9 s or 40 s into the upload and the rest of the task,
so the ceiling is the task's own time and nothing smaller can be claimed for the workflow.

**What it gives up.**
Nothing in the workflow's shape,
and no credential moves,
but it is a change to `package/ssg/aquati.cat/publish/`,
not to a job boundary,
so it is outside the brief's question and is recorded here only because it is the largest remaining measured line on the path.

**Does it move a credential nearer other code?**
No.

## Whether any merge can keep the credentials apart

The answer is no,
and the sources say why for each pair.

### `release` with `aws`

- `aws` needs `id-token: write`,
  and that permission is the job's ([workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=configure%20a%20different%20set%20of%20permissions%20for%20the%20GITHUB_TOKEN%20for%20each%20job)),
  and the runner hands both request variables to every script step of that job ([`ScriptHandler.cs` lines 315 to 319](https://github.com/actions/runner/blob/59540b3eb0fc69115cf94026fb3e68786b49af02/src/Runner.Worker/Handlers/ScriptHandler.cs#L315-L319)).
  The release step,
  the tar,
  the `gpg` import and the `gh` call would run in a job that can mint the site role's token.
- `release` is the only job with `environment: site-publish`
  ([site-publish.yml][] line 231).
  A merged job would carry the environment,
  and the AWS role's `sub` claim would become `repo:...:environment:site-publish` instead of the ref-shaped subject its trust names today
  ([OpenID Connect reference](https://docs.github.com/en/actions/reference/security/oidc#:~:text=The%20subject%20claim%20includes%20the%20environment%20name%20when%20the%20job%20references%20an%20environment.);
  the workflow header records the trust as `repo:Aquaticats@343218767/Monochromatic@710240121:ref:refs/heads/main` with `job_workflow_ref` pinned).
  So the merge would break the role's trust unless the role's trust were widened,
  which is exactly the change the owner declined on 2026-12-06.

### `aws` with `fastly`

- One job has one `env`,
  and a job's `env` reaches every step ([workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=A%20map%20of%20variables%20that%20are%20available%20to%20all%20steps%20in%20the%20job.)).
  `FASTLY_API_TOKEN` is at job level today ([site-publish.yml][] line 471),
  so it would be in the AWS step's environment.
- In the other direction,
  the assumed role is exported for later steps through `GITHUB_ENV` ([`src/helpers.ts` lines 92 to 104](https://github.com/aws-actions/configure-aws-credentials/blob/8d5ef864865e3413d35dfb24a39631c6d584c1b3/src/helpers.ts#L92-L104)),
  which the workflow-commands page defines as the job-wide channel ([workflow commands](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands#:~:text=You%20can%20make%20an%20environment%20variable%20available%20to%20any%20subsequent%20steps%20in%20a%20workflow%20job)).
  There is no ordering of the two tasks that keeps both credentials out of the other's steps.

### `verify` with anything

`verify` holds no credential,
so the only merge that would help is one where it joins a job that finishes later than both mirrors.
`aws` cannot take it:
a job cannot wait for itself,
and `verify` needs `aws` to have finished.
`fastly` finishes before `aws` in both runs (fastly 27 s against aws 25 s in the fast one,
23 s against 60 s in the slow one),
so merging `verify` into `fastly` would check the five names before the S3 copy existed.
Merging `verify` into `release` would place the check before the mirrors,
which is the order the design's review finding M6 already rejected as a false pass.

### What the sources settle

The only mechanisms GitHub documents for keeping a credential away from code that does not need it are a job and an environment,
and both are set on a job:
a job's permissions ([workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=configure%20a%20different%20set%20of%20permissions%20for%20the%20GITHUB_TOKEN%20for%20each%20job)),
a job's environment and its rules ([Managing environments for deployment](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments#:~:text=These%20secrets%20are%20only%20available%20to%20workflow%20jobs%20that%20use%20the%20environment.)),
and a fresh machine per job ([workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=each%20job%20runs%20in%20a%20fresh%20instance%20of%20a%20runner%20image)).
A step has none of the three,
so a merge that puts two credentials in one job puts each one inside the other's reach,
by the environment channel and by the token channel,
and a merge that puts a credential beside credential-free code puts it in reach of that code.

## Inferences that no source states

- A step-level `env` secret is not readable by a later step's own environment,
  and nothing else about the job stops that later step from reaching it.
  GitHub's documentation says what a job's `env` and a step's `env` each populate and says nothing about the filesystem and process reach between two steps of one job;
  the runner source shows the cleanup of left-over processes happens at job completion.
- `release` reading nothing from the checkout was checked by reading its one long step
  ([site-publish.yml][] lines 280 to 341):
  the file it reads,
  `package/ssg/aquati.cat/dist/site-build.json`,
  is written by the build job and arrives as an artifact,
  and the programs it runs are `tar`,
  `sha256sum`,
  `gpg` and `gh`.
- The count in "The ranking,
  by wall time saved" for the image (about 18 to 40 s) adds measured steps from two different runs,
  which is arithmetic on measurements and not a measurement.
- The claim that a merge of `aws` and `fastly` would cost about 30 to 36 s in one job is the sum of their measured
  steps,
  not a run of such a job,
  and its sign differs between the two measured runs.
- `verify`'s 8 to 10 s becomes a saving only on a fast origin is arithmetic over two runs,
  one fast and one slow.

## Limits of this research

- No run of the merged workflow has gone past `build`.
  Both merged-shape runs are dry runs or failures inside `build`,
  so every sentence about the tail of the merged shape rests on the seven-job shape's measured steps.
- The saving of a container image pull,
  and of a cache restore,
  is unmeasured on a runner.
  Both numbers are named as ceilings for that reason,
  and the image's ceiling assumes a pull costs about nothing.
- The text-fragment check [AGENTS.md][] rule `TXF` asks for could not be done as a selection:
  `agent-browser` on this machine dropped the fragment before navigating,
  so `location.href` came back without it,
  on docs.github.com and on MDN alike,
  and `window.getSelection()` stayed empty even when the fragment was set from script after load.
  What was checked instead,
  for all 18 fragments,
  is that the quoted words are in the text the browser renders of that page,
  which is how [the CI plan of 2026-12-06](../../../doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md)
  checked its own.
  One page load also failed once with `net::ERR_CERT_VERIFIER_CHANGED` and answered on the second try.
- `zizmor`'s finding set is its own;
  a clean persona run would not have proved the workflow safe,
  and its loud help findings are not defects.
  The one warning was already known to the workflow's header (`fastly`'s token is not in an environment).
- Nothing here was run against AWS,
  S3,
  Fastly or the origin.
  The role's trust,
  the bucket's behaviour and the publisher's timing are taken from the workflow's comments and the design,
  not from a probe.
- The AWS role's current subject claim is quoted from the workflow header,
  not read from the role:
  no credential of this run reaches it.
- The runner source is `main` of actions/runner at `59540b3eb0`.
  The runner GitHub actually ran these jobs with is a release build,
  and its line numbers can differ;
  the behaviour quoted (the token variables,
  the `GITHUB_ENV` table,
  the end-of-job cleanup) is what a release build's own log messages name ("Terminate orphan process").

## Questions this file leaves open

- Should `release` keep a checkout it does not read,
  for the sake of one local action,
  or should that job call the pinned Node another way?
  The 5 to 6 s is measured;
  the change is the project's to choose.
- Would a container image for this workflow be built by a workflow of this repository,
  and pinned by digest in [site-publish.yml][]?
  Nothing in this research measures its pull against the 18 to 40 s it would remove.
- Should `verify`'s five-name check stay a package task,
  which the sparse-checkout control reads,
  or become a workflow script like its wait step?
  The second is worth 8 to 10 s on a fast origin and costs the control.

## The ranking, by wall time saved

Measured against the two runs of the seven-job shape and the two of the merged shape,
and stated as the ceiling each option can have on the critical path of this workflow.

1. A job image that already holds Node,
   pnpm and the three tools.
   Ceiling about 18 to 40 s in the `build` job:
   the whole of the tool install step,
   measured at 18 and 37 s,
   and whose 20.7 s was 5.8 s of `apt-get update`,
   10 s of system libraries,
   3 s of Chrome and 2 s of packages,
   plus about 3 s of Node and pnpm downloads in the setup step.
   In the credential jobs it removes about 3 s of `verify`'s setup,
   the only one of those setups on the critical path.
2. Cutting the credential jobs' own setup:
   `release` without its checkout (5 to 6 s,
   paid on every run),
   and `verify` without its checkout and `task-run` (8 to 10 s,
   only when the origin answers before the mirrors are written).
3. A cached copy of the tools between runs.
   Ceiling about 5 s of the 18 to 37 s,
   because `apt-get` runs again,
   and the repository's own pnpm-store measurement found a restore that cost as much as the install it replaced.
4. Reusable workflows for the shared checkout and setup.
   0 s,
   and one fewer copy of a list.
5. A credential's step in a container inside a merged job.
   No established saving:
   the one merge it enables lost 3 to 9 s in `47653454693` and would have saved about 20 s in `47658896262`,
   and it is the one option that puts each credential inside the other's reach.

Why each adjacent pair ranks as it does:

- **1 above 2**:
  the image removes a whole step in the job every run passes through,
  measured at 18 to 37 s plus the 3 s of the setup step;
  the two trims remove 5 to 6 s and 8 to 10 s,
  and the larger of those pays only on a morning when the origin answers within about 25 s of the release.
- **2 above 3**:
  the trims remove measured steps outright,
  with no new supply chain and no new bytes to trust;
  the cache can only touch the downloads inside a step whose larger half (`apt-get`) it cannot skip,
  and the project has already measured a cache of exactly that kind as a loss.
- **3 above 4**:
  5 s of measured work against none.
  A reusable workflow changes where a list and a setup step live,
  not how many job boundaries a run crosses,
  and a called workflow is still a job.
- **4 above 5**:
  neither has an established saving,
  and 5's only merge measured both ways,
  so its place is decided by the constraint instead:
  it hands each credential to the other job's steps,
  which this research exists to prevent.

Two candidates are deliberately not in the ranking.
Cutting `publish:aws`'s own work has no measured split,
so its ceiling cannot be stated against these steps.
Caching the pnpm store for the 7 s setup step is excluded rather than ranked,
because the repository already measured that shape as a loss ([CI caching policy](../../../doc/decision/ci-caching.md)) and the step's own 3.7 s install is
smaller than the 7 s restore the same record measured on Linux.

[site-publish.yml]: ../../../.github/workflows/site-publish.yml
[AGENTS.md]: ../../../AGENTS.md
