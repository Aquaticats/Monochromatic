# Rate limit fallback for Pi

`@monochromatic-dev/pi-plugin-rate-limit-fallback` adds the keyless `rate-limit-fallback` provider to Pi.
Its `writer` and `reviewer` models are Pi native virtual models:
a router for each resolves the pool model from Pi's
catalog on every request and sends that request to the package's pool provider.
Select one with `--provider=rate-limit-fallback --model=writer` or `--provider=rate-limit-fallback --model=reviewer`.

The provider also lists two internal physical models,
`writer-pool` and `reviewer-pool`,
which the routers dispatch through.
They exist because a virtual model must route to a physical model with credentials,
and Pi refuses a virtual model whose id a physical model of the same provider already holds.
Selecting either pool model directly bypasses the router;
the difference it makes is described under "What the route gives Pi".

The extension registers its catalog immediately and takes the live model registry from `session_start`.
It does not install itself or change your settings.

## What an install needs

Pi loads this package the way `~/.pi/agent/settings.json` lists it:
a directory under `packages`,
whose `package.json` names the built entry under `pi.extensions` (`./dist/final/node/index.mjs`).
A checkout that is not built loads nothing.
Add the package directory to `packages`,
or name it for one run with `-e <package directory>`.

The sessions the pool dispatches to are physical models of other providers,
so those providers' extensions must load too,
as the settings package list does
for the members this package asks.
A session started with `--no-extensions` loads neither this package nor the member providers;
it must name every extension it needs explicitly,
and a session with no member registered can answer nothing (see "When no member answers").

Do not select `rate-limit-fallback/writer-pool` or `rate-limit-fallback/reviewer-pool` directly:
that is the pool without the router,
and it loses Pi's context-overflow recovery.

From lines 41497 to 41502 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

Installed into `~/.pi/agent/settings.json` on "Install now":
the package path was appended to `packages` (the file
before the change is kept in `~/temp/agent/zfs-route-open-choices-asked-2026-11-19/`),
(scratch,
deleted on 2026-11-27;
not kept),
the package was built in the main checkout (`dist/` was missing,
so Pi had loaded nothing),
and `pi --list-models rate-limit-fallback` then listed `writer` and `reviewer` (128K window,
16.4K output before a session binds).
Pi loads the built `dist/`,
so each later change in `main` needs `pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:build` again.
The README's precondition,
a live check of the quota read's deadline,
is still open.

That last sentence is met as of 2026-11-26.
The check read every pool member's live quota endpoint under the shipped two-second deadline,
from a started Pi session's own registry,
and a control arm showed the deadline abandoning a transport that never answers.
Every live read returned evidence and none came near the bound:
the highest took 330 ms of the 2,000 ms allowed.
It is shipped as `pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:verify.quota-deadline`,
which fails unless the record shows every member's answer inside the deadline and the control abandoned at it.
[`doc/quota-read-latency.md`](doc/quota-read-latency.md) records the method,
the figures and what the check leaves undecided,
with its raw lines in `doc/quota-read-latency-records/live-check-2026-11-26.jsonl`.

## Order and refusal policy

Both pools ask one list of members,
`WRITER_AND_REVIEWER_MODELS` in
[`package/pi-shared/model-pool/src/models-the-pi-pools-run.ts`](../../pi-shared/model-pool/src/models-the-pi-pools-run.ts),
using its order as their configured fallback order and asking members by their allowance loss time
when the quota reads answer,
with Ember last.
That file is the one record of which model each pool runs,
and the subagent driver reads it too,
so this page names no id.

The owner set the reviewer's order,
and on 2026-11-27 typed "Change writer's list to match the reviewer's list."
(`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
"The writer's members become the reviewer's").
One list carries both pools' order,
so a match with the reviewer's cannot drift apart from it.
`src/writer-order.unit.test.ts` fails if the built router asks anything but that record,
if either pool stops asking it,
or if the provider named `deepseek` comes back to either pool.

The owner answered "Spend what expires first (Recommended)" on 2026-12-19
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
"What a run costs,
and Neuralwatt's free daily energy first"):
the router reads each plan's quota API
and asks first the member whose unused allowance is lost soonest,
then the rest in today's order.
The reads happen at dispatch for NeuralWatt's daily free energy (`GET /v1/quota`),
Synthetic's regenerating credits (`GET /v2/quotas`),
and OpenCode Go's monthly usage (`GET /inference/go/v1/usage`),
at most once per `ALLOWANCE_QUOTA_REFRESH_MS` (30 seconds,
matching the quota endpoint's documented freshness bound);
NeuralWatt's free energy is known only while its daily amount remains
and its covered `model_labels` name the member's model,
Synthetic's next regeneration tick is lost while `percentRemaining + nextRegenPercent >= 100` at `nextRegenAt`,
which is 98% or more at its tick of 2%,
and OpenCode Go's unused monthly allowance is lost at `usage.monthly.resetsAt` while `percent < 100`.
Qwen's Token Plan has no documented machine-readable account quota endpoint,
so Qwen keeps its place in today's order.
A quota read that fails logs a warning and leaves that member without a loss time,
so it keeps its place in the configured today's order;
an unavailable or malformed reading is never treated as an allowance loss.

Ember is last in that record,
through OpenRouter and then through Vercel AI Gateway,
asked after every other member refuses whatever the refusal was.
The expiry order above never moves Ember:
it stays last whatever order the other members take.
Its routes and window are the pool list's,
and the owner's correction of 2026-12-19 is recorded with them
([`package/pi-shared/model-pool`](../../../package/pi-shared/model-pool/README.md#monochromatic-devpi-shared-model-pool)).

NeuralWatt's member runs the `flex-10` tier of its flex lane since 2026-12-15,
and its standard lane is no member since that day.
The owner wrote:
"Change Neuralwatt's flex to flex 10,
closing the standard Neuralwatt pool."
(the same record,
"Synthetic's member is its 1214 checkpoint,
and Neuralwatt's flex pool is flex-10").
No NeuralWatt listing names the tier's id,
so `package/pi-plugin/neuralwatt` adds it to Pi's catalog,
and a session without that plugin skips the member as unregistered.
NeuralWatt's rate-limit endpoint refuses the id too,
so a refusal's quota read asks about the plain flex lane (`src/quota-endpoints.ts`).

No request is sent to the provider named `deepseek`.
An unregistered member is skipped.
A member whose own window cannot hold the request is passed over for that request alone,
and the next member that can hold it is asked instead.
A registered member's authentication error is not skipped.

A terminal HTTP 429 **before any text,
thinking,
or tool output** moves the request on using the same transcript.
A bare stream `start` is held back
until the attempt commits or successfully finishes.
Once a content event has been exposed,
or a terminal message already contains content,
the plugin returns that member's error instead of replacing its partial answer or mixing events.
Cancellation,
bad inputs,
and other errors that are neither a 429,
a transient provider status,
nor a failure to reach the member do not trigger fallback.
When an adapter does not expose a response status,
the pool reads it from the adapter's own wording:
the Responses adapter's `<provider> API error (429): …` label,
which spells the label `OpenAI` only for the provider named `openai`,
or the Completions adapter's `429: …`.
Recorded provider refusals also appear in a quoted form,
`429 "…"`,
which the same leading-status reading accepts;
a number that merely starts with `429`,
such as `4290 tokens`,
is not a refusal.

The same pre-output rule moves the request to the next member for HTTP 503,
for 529,
which Openference answers when no provider of a model has capacity,
and for Cloudflare's origin statuses 520 to 526.
The owner decided the 503 and Cloudflare moves on 2026-11-19 ("Move on (Recommended)").
NeuralWatt documents 503 as fleet capacity that a retry may clear,
and Cloudflare documents 520 to 526 as its own origin failures.
Those statuses are read the same way as a 429:
from the response the adapter exposed when it exposed one,
and otherwise from the status the refusal text opens with.
Cloudflare's 522 page heads itself "connection timed out",
and Pi's own retry classifier matches `timed out`,
so the pool consumes that refusal before Pi sees it whenever another member answers.
When every member refuses transiently,
the pool returns the last refusal unchanged,
as described under "When no member answers",
and Pi's own retry may then apply to it.

A transient refusal's `Retry-After`,
when a response carries one,
holds that member for the time it names.
A status that arrives after output was exposed ends the request at that member,
like a 429:
a status is the member's answer about the request,
and the status-less frame a member sends for its own inference backend is the one after-output failure
worded for Pi's retry instead
("Which failures are the member's own and which are the request's").

A request that finds every member able to hold it inside a window a provider named asks nobody,
so it has no refusal of its own to hand back.
Pi repeats a failure only when its own classifier reads it as transient,
which `isRetryableAssistantError` decides in `@earendil-works/pi-ai` `dist/utils/retry.js`,
and none of a hold's wording matches its patterns.
So the pool does not raise one over that state:
it waits for the window that ends first and then asks that member,
and it says so in one line with the member it waits for and how far off its window was.
The wait is Pi's own,
`sleep` from `@earendil-works/pi-ai/utils/sleep`,
so the request's cancellation ends the wait it is in at once.
Its length is not a number of this package:
it is the window the provider named.

What bounds the waiting is the time Pi's own retry would have spent on the same request,
read from Pi's effective settings each time a wait is decided:
`retry.maxRetries` tries of up to `retry.maxAgentDelayMs` each.
Those values are the ones `retryDelayMs` holds one delay under
(`@earendil-works/pi-ai` `dist/utils/retry.js`),
defaulting to `DEFAULT_MAX_AGENT_RETRY_DELAY_MS`,
which Pi exports,
and to the count Pi's own settings manager resolves from its defaults,
`SettingsManager.inMemory().getRetrySettings()` from `@earendil-works/pi-coding-agent`,
read at run time when the host's settings name no count of tries,
so no number of this package stands in for it.
A host that turns retry down shortens the pool's waiting with it,
and a request whose host names no retries waits for nothing.
One request may take one wait for each try Pi's retry makes,
and those waits may spend that many delays together:
it waits again for a window renewed while it waited,
and the waits never last longer than Pi would have lasted.
A member whose window ends later is not waited for in the same wait;
the window that ends first is measured again once it has ended.
When no wait can be afforded any more,
because the count of them is spent,
the window that ends first outlasts the time they left,
or that window has already ended,
the request ends with the failure described under "When no member answers",
which names every member and the time this request spent waiting in all,
unless a refusal it met named no window:
that refusal is handed back as it arrived,
so Pi's own retry keeps seeing the status that caused it.

The failure is raised only when no member can be asked any more.
A round reads each member's state twice:
the pass that asks them,
and the pass that reports it without asking anyone.
A window can end between those two passes,
and the member it held is then free while the second pass names the others as held.
On 2026-12-04 three runs ended that way,
one millisecond after the window a request had just waited for had ended,
so a member the second pass finds outside a window sends the request back to the head to ask it.
A refusal the request met is likewise handed back whenever a member is free now,
which covers the member that refused without naming a time and is therefore free by its own answer,
not only the request that has spent no wait yet.
Only a window this round watched end sends the request back,
so one finding cannot send it back twice.

Pi's own waiting and the pool's are the same budget spent two ways:
a refusal that names no window is handed back as it arrived,
so Pi's retry sees the status that caused it,
while a window the provider named is waited out here,
where the request keeps its place in the pool's order.

A member's server error before any output moves the request on the same way,
and the member that answered it is then asked last for a while.
The statuses are HTTP 500,
502 and 504:
the plain internal server error and the two gateway failures,
each saying that the provider itself could not serve this request,
which a repeat at another member may clear.
NeuralWatt's retry example names "500/502" a "transient server error",
in "Handling Rate Limits" of [its rate-limit guide][nw-rates],
Alibaba Cloud's error table answers a 500 `InternalError` and a 504 with "Please try again later"
([its error table][qwen-errors]),
and Pi's own retry classifier repeats every one of them at the same member,
in its status list `429|500|502|503|504|520|524|525`
(`@earendil-works/pi-ai` `dist/utils/retry.js`).
That list is why the move belongs to the pool:
a 500 the pool returns ends the request at that member,
Pi's own retry then makes a new request,
the pool starts at its head,
and a head that keeps answering 500 is asked again until Pi's attempts run out.
Three rounds ended that way on 2026-11-30,
with 101,
144 and 159 entries of one member's recorded 500
(`doc/troubleshooting/pi-virtual-writer-a-members-server-error-before-output-ended-three-rounds.md`).

A member that answers it could not complete the request at all counts as the same kind of failure,
and the sentence is the whole of what it says:
`"Completion request failed. Please try again."`.
No status is in it,
so nothing Pi's own retry classifier reads is in it either,
and Pi ended five rounds of 2026-11-30 on it instead of repeating them
(`doc/troubleshooting/pi-virtual-writer-a-members-completion-failure-ended-five-rounds.md`,
which records the wire shape the installed adapter gives it).
Before any output the request moves on with the same transcript,
as after a server error,
and the member is held for a minute.
Once output was exposed the pool does not hand the request on:
Pi pushes one assistant message per stream `start` and replaces it on every content event after that
(`@earendil-works/pi-agent-core` `dist/agent-loop.js`,
`streamAssistantResponse`),
so a second member's events would leave the part-written answer in the transcript beside them.
What it does instead is end the request at that member in a wording Pi's own retry repeats,
`its stream was interrupted`,
which the adapter's own report of a mid-stream failure is.
Pi then appends a context edit that leaves that attempt out of the next request
(`@earendil-works/pi-coding-agent` `dist/core/agent-session.js`,
`prepareRetry` calling `_omitRecoveryAttempt`),
waits its own backoff,
and asks the request again;
the hold makes that request start at the member after the one that failed.
What that gives up is the part of the answer the reader already saw,
Pi's retry budget (three attempts and a two-second first delay by Pi's defaults,
`dist/core/settings-defaults.js`),
and the run itself when that budget is spent or retry is turned off,
which then ends on the pool's own wording naming the member and what it answered.
A request every asked member answered that way ends in one failure naming each member and its answer,
because a member's own sentence gives nobody anything to act on.

A member that answers that its own inference backend failed is the same kind of failure,
read by the provider's own words:
`"Error from inference backend: engine-core error: engine core reported fatal failure"`.
No status is in that frame,
so nothing Pi's own retry classifier reads is in it either,
and two writer runs ended on it on 2026-12-03,
after 38 and 328 output tokens of answer had been written
(`doc/captures.md`,
"A member's own backend failure,
quoted form").
`Error from inference backend:` is the provider's declaration that its serving failed rather than the request:
the 500 of 2026-11-30 opens with the same words behind a status,
and a frame that opens with a status is read by that status,
never by these words.
The reading is `BACKEND_FAILURE_WORDINGS` in `src/rate-limit-evidence.ts`,
applied by `isBackendFailure` only when no refusal status was exposed
and no status opens the text,
so a 400,
a 401,
a 403,
a 404,
a 413,
a 422,
a refusal for size and the recorded 500 each keep the rule they had.
Before any output the request moves on with the same transcript,
as after a server error,
and the member is held for a minute.
Once output was exposed the pool does not hand the request on,
for the reason the completion sentence does not,
and ends the request at that member in the same wording Pi's own retry repeats,
`its stream was interrupted`,
with the member's own sentence kept after it,
as `completionFailureAfterOutput` keeps it
(`src/completion-failure-message.ts`);
the hold makes the repeated request start at the member after the one that failed.
A request every asked member answered that way ends in one failure naming each member and its answer,
as a request every member answered with the completion sentence does.

A member's answer that its quota or balance is spent moves the request on the same way,
and the member is not asked again for a while.
The reading is HTTP 402 alone:
HTTP's own name for a request the account behind it cannot pay for,
read from the response the adapter exposed and otherwise from the status the answer opens with,
exactly as a 429 and a server error are read.
Two rounds ended on it on 2026-12-01,
each with `endReason` `model-error` and this `modelError`,
after the member had answered nothing at all:
`402 "Insufficient quota and token balance: consider upgrading your subscription on https://synthetic.new/billing"`.
The answer and the body measured to compose it are in `doc/captures.md`,
under the capture of the spent-balance answer.
The pool read the status as no refusal it knew,
so its last branch handed the answer up and the run ended,
although the other members could still serve requests;
one of the two rounds had a rented machine standing.
The request goes on with the same transcript,
and the member is passed over for the time its answer names when it names one,
which is a `Retry-After` the adapter exposed,
and otherwise for a minute:
the hold of "Changing limits" for a failure that names no time,
which the recorded answer needed,
since its body names a billing page and no reset.
The member is then stopped rather than asked last,
because a spent balance is a state of the account that no request can wait out,
so a request that finds every member spent or held ends in one failure naming each member,
what it answered and when it will be asked again,
as a request that finds every member held already ends.
A status a provider documents as the request's own fault is still not one of these:
a 400,
a 401,
a 403,
a 404,
a 413 and a 422 are the member's answer,
so the request ends there and nothing is asked again.
The owner's words of 2026-11-29 cover the case that is not:
"What model error?
Shouldn't the virtual model deal with it automatically?"
([the answer record][owner-2026-11-29],
"Context limits are never typed as a number").
The coordinating session of that round read those words,
with the choice of 2026-11-19 that covers 503,
as this rule,
picked it on 2026-11-30 and recorded the pick in the round's handover;
nobody was asked again.
The pick stays open to the owner's veto,
and an owner's no puts a 500 back among the statuses that end a request at the member that answered it.

A member's refusal for the size of the request follows the same pre-output rule,
and the member's own number becomes a size it is not asked again:
"What the router knows of a request's size",
"A refusal for the size of the request".

The same rule covers a request that never reached the member at all:
a connect timeout,
a refused or reset connection,
and a name the resolver could not answer.
None of those carries an HTTP status,
so the pool reads the failure from the text Pi's own adapters compose.
Pi names the deepest cause of a failed fetch and appends a code the message
does not already spell (`@earendil-works/pi-ai` `dist/utils/error-body.js`,
`withCauseDetail`),
so a refused connection reads `Connection error.: connect ECONNREFUSED 127.0.0.1:443`,
a reset that arrives after a successful header reads `terminated: other side closed (UND_ERR_SOCKET)`,
and the live failure of 2026-11-26 read
`Request timed out.: Connect Timeout Error (attempted address: <host>:443, timeout: 10000ms) (UND_ERR_CONNECT_TIMEOUT)`.
The pool counts exactly these six codes,
the undici and Node ones for those failures:
`UND_ERR_CONNECT_TIMEOUT`,
`ECONNREFUSED`,
`ECONNRESET`,
`UND_ERR_SOCKET`,
`ENOTFOUND`,
and `EAI_AGAIN`.
Each is read as a token of its own,
so a request id or a byte count that merely contains one is no transport failure,
and a member that answered with an HTTP refusal is never one of these:
the status it answered with decides what that refusal is,
whatever its body names.
A move is logged with the member,
the code and the hold,
worded apart from a rate-limit move.
The member is then held for a minute,
and "Changing limits" says why.
A transport failure that arrives after output was exposed ends the request at that member,
like a 429,
for the reason a status does:
the code is what says the member could not be reached,
and that is not its own backend failing.
When every member is unreachable,
the last refusal is returned unchanged,
and while every member is held that way the pool asks them anyway rather than refusing a request none of them answered,
so Pi's own retry can ride the outage out.

A policy stop follows the same exposure rule.
Before any output,
a stop moves the request to the next member with the same transcript,
once per request.
A member registered as provider `openai` whose refusal opens
with `This content was flagged for possible cybersecurity risk`
does so,
as does any member whose own answer opens with a provider's block wording,
`Response content blocked by label`,
whatever label (`'Jailbreak'` in the captures of 2027-01-01,
`'MultiSeverity_SelfHarmScore'` in the third),
named the decision's way as `blocked by label` at the start of the provider's message.
A refusal that merely quotes such wording,
or carries OpenAI's sentence inside a 429 body,
ends the request there instead.
Once output was shown,
the stop ends the request and the message names the member and keeps the advisory.
If a second member also stops the request before output,
the run ends with one sentence naming both members
and saying to start a fresh run.
A member that answered with its own opening,
the block wording included,
is not asked again this session:
the transcript that drew the block stays in the session,
so later requests stay with a member that answered.
A move is logged in one line naming the member stopped,
the next member and the block's label alone,
worded apart from a rate-limit move,
never with the provider message or its request id,
and the assistant record names the member that answered;
a stop that ends the request is not logged.
Neither pool has an OpenAI member since 2026-11-19,
so the OpenAI move cannot fire unless one is added,
and the rule stays for that case.

The project decided the OpenAI move on 2026-11-19,
recorded with its owner answers in [the handover that carries the provider work][handover]:
the stop moves the request on automatically ("Automatic (Recommended)").
The decision was about OpenAI's filter alone.
The rule that once made the same move by hand is retired on `main`,
so the pool carries it.
On 2027-01-01 the owner widened it to every provider's own block:
"Ask the next model (Recommended)",
only when nothing of the answer was shown yet,
written to the log,
and only once per request;
if the second provider blocks it too,
the run ends and says so
([the decision record](../../../doc/decision/a-request-a-providers-filter-blocked-goes-to-the-next-model.md)).

These rules rest on unit tests that drive the built plugin against stand-in members,
and on the installed Responses adapter reporting the recorded stop text byte for byte over an in-memory stream.
The recorded advisory carries no HTTP status,
which is the form the installed adapter reports when a stream fails without one;
the capture fixes the text alone,
not the wire event that carried it.
No policy move has been observed on a real provider yet;
the extension check covers the 429 handoff only.

OpenAI's `This content was flagged for possible` sentence takes precedence over
a 429 or a transient provider status wherever it sits in the text,
even if the advisory following it is truncated or changes punctuation,
so a 429 or 503 body
that quotes it ends the request instead of moving it.
The shorter `possible risk` wording and generic policy labels identify a stop only when
there is no 429 and no transient provider status.
Before output such a stop moves the request on once,
like any other policy stop;
a 429 or a transient status whose body carries only those words
keeps the rule for its status and moves on as a refusal,
while one that also carries OpenAI's opening ends at that member,
like a 429 quoting it.
A stop that ends the request names the member or both members
and preserves the advisory,
including OpenAI's remediation.
It replaces only the spans matched by Pi's transient-error classifier,
such as standalone retryable status numbers,
`rate limit`,
and `please retry your request`,
with `[omitted]`.
The surrounding wording and punctuation are kept.
This prevents Pi's outer retry from restarting a policy stop;
a move to the next member never reaches that classifier at all.

When no member answers,
the pool returns a failure rather than a fallback.
A policy stop it set aside comes first,
attributed to the member that stopped the request:
that run ends there,
even though the later members were only rate-limited,
because returning their 429 would let Pi's outer retry restart at the member that refused.
With no stop set aside,
the pool returns the last refusal it set aside,
as it arrived:
a 429,
a transient status,
or a transport failure that never reached its member.
When no member was attempted,
the pool names the held members and their state:
a published concurrency ceiling of zero,
a local concurrency ceiling with the count in use,
a hold until a provider-derived time,
or a member that answered that its quota or balance is spent,
with what it answered and when it will be asked again.
A member that answered a spent balance is named whether or not another member was attempted,
so a request every member answered that way reads as one failure naming each of them.
When a provider's window is among those states,
the failure also says how far off the window that ends first is,
how long this request waited in all when it waited at all,
why no further wait of "Order and refusal policy" was taken,
and that the work may be asked for again once that window has ended:
a person reads when to act,
which is the one thing that failure can offer.
These local admission results do not carry a fabricated 429 and are not retried by Pi:
generic retry backoff cannot be aligned to a local slot freeing,
a provider reset,
or a plan change.
A provider-reported window is the exception on the pool's side alone:
the pool waits it out for as long as Pi's own retry would have waited on the request,
and hands nothing to Pi's retry in that case.
Each member attempt runs with provider-level retries off,
so a 429 reaches the pool on the first attempt and the pool owns fallback;
Pi's own agent retry layer still applies to whatever terminal error the pool returns.
This plugin does not change the subagent driver's retry or pool accounting.

### Which failures are the member's own and which are the request's

The pool asks another member only when the failure is the member's own serving,
so this is the whole rule it applies,
one class at a time.

A failure a provider answers about the request itself ends the request at the member that answered it,
whoever else could be asked.
Each such failure carries a status:
a 400,
a 401,
a 403,
a 404,
a 413 or a 422,
which is how a provider states that it will not serve this request,
as `isTransientRefusal` in `src/rate-limit-evidence.ts` says beside the statuses it does move on.
A refused login is a 401 and ends there too.
A request too large is not one of those:
a member that refuses it for its size,
in a body that names the size or in Pi's own overflow wording,
does not answer that the request is wrong,
and the pool hands it to the next member that can hold it
("A refusal for the size of the request").

Every other class is the member's own serving failing,
and the pool acts on it.
Each is read from the answer alone,
and each has its capture in `doc/captures.md`:

- a rate limit,
  HTTP 429,
  read from the captures of Synthetic's subscription refusal and NeuralWatt's overage refusal;
- a window a provider named,
  a `Retry-After` header or a `retry_strategy.suggested_initial_delay_s` in the refusal body,
  read from the capture of NeuralWatt's overage refusal;
- a server error with a status,
  HTTP 500,
  502 and 504,
  and Cloudflare's origin statuses 520 to 526,
  read from the capture of a member's server error;
- a transport failure,
  one of the six codes Pi's own adapters report and no status,
  read from the measured transport failures;
- a policy stop,
  OpenAI's own opening or a provider's block by label at the start of its message,
  read from the captures of OpenAI's policy stop and of the block by label;
- a spent balance,
  HTTP 402,
  read from the capture of Synthetic's spent-balance answer;
- a completion failure,
  one sentence alone with no status,
  read from the capture of a member's completion failure;
- the member's own backend failing,
  the provider's declaration with no status,
  read from the capture of a member's own backend failure;
- a member's answer that it did not begin responding in time,
  one sentence and no status,
  read as the whole answer and not as a text that merely quotes it,
  read from the capture of that answer.

Before any output each of them moves the request on with the same transcript,
and holds or remembers the member as its own paragraph says.
A policy stop moves on once per request only:
a second stop in the same request ends it,
naming both members.
After output a 429,
a status,
a spent balance,
a transport failure,
a policy stop and a refusal for size end the request at that member;
a completion failure,
a backend failure and an answer that it did not begin responding in time end it there too,
but in a wording Pi's own retry repeats,
so the repeated request is answered by the member after the one that failed.
Wording the pool reads in none of these classes ends the request at the member that answered it,
and `doc/captures.md` says how a class is added once a capture exists.

## What the route gives Pi

Pi asks the router for a physical model before every request made with a virtual selection,
including a retry,
a tool continuation and a compaction summary.
Each router answers with the pool model from the catalog it reads at
that moment,
so every request goes through the pool's own order and refusal rules,
and the pool still decides which member answers.

The virtual models declare,
and the pool models carry,
the window and output limit of the head member a session registers,
read from the session registry and re-registered when the session starts.
The head is the first member of the pool's order that the registry resolves with a window
and an output limit above zero,
which is the first member a request is asked of,
because an unregistered member is passed over the same way.
Pi compacts on a threshold taken from that pair,
so a writer or reviewer run may fill the head member's window,
1,000,000 tokens over the members this package asks,
before Pi compacts.
A run started after the built copy was rebuilt on 2026-11-27T17:28:33-05:00 recorded a context window of
1,000,000 tokens in its `summary.json`,
with no retry and no rate-limit error,
which is the advertised pair reaching a real run.
Before a session binds,
both carry Pi's own fallback for a model that declares no window,
which the build reads from the installed release and writes into the sources
(`doc/pi-fallback-limits.md`).

After the first answer,
Pi measures context usage,
and compacts on the threshold,
against the model the router returned:
the pool model,
which carries the head registered member's limits.
Each request's output limit is sized from that routed model and then clamped to the member that receives it,
so a request the router sends to a member with a smaller output limit carries that member's own,
while the selection keeps advertising the head's.
The declared pair is therefore a floor Pi sizes a request from,
not a promise about the member that answers.

### What the router knows of a request's size

A member is asked only if its own window can hold the request,
so the router needs a size before it sends anything.
Pi hands a provider the normalized transcript and no count of it,
so the pool counts with Pi's own estimator,
`estimateContextTokens` from `@earendil-works/pi-ai` (`dist/utils/estimate.js`):
the last answer's reported usage plus its estimate for every message after it,
3.5 characters per token,
and 3.5 characters per token for the whole transcript until an answer reports a usage.
Pi decides compaction and each request's output cap from the same function,
`clampMaxTokensToContext` (`dist/api/simple-options.js`),
so the pool's count is the one Pi already acts on.

Measured on 2026-11-27 over 200 of the driver's runs,
each run's `summary.json` naming its Pi session file,
read for numbers only:
48,805 requests,
each request's estimate against the prompt tokens its member reported for it
(`input + cacheRead + cacheWrite`).
In the 35,773 requests of sessions Pi never compacted or edited,
98.0% of estimates stood within 1% of the reported count
and 99.4% within 5%;
the fifth percentile was 0.999 of the reported count and the ninety-fifth 1.002.
Over all 48,805 requests the estimate against the reported count had a median of 1.000.
The members that reported were qwen's member (13,158 requests),
NeuralWatt's flex lane (12,182),
NeuralWatt's standard lane (12,064),
`opencode-go` (10,736),
Synthetic's member (662) and `openai/gpt-6.2-sol` (3).

No margin sits between that estimate and a member's window.
A margin of the size the estimate errs by is about a thousandth of a window,
so it would pass over members that can hold a request without buying protection,
and a wrong estimate ends in the member's own rejection for size,
which is handed to the next member and,
when none can hold the request,
raised as a failure Pi compacts and retries (see "A refusal for the size of the request").

A member's window holds the request's input and its answer together,
and the router compares only the input:
Pi fits the answer into what the window leaves.
A request whose input fits is therefore asked of that member
even when the output limit it carries would not fit beside it,
and the member's own adapter reduces the answer to the room left.

Adding that output limit to the comparison would decide nothing,
because Pi derives the limit from the same window
(`@earendil-works/pi-ai` dist/api/simple-options.js,
`clampMaxTokensToContext`:
`room = model.contextWindow - input - margin`,
then `Math.min(maxTokens, Math.max(1, room))`).
Measured on 2026-11-30 with the installed release against the sizes the four recorded refusals carried,
through a stand-in transcript of each size and the five members' own windows and output limits
(`~/temp/agent/pi-plugin-rate-limit-fallback-…-scratch/keep/` holds the run and its numbers):
at an input of 513,994 tokens Pi asks Synthetic's member for 6,198 output tokens,
at 519,384 for 808,
and at 523,810 for 1,
so input plus limit is 520,192,
520,192 and 523,811 against that member's 524,288-token window,
inside it every time,
while a request the input alone already excludes leaves a limit of 1.
So the router keeps comparing the input alone,
and a member that refuses below its own published window is covered by the handoff and by what its refusal teaches,
not by a limit added to the input.

The decision is per request,
with one thing kept.
Nothing about a passed-over member is remembered,
so the next request asks it again;
a member held after an undelivered request stays askable last,
while a member whose window cannot hold the request is not asked at all,
because asking it could only end in its own rejection.
What is kept is a size a member itself refused:
that size and larger are not asked of it again in the same session,
and a smaller request still is.

When no registered member can hold a request,
the pool raises `RequestTooLargeError`,
whose message names each member,
the window it reports and the request's estimated size,
in a wording Pi reads as a context overflow:
Pi compacts the transcript and asks the turn again (see "A refusal for the size of the request").

### A refusal for the size of the request

A member that refuses a request because it outgrew what that member holds
is handed to the next member that can hold it,
exactly as a 429 is,
provided it produced no text,
thinking or tool output first.
The reading is two sources,
either of which is enough
(`isSizeRefusal` in `src/rate-limit-evidence.ts`):

- Pi's own detector,
  `isContextOverflow` from the installed `@earendil-works/pi-ai`
  (dist/utils/overflow.js),
  so the pool and Pi's recovery agree on every wording Pi knows,
  and no copy of that list lives here.
- The wordings a member on this machine has answered with and Pi's list misses,
  kept in one constant with its capture.
  As of 2026-11-30 that is Synthetic's `400 "Context limit exceeded"`
  (`doc/captures.md`,
  "Synthetic's size refusal,
  quoted form"),
  the text four runs ended on before this rule existed.

A wording in neither source is not a size refusal:
the turn ends on that member's own error,
which Pi still reads with its own list,
and `doc/captures.md` records how a new wording is added once a capture exists.
`src/size-refusal.unit.test.ts` holds both readings,
and the command-line check measures an unrecognised 400 ending a turn unchanged.

The suite also replays the refusal the way the runs met it:
the installed Completions adapter answers with the member's own status 400 and a body whose `error`
field carries the text,
so the pool reads what Pi's adapter composed rather than a text the suite typed.
It holds that shape for the writer and the reviewer pool,
and for a refusing member that stands second in the order,
and `doc/captures.md` records the body shapes measured through that adapter.

The size a member refused is remembered against that member for the session:
it is not asked for a request that size or larger,
while every request below it is asked as before.
The bound is the request's own estimate at the moment of the refusal,
not a window and not a number this package sets,
because a member can refuse below the window it publishes:
the recorded refusals came at requests the router counted at 513,994 to 523,810 tokens
while that member publishes 524,288.
It holds for the session and never widens,
so a provider that raises its limit costs that member the requests at or above the bound until a new
session reads its window again,
and nothing is lost but that member's share:
the same request is asked of the next member that can hold it.
A member's refusal at a smaller size tightens the bound;
a later refusal at a larger one leaves it.

When no member answered and the size is why,
either because a member refused the request for its size or because no member's window could hold it,
the pool raises its own failure rather than passing a member's wording up.
`RequestTooLargeError` states the overflow in a phrase Pi's detector reads
(`src/request-too-large.ts`),
so Pi compacts the transcript and asks the turn again instead of ending the run;
`src/size-refusal.unit.test.ts` holds that phrase against the installed `isContextOverflow`,
and against the same message with the phrase removed,
so a Pi release that stops reading the phrase fails that control.
A policy stop the pool set aside still outranks it,
and a turn that ends on a member's own non-size error asks nothing again.

A consequence for callers that drive Pi's SDK:
Pi marks a keyless provider's availability in a background pass,
so a host that prompts immediately after
binding extensions should await that pass (`ModelRuntime.refresh({ allowNetwork: false })`) first,
as Pi's own command line does before its first request.

## Changing limits

The pool starts from its head on every request.
It holds no fixed provider request counts.
When a provider supplies a retry or reset time,
that member is eligible for reevaluation at the time given.
With no timing evidence,
it can be retried on the next request.
The plugin neither sleeps on a refused member nor permanently demotes it.

Five failures name no time of their own,
and the pool sets the hold itself for each:
a request that never reached the member,
a member that answered a server error before any output,
a member that answered that its quota or balance is spent,
a member that answered it could not complete the request,
and a member whose own inference backend failed.
It holds that member for a minute
(`FAILED_REQUEST_HOLD_MS` in `src/rate-limit-evidence.ts`),
except that a member which answered a spent balance is held for the time its answer names,
which is a `Retry-After` the adapter exposed,
and at the minute when the answer names none:
the recorded answer of 2026-12-01 names a billing page and no reset,
and its body carries no `retry_strategy`.
The minute rests on the three rounds of 2026-11-30:
after a 500 the very next request came back to the same member within 3.41 s,
3.58 s and 4.71 s in the three sessions,
and Pi's own backoff gaps in those same sessions reach 62 and 64 s,
so a minute covers the whole ladder one failing request climbs,
and no retry of that request re-asks the member that failed it.
It also outlasts the transport's own ten-second connect limit,
which the live failure of 2026-11-26 reports as `timeout: 10000ms`,
so a request that follows a failed one does not repay the same wall.
It is also the longest delay a refusal body may name,
so a hold this pool sets never outlives one a provider could.
The hold is not a demotion:
once it passes,
the member is asked again,
and while no other member can be tried the pool asks the ones held after an undelivered request or a
server error anyway.
Spent balance is the one hold the pool never sets aside that way:
the account has said it cannot pay for the request,
so a request that finds every member spent or held ends in words naming each member rather than asking
one of them again for an answer it just gave.

A `Retry-After` reaches the plugin when an adapter exposes the failed response through its response hook,
which the installed `@earendil-works/pi-ai` 1.7.0 does:
`retryProviderRequest` reports a provider error that carries a status to `onErrorResponse`
(dist/utils/provider-retry.js),
and both Completions and Responses pass that hook to `options.onResponse`.
Pi 1.5.2,
which this package was first written against,
called the hook for a successful response alone,
which is why the header path was described as dormant here;
`src/adapter-refusal.unit.test.ts` now pins the 1.7.0 behaviour,
status included,
so a release that stops exposing failed responses fails that suite instead of silently dropping the timing.
The plugin still takes a refusal's timing from the delay the refusal body names first,
`retry_strategy.suggested_initial_delay_s`,
as NeuralWatt's guide documents,
and otherwise from a provider's documented wording,
and header timing now covers a transient refusal's `Retry-After` as well as a 429's.

Authenticated quota endpoints are read when a member refuses:
a 429 before output triggers one read of that member's endpoint,
bounded by the read's own deadline.
The owner decided that on 2026-11-19 ("Read at refusal,
quota endpoints have separate extremely high rate limits").
Since 2026-12-19 the allowance-expiry order also reads the quota endpoint of NeuralWatt,
Synthetic and OpenCode Go at dispatch,
at most once per member per `ALLOWANCE_QUOTA_REFRESH_MS`,
with concurrent requests sharing one pending read;
Qwen publishes no such endpoint and reads nothing.
A failed dispatch read leaves that member without a loss time and logs a warning,
so it keeps its place in today's order,
while existing refusal evidence still governs later admissions.
The read's evidence is otherwise independent of the refusal read's per-second floor.
The sources read do not price the three endpoints the same way.
NeuralWatt documents a numeric limit on its rate-limit endpoint:
`/v1/rate_limits` is "rate-limited to 2 requests per second per customer" and
clients are asked to poll at most once per second.
Synthetic documents an accounting exemption rather than a number:
its quota page says "/quotas requests do not count against your subscription limits".
No source read states a limit
for NeuralWatt's `/v1/quota`,
which a refusal's read also asks for its subscription facts.
The plugin therefore keeps its own floor:
one read of a member at most once per second,
so a burst of refusals does not become a burst of reads,
and concurrent requests in one session share a pending lookup.
A failed or timed-out read leaves existing evidence in place,
and the next refusal reads again.
A transient 503 or Cloudflare status is not a quota signal and reads nothing.

A reading that reports a ceiling of zero,
such as a plan with no capacity for
that lane,
excludes that member for the rest of the session:
admission refuses it without dispatching,
so no later refusal can trigger the fresh reading that would lift it,
and the plugin logs the exclusion at `info` with the member,
the reported ceiling and the reading's time.
When another member answers the request instead,
the turn itself says nothing about the exclusion.
The next session reads again at its first refusal.
A 429's own hold is never permanent:
it carries the time the provider named,
and once that time passes the member is asked again.

The quota read has its own deadline of two seconds,
capped at half a positive caller-supplied model timeout (rounded down).
The read stops holding up dispatch at that deadline even if the transport is slow to acknowledge cancellation.
At that deadline the read is abandoned and routing continues without its evidence
(`readQuotaWithinDeadline` in `src/member-capacity.ts`),
so a slow endpoint costs only the reading,
never the request.
A request joining a shared lookup bounds its own wait without canceling that lookup.
The model request retains its own timeout.
That bound comes from a live endpoint measurement on 2026-11-19,
recorded from 2026-11-19T18:45:41-05:00 to 2026-11-19T18:47:32-05:00:
twenty alternating rounds against Synthetic's `/v2/quotas` and NeuralWatt's `/v1/rate_limits` and `/v1/quota`,
with NeuralWatt's flex lane measured over six rounds.
Every quota read was paired with a same-host listing request that reads no quota:
the read's median ratio to that listing was 1.32 on Synthetic (1.01 to 1.80),
and 1.45 on NeuralWatt (0.35 to 5.12).
The ratio is not what the value rests on,
because the listings return bodies tens of times larger than the quota documents,
and NeuralWatt's own spread spans that whole range.
The absolute readings are what it rests on:
the highest read took 464 ms and the nearest-rank 95th percentile 403 ms,
so two seconds covers the highest reading four times over,
and still covers it once the host's control spread after the warm-up round
(325 ms) is added on top (790 ms).
`doc/quota-read-latency.md` records the method and the per-arm figures.
A live check of the deadline on 2026-11-26 read the members' own endpoints again,
through the shipped `readQuotaWithinDeadline`,
and the highest of its twelve live reads took 330 ms of the same two seconds
(that file,
"Live check of the deadline,
2026-11-26").

### Provider sources

#### OpenAI

The [API rate-limit guide][openai-limits] documents `Retry-After` and request/token remaining and reset headers.
The plugin uses a `Retry-After` when an adapter exposes the failed response,
which no installed adapter does,
and can use zero-remaining headers on a successful response.
Pi's adapter does not expose every unsuccessful HTTP response through its response hook.
The [organization API][openai-admin] has project rate-limit administration,
not a live remaining-quota lookup for the inference credential.
The [Codex app-server][openai-codex] documents `account/rateLimits/read` for ChatGPT subscriptions,
which is not a Pi registry HTTP endpoint.
The plugin does not start a Codex server
or use organization admin credentials.

#### Qwen Token Plan Individual

Alibaba Cloud's [Token Plan FAQ][qwen] says TPM,
RPM,
and concurrency are adjusted based on load.
Its error table names the refusal `429 Requests rate limit exceeded`,
its "Rate limiting and concurrency" section separates that class from `insufficient_quota`,
and the advice is "Wait about 1 minute before retrying".
The plugin uses explicit response timing first and the published wait only for that documented wording.
No refusal recorded on this machine carries that wording (the recorded Qwen refusals are quota exhaustion),
so this rule rests on the documentation alone,
and a change in the provider's wording would silently disable it.
The documentation checked did not identify a personal-plan quota API or
plan-specific limit headers for this inference credential,
so this provider has no endpoint for the refusal-time read.

#### Synthetic

The plugin reads `/v2/quotas` and accepts the current
and previous weekly-block names.
[Its quota page][synthetic-quotas] says those requests "do not count against your subscription limits",
which is why a refusal can afford the read.
A depleted window holds the member only when it also reports a reset time.
See the [recorded quota schema change][synthetic-schema].
A positive reading does not guarantee the next request will be admitted.

#### OpenCode Go

[Go's usage guide][go] publishes window rules and estimates,
with actual usage tracked in its console.
The [model list API][go-models] publishes plan/model monthly limits,
not remaining account allowance.
No documented account quota endpoint
or Go-specific quota headers were found in these references,
so this provider has no endpoint for the refusal-time read.
The plugin uses a `Retry-After` only when an adapter exposes the failed response,
rather than guessing room from a published estimate or starting a console session.

#### NeuralWatt

[Rate limits][nw-rates] documents `/v1/rate_limits?model=…`,
whose row names the canonical model,
and states that the endpoint is "rate-limited to 2 requests per second per customer" and asks
clients to poll at most once per second:
the interval the plugin keeps between reads of one member.
The `-flex` member takes the reported `flex_floor`,
the ceiling for low-priority flex-lane requests,
and the standard member takes `effective_concurrency`,
the resolved cap for the model;
the lane comes from the id the pool asks for.
[Quota][nw-quota] also exposes `daily_free_energy` with `kwh_included`,
`kwh_used`,
`kwh_remaining`,
`reset_at` and `model_labels`.
[Daily free energy][nw-free-energy] covers a covered model's standard and Flex tiers
and not a Speed lane ending in `-speed`,
so the `flex-10` member's `deepseek-v4.1-flash-flex-10` counts as `DeepSeek-V4.1-Flash`
and draws on it while `kwh_remaining > 0` and a normalized `model_labels` entry matches.
The plugin enforces it over in-flight calls in this Pi session;
it cannot count another process's calls or reserve seats.
[Quota][nw-quota] exposes `subscription.in_overage`,
`auto_renew` and `current_period_end`.
The [account-level guide][nw-account] confirms the
pay-as-you-go exception when a subscription is in overage with auto-renew off.
If a 429 names that exception and reports a lower concurrency,
the cap that refusal reports governs until the period ends or a quota read confirms the exception cleared,
even when it sits below a published ceiling:
the refusal's own number describes the account as it stands,
while the published number is the plan's promise.
The owner decided this on 2026-11-19 ("Refusal's number
(Recommended)").
The program does not hard-code the historical cap or extrapolate it to another provider or lane.

## Credentials and turn records

Each inference attempt uses the live model and request-time authentication from `ModelRegistry.streamSimple`.
The virtual models forward no credential at all;
their routers only read the catalog.
The pool never forwards its caller-supplied key,
headers,
or scoped environment.
For quota GETs it uses `ModelRegistry.getApiKeyAndHeaders`,
only sends the bearer to the same official origin as the configured model and resolved authentication,
and forbids redirects.
Registry-resolved bearer headers are accepted;
other resolved headers are not forwarded to quota endpoints.
No production code reads credential files or logs credential values,
raw quota bodies,
or transcripts.
What it does log is a routing decision's member and outcome,
and,
for a policy move,
both members and the block's label alone.
The plugin's logger writes those records as JSONL to the nearest `node_modules/.monochromatic/<day>/` folder,
or to `~/.local/state/monochromatic/log` when no project tree is above the working folder.

Pi records the physical provider and model in the assistant message's `provider` and `model` fields,
which for this route is the member that answered,
not the pool and not the virtual model.
A summary can read those fields for every assistant response,
including tool continuations,
rather than reading the current selection.
Discarded attempts,
a 429,
a transient status or a policy stop that moved on,
have no assistant record.
While the session is open,
its active selection remains the virtual model,
and a reopened session restores it from the `model_change` entry:
Pi keeps a virtual change even though the answers after it name physical members,
as long as that virtual model is still registered.
The pool models selected directly do not survive a resume that way,
because Pi sees only the physical answer;
select `rate-limit-fallback/writer` or `rate-limit-fallback/reviewer` again in that case.

The pool advertises text input and no price.
Its context window and output limit,
and the virtual models' declared pair,
are the head registered member's,
read from the session registry each time Pi asks for the catalog,
so Pi's compaction threshold is the window a request is asked against first;
a member further along whose own window is smaller is passed over for a request
it cannot hold instead of lowering that pair.
Before a session binds,
both advertise Pi's own fallback for a model that declares no window,
and no person types that pair.
The build asks the installed release,
through the public `ModelRuntime`,
what window and output cap it gives a model that declares neither,
and writes the answer into `src/pi-fallback-limits.generated.ts`,
which Git ignores (`doc/pi-fallback-limits.md`).
That moment has no member to read:
Pi composes each provider's catalog from `getModels()` and the virtual models while extensions load,
and the model registry arrives only with `session_start`,
which is where this package registers again (`src/index.ts`).
So the pair is Pi's placeholder rather than a member's limit,
`src/model-pools.ts` says so beside it,
and a control in `src/verify-pi-session.ts` composes a window-less model through the installed
release itself and holds the built pair to it,
so a bundle built against another release than the one installed fails that control.
A model captured in `--models` or `enabledModels`
before a session binds keeps that provisional window,
because Pi composes a scoped list from the catalog it read then.
Members' own output caps and usage are used on dispatch.
A member that refuses a request for its size is handed to the next member that can hold it,
and when no member can hold it the pool raises a failure Pi reads as a context overflow,
compacts the transcript and asks the turn again
("A refusal for the size of the request").
Because that failure names the pool model,
Pi recovers under a directly selected pool model as well,
which the command-line check measures;
a member's own non-size error still ends the turn at that member either way.

## Verification

- `pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:test.unit` runs the
  unit suites against the built entry with stand-in providers and quota endpoints.
  It also checks the installed adapters' refusal strings through an in-memory transport,
  including the recorded OpenAI policy stop,
  which reaches Pi without a status prefix,
  and the six transport failures,
  which each adapter reports in its own text and which the pool moves on from before output.
  The pool's own rules for a member too small for the request are held there too,
  over stand-in members that report the members' real windows:
  `src/too-small-member.unit.test.ts` proves such a member is passed over,
  with the owner's two examples,
  a request no member can hold,
  the same member asked again on the next request,
  the edge where the input fits and the output limit does not,
  the output limit clamped at the small member,
  and a request only Neuralwatt's flex lane can hold,
  `src/request-size.unit.test.ts` pins the size the router compares with a window.
  `src/member-server-error.unit.test.ts` holds a member's 500,
  502 and 504 before any output:
  the recorded 500 in the quoted form the three sessions hold,
  the Completions form,
  a status the adapter exposed while the text named none,
  a body that names a transport code,
  a 400 a provider documents as the request's own fault,
  a 500 after output was exposed,
  every member answering 500,
  the hold that makes the next request ask the member after that one,
  and that asks the first again once it passes,
  and the warning that names the member,
  the status and the hold.
  `src/member-completion-failure.unit.test.ts` holds the member that could not complete the request,
  built through the installed Completions adapter from an in-memory body:
  the shipped reading of the recorded sentence,
  and that it reads neither a request fault nor a successful message,
  the move on before any output for the writer and the reviewer pool,
  the warning that names the member and the hold,
  the end at that member after a tool call and after thinking,
  which are the output two rounds recorded,
  and after prose,
  that Pi's installed `isRetryableAssistantError` reads that terminal wording and does not read the
  member's own sentence,
  every member answering that way,
  and the hold that makes the next request start after the member that failed.
  `src/member-backend-failure.unit.test.ts` holds the member whose own inference backend failed,
  built through the installed Completions adapter from an in-memory body:
  the shipped reading of the recorded frame,
  and that it reads neither the same backend behind a status,
  nor a status the adapter exposed,
  nor a request the provider documents as the request's own fault,
  nor a successful message,
  the move on before any output for the writer and the reviewer pool,
  the warning that names the member and the hold,
  the end at that member after a tool call and after thinking,
  in a wording Pi's installed `isRetryableAssistantError` reads while it reads nothing in the member's own sentence,
  the retried request answered by the next member,
  a 400 a provider documents as the request's own fault and a refused login ending the request at that
  member before and after output,
  the recorded refusal for size still ending it there after output,
  every member answering this way,
  and the hold that makes the next request start after the member whose backend failed.
  `src/member-spent-quota.unit.test.ts` holds a member's answer that its quota or balance is spent:
  the shipped reading of the status,
  the recorded 402 and the answer the installed Completions adapter composes from the recorded status
  and body,
  the move on before any output for the writer and the reviewer pool,
  a status the adapter exposed while the text named none,
  a member standing second in the order,
  a refusal that only mentions 402 inside a body,
  an answer after output,
  the hold that makes the next request start after the member that answered,
  a hold taken from the time the answer named,
  the warning that names the member,
  the status and the hold,
  every member answering that way,
  that the next request inside the holds asks nobody and says so,
  and that the members are asked again once the holds have passed.
  `src/allowance-order.unit.test.ts` and `src/ember-last-member.unit.test.ts` hold the 2026-12-19 ordering:
  Synthetic first while its next tick would be lost,
  today's order below that line,
  NeuralWatt first while covered daily free energy remains,
  OpenCode Go first when its monthly allowance is next lost,
  a failed quota read falling back to today's order and logging it,
  the bounded re-read interval and shared pending read,
  and Ember last after every other member refuses whatever the refusal was.
  `src/size-refusal.unit.test.ts` holds a member's refusal for size:
  the recorded wording and one Pi's list already knows,
  a wording neither reads,
  the handoff to the member that can hold the request,
  that member not being asked again at the size it refused while a smaller request still is,
  a tighter bound learned later,
  both shapes of the failure a request no member can hold raises,
  that Pi's installed `isContextOverflow` reads that failure and stops reading it once the phrase is removed,
  and the measurement that Pi's output limit is derived from the same window,
  so adding it to the comparison would exclude nothing.
- `src/provider-window-budget.unit.test.ts` holds what one request may spend waiting.
  It plays the same stand-in members,
  and covers:
  a window longer than Pi's longest retry delay,
  waited out and then answered;
  a window renewed while the request waited,
  waited again and then answered;
  one logged line for each wait,
  naming the member and how far off its window is;
  every member held for hours or days,
  ending the request at once with no wait;
  a budget spent by renewed windows,
  ending it in one failure naming every member and the time waited;
  and a cancellation during a wait,
  ending that wait at once.
  `src/pi-retry-default.unit.test.ts` holds the count of tries and the delay cap the pool's budget rests on.
  It reads both from the installed release as Pi resolves them at run time,
  and fails when the pool's numbers and Pi's own part company.
  `src/provider-window-wait.unit.test.ts` holds the rest of that rule:
  the window that ends first;
  what the pool reports when its budget cannot reach it;
  and that Pi's own defaults are read when the settings name no retry policy.
- `pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:verify.extension` compares the registrations the
  built extension makes,
  then runs two verifiers in one disposable,
  offline home.
  The first loads the built extension in a real Pi session through the SDK and checks request-time registry auth,
  persisted physical identity,
  that each pool's advertised window is its head registered member's,
  that a long transcript leaves no compaction record,
  that a pool model held from before the session bound takes that window once it does,
  and that the built pair is what the installed Pi answers for a model that declares none
  (`src/verify-provisional-limits.ts`).
  `src/verify-size-refusal-arms.ts` then drives two more real sessions of the built extension:
  a member's recorded refusal for size is handed to the member that can hold the request with no
  compaction and no retry,
  a later request above the refused size is not sent to that member again while a smaller one is,
  and when every member refuses,
  Pi compacts the transcript and the retried turn reaches the pool head
  and is answered.
  The second verifier starts real `pi` command lines whose
  `settings.json` `packages` list holds this package directory and a stand-in member extension,
  which is how `~/.pi/agent/settings.json` installs it;
  it checks that the selection stays `rate-limit-fallback/writer`,
  that a 429,
  a member's recorded 500,
  a member's recorded answer that its balance is spent,
  a 503,
  a Cloudflare 523
  and the recorded refusal for size each move the request on inside one turn with no `auto_retry_start`,
  that three padded turns make Pi compact and retry a request no member can hold,
  that the same turns under a directly selected `writer-pool` recover too,
  because the pool's own failure names the pool,
  and that a 400 whose text names no size ends the turn unchanged with nothing compacted.
  One more arm covers the failure that arrives after output:
  a head member writes part of an answer and then reports the recorded backend failure,
  Pi's own `auto_retry_start` fires on the pool's wording,
  the failed attempt is recorded with the member's own sentence kept in that wording,
  the retried request is answered by the member after it,
  and nothing is compacted.
  Before either verifier starts,
  the task imports the built file once and compares what its factory registered with every name it makes:
  `provider:rate-limit-fallback`,
  `virtual-model:registered` twice,
  and `event:session_start`;
  the same comparison refuses a registration the list does not name and a second handler on a listed event
  (`@monochromatic-dev/pi-shared-extension-verification`).
  It runs first because it costs milliseconds and needs no model,
  so a registration nobody reviewed fails the task before a session starts.
- `pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:verify.quota-deadline` reads every
  pool member's live quota endpoint through the shipped `readQuotaWithinDeadline`,
  shows the deadline abandoning a transport that never answers,
  prints the record it made,
  and fails unless every member answered inside the deadline and the control was abandoned at it.
  It starts a real `pi` session,
  so it reads the members' live endpoints and needs their credentials in the place Pi keeps them;
  `--record=<file>` names the file it writes,
  and a file already there is never overwritten.
- `pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:lint.types` and
  `pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:lint.oxlint` check the package.
  The type check reads `src/pi-fallback-limits.generated.ts`,
  which no checkout carries and `pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:build` writes,
  so on a checkout with no generated module,
  the first fails to resolve that import,
  and the linter's `depends` writes the module.
- `doc/captures.md` records every fixture text the suites replay,
  with its capture,
  the installed Pi source that produces it,
  or the statement that it is made up and the boundary it tests.

[openai-limits]: https://developers.openai.com/api/docs/guides/rate-limits
[handover]: ../../../doc/handover/cli-git-rust-implementation.md
[openai-admin]: https://developers.openai.com/api/reference/resources/admin/subresources/organization
[openai-codex]: https://developers.openai.com/codex/app-server
[qwen]: https://www.alibabacloud.com/help/en/model-studio/token-plan-faq
[qwen-errors]: https://www.alibabacloud.com/help/en/model-studio/error-code
[owner-2026-11-29]: ../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md
[go]: https://opencode.ai/docs/console/go.md
[go-models]: https://opencode.ai/docs/console/api/models
[synthetic-schema]: ../../../doc/troubleshooting/synthetic-quota-weekly-block-renamed.md
[synthetic-quotas]: https://dev.synthetic.new/docs/synthetic/quotas
[nw-rates]: https://docs.neuralwatt.com/guides/rate-limits.md
[nw-quota]: https://docs.neuralwatt.com/api/quota
[nw-free-energy]: https://docs.neuralwatt.com/billing/daily-free-energy
[nw-account]: https://docs.neuralwatt.com/billing/account-levels.md
