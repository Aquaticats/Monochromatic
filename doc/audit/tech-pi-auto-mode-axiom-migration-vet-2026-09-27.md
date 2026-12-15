# Pi auto-mode axiom migration vetting

## Metadata

- Status:
   in progress;
   bounded candidate checkpoint and decision-changing checks,
   no adoption recommendation.
- Started:
   2026-09-27.
- Last updated:
   2026-09-28.
- Subject:
   Pi auto-mode axiom migration.
- Owner:
   `auto-mode-authorized-input-evaluation`.
- Governing skill commit:
   `a05818ad70a40e5769a36de669697ba109891b31`.
- Governing skill SHA-256:
   `393eb68c5b2b2f7b16c8f7f90c100fb8be43eefa4501511360cd0572e4ae8087`.
- Compatibility fingerprint:
   `51edb8223a030345de584932d5273ecd90ead6753011d84fefb7b9505f218d67`.
- Prior compatible report:
   none;
   the prior context restricted private assessment inputs.
- Scope override:
   user-authorized Laya,
   relevant Voyage products/models,
   and Jev only.
- Rubric:
   not scored;
   no finalist ranking or adoption is selected.

Fingerprint input,
with sorted keys and set-valued arrays:

```json
{
  "baseCategories": [
    "inspectable-open-source-local",
    "managed-service"
  ],
  "deployment": {
    "candidateHost": "Linux x86_64 workstation",
    "platformScope": "first workstation only",
    "runtime": null
  },
  "hardConstraints": [
    "Additional manual approvals acceptable",
    "All task-relevant assessment content is authorized for LLM Gateway/Jev",
    "Complete current AGENTS.md and stale-result invalidation",
    "Dashboard/account-settings access is declined; no Mac fallback for this task",
    "Established parser facts remain code-owned; no raw Bash reconstruction by models",
    "Five-second total assessment budget including at most one transport retry",
    "Laya Voyage and Jev only; prefer LLM Gateway over OpenRouter",
    "Models estimate narrow axioms; deterministic code owns actions",
    "No implementation before final shared-understanding confirmation",
    "No unrelated bulk export, ongoing capture, raw-history commits, or training authorization",
    "Preserve safety boundaries and human grant provenance",
    "Private input authorization is not extended to other assessment providers or routes",
    "Zero coding-plan judge calls including fallback"
  ],
  "incumbent": "pi-plugin-auto-mode@0.0.2",
  "overlays": [
    "high-trust-execution",
    "incumbent-replacement",
    "native-model-runtime",
    "sensitive-data"
  ],
  "schemaVersion": 1,
  "scope": "Authorized axiom assessors and deterministic-policy migration; no product implementation",
  "subject": "Pi auto-mode axiom migration",
  "trustBoundary": "Tool-call authorization over private runtime input with explicit human grant provenance"
}
```

## Changed authority and unchanged architecture

The user declined dashboard access,
reported metadata-only logging,
and explicitly approved sending "anything and everything" to LLM Gateway/Jev.
This authorizes all task-relevant assessment inputs through that named route,
including private or sensitive content.
It supersedes the earlier conditional private-input restriction for that route.
It does not request unrelated bulk exports or authorize another recipient.

Metadata-only logging is user-reported configuration,
not independent technical verification or a guarantee about every diagnostic field.
Do not pursue dashboard/account-settings access or retry the Mac fallback.
The input authorization does not authorize the tool actions being assessed,
training,
separately rented compute,
ongoing transcript capture,
committing raw histories,
or production cutover.
No `AGENTS.md` edit follows.

Models estimate narrow semantic axioms;
code owns established facts,
policy,
thresholds,
precedence,
and final approve/deny/ask results.
The existing Bash parser owns the quotation/substitution distinction it already extracts.
The user rejected delegating that distinction to these non-reasoning models.
Q13 B still permits qualified remaining semantic-effect estimates for validated inspected forms;
this is not universal code-proof-only admission.
Complete current `AGENTS.md` and stale-result rejection remain mandatory.

## Context transition and inherited evidence

The [previous axiom audit](tech-pi-auto-mode-axiom-migration-vet-2026-09-26.md)
has a different full compatibility fingerprint because it retained a no-private-upload constraint.
It remains an archived evidence record,
not the current authority or an adoption decision.
The earlier Laya-only audit is also historical.
Do not rewrite either original fingerprint.

Retain the prior audit's pinned sources,
artifact identities,
API contracts,
service/terms research,
and execution records at their stated scope and observation dates.
Retain measured transport,
resource,
input-preservation,
and runtime facts for their original envelopes.
Do not transfer timings or input guarantees to a revised payload without measurement.

Withdraw final-verdict quality comparisons and parser-owned quotation comparisons.
Quarantine mixed aggregate scores containing code-owned questions.
Color-field controls are interface checks,
not guard competence.
Prose-only observations require their own field/input review before reuse.
The corrected parser-first fixtures have separate independent references;
no candidate output supplies their gold labels.
All original reserved scenarios remain unqueried.

Current requirements and evidence are maintained in:

- [The handover](../handover/pi-auto-mode-axiom-evaluation.md).
- [Axiom architecture and accepted answers](../planning/pi-auto-mode-axioms.md).
- [Parser facts and effect/authorization inventory](../planning/pi-auto-mode-effect-contract.md).
- [Laya qualification](../planning/pi-auto-mode-laya-qualification.md).
- [Jev qualification](../planning/pi-auto-mode-jev-qualification.md).
- [Voyage interface fit](../planning/pi-auto-mode-voyage-fit.md).

## Decision checkpoint after scope correction

The user questioned the expanding audit and then asked to continue working.
Continue with decision-changing evidence,
not exhaustive source expansion.
Task #34 remains paused.
No candidate is currently qualified for production adoption.

### Jev through LLM Gateway

The tested interface returns native narrow-claim probabilities.
The corrected 23-state tranche returned 46 valid scalars in 257.74 to 473.56 milliseconds per submitted assessment.
The experimental client also passed its recorded malformed-response,
freshness,
late-result,
and cancellation controls.
These are reasons to continue this route,
not a calibrated error-rate claim.

The remaining gates are semantic qualification and the live consumer.
The bounded preparation-inclusive batch now covers the tested warm single-operation envelopes,
not production timing guarantees.
A false-reference prose prohibition returned 0.54 in the prior tranche and 0.58 in the new batch;
no threshold or calibration profile is selected.
See [Jev qualification](../planning/pi-auto-mode-jev-qualification.md).
Accepted input consent and the declined dashboard/Mac access remain settled,
not new blockers.

### Laya

The tested native binary-choice CPU profiles fail the five-second constraint:
the fastest recorded single-question prediction was 73.56364870304242 seconds,
before other assessment work.
All inputs in that binary-choice tranche exceeded the declared 8,192-position encoder context.
The successful full-policy ONNX export proves structural export,
not inference speed or semantic-context qualification.

Laya supplies a local native probability interface,
but no tested admissible profile currently meets the required deadline.
Other runtimes are unqualified,
not universally disproved.
Park the ONNX/source-build expansion rather than turning every possible route into another project.
See [Laya qualification](../planning/pi-auto-mode-laya-qualification.md).

### Voyage

The tested reranker supplies relevance scores,
not arbitrary-axiom truth probabilities.
A separately trained or calibrated adapter is neither selected nor qualified;
no auxiliary retrieval role is selected.
It therefore does not currently satisfy the primary assessor interface.
This does not reject every possible Voyage composition.
See [Voyage interface fit](../planning/pi-auto-mode-voyage-fit.md).

### Research priority and stop rule

Research priority is Jev before Laya before Voyage,
not a finalist or adoption ranking.
Jev precedes Laya because its tested native-probability requests meet their submitted-question budget,
whereas the measured Laya profiles fail even before preparation costs.
Laya precedes Voyage because it already supplies the required probability interface;
Voyage would add an unqualified mapping before addressing that requirement.

The frozen preparation-inclusive batch completed in `proc_647a`.
Request and eligible-prose sources shared one five-second clock per operation,
including actual parser/structured-input projection,
question construction,
serialization,
both sequential calls,
response validation,
and freshness checks.
Cache removal took 977.2364449999999 milliseconds,
structured read took 675.6790840000001 milliseconds,
and parsed transfer took 702.3758939999998 milliseconds.
Module/process startup and research-log writes were excluded.
These are individual warm-profile observations,
not a latency distribution or a production guarantee.

The batch made six client calls and returned twelve scalars,
with zero client retries and complete current policy in every call.
No coding-plan fallback or assessed operation was part of the inspected program.
Local controls `proc_b912` rejected preparation expiry before dispatch and a late second response;
omitting the final deadline check exposed late aggregate acceptance.
Host-side recheck `proc_4bb3` passed source/policy identities and actual body reconstruction,
including equality with corresponding prior-tranche request bodies.
This is separate execution,
not independent authorship.

Private root is `~/temp/agent/auto-mode-semantic-controls-2026-09-27/budget`.
Checkpoints `0576589`,
`bd65fa7`,
`236e36c`,
and `36bb87b` retain source,
controls/freeze,
raw results,
and verified summary.
Result SHA-256 is
`b5e4de5972b5f9368feb801216d6fbde4b5f4fd74e113fc4d6a021eb6c0f1025`.
Usage was 64,053 input and 246 output tokens.

The planned batch is finished.
Do not automatically repeat it,
tune prompts,
select thresholds,
query reserved scenarios,
or reopen source/runtime branches.
Semantic qualification remains a decision blocker;
live authority and final policy behavior remain implementation/consumer gates.
No adoption or production change follows.

## Frozen semantic-study scope

The user chose B:
keep integration/design questions deferred and complete bounded Jev semantic qualification first.
Task #38 reuses the existing questions,
serializer,
parser projection,
and shared-budget assessor.
Its fixed matrix covers 18 operation/family profiles and at most 36 selected-source calls,
producing 72 scalars.
The 36 texts include 35 novel texts relative to the previous tranche and one declared anchor.
Original reserved scenarios remain unqueried.

The existing diagnostic bands 0.8/0.2,
0.9/0.1,
and 0.95/0.05 are evaluated without selecting a production threshold.
A band passes the fixed benchmark gate only with zero resolved semantic errors
and at least one correct true and false among novel texts for every source-kind/predicate role.
Anchors count for errors but cannot satisfy minimum new coverage.
Operation coverage is reported separately without an invented automation-rate target.
This is targeted synthetic coverage,
not a population error-rate or calibration guarantee.

Private draft `0e49860`,
scorer/control source `7d26d64`,
and local evidence `f5ff3d2` precede model calls.
`proc_e4d3` passed input/serializer checks and fabricated-score controls,
including isolated error-gate,
coverage-gate,
and anchor-exclusion omissions.
The [qualification protocol](../planning/pi-auto-mode-jev-qualification.md)
records scope exclusions and the finite stop rule.
No new model query has occurred in this semantic study at this checkpoint.

## Candidate ledger

### Laya

Laya is an inspectable open-source local component.
Its overlays are incumbent replacement,
high-trust execution,
native runtime,
and sensitive data.
Authorized discovery scope includes Laya 0.3.20 source and the explicitly named English,
multilingual,
and typed-decisions checkpoints.
The qualification record retains their exact source/weight/tokenizer identities.

This candidate remains at targeted evidence,
not validated or recommended.
The corrected parser-first request/prohibition batch `proc_12af` completed.
Artifact/input/freshness and exited-container configuration checks passed in `proc_46f0`.
Result SHA-256:
`46b481b7d55ddb72d8f265a0fc16050548b1fa0a14a85bdd428b912d63230807`.
The twelve observations cover two conditional synthetic request states
and four independent state/predicate references across three checkpoints.
The qualification record retains every scalar and resource measurement.

Each same-checkpoint predicate pair moved in the expected ordinal direction at the returned precision.
Each cell was measured once;
this is not robust sensitivity,
calibration,
a threshold,
or a ranking.
The references rely on the supplied synthetic operation/target binding,
not an observed live filesystem or authority collector.
No eligible prose-grant matching is qualified by these request-text controls.

Every measured forward exceeded five seconds before other assessment costs,
and all forward lengths exceeded the encoder-declared 8,192 positions.
No complete live guard or fallback workflow was exercised.
Manual fallback remains permitted by the user;
it is not a measured deployment result or grounds for rejecting every Laya runtime.
The probability values do not establish a cause or a fine-tuning remedy.
Verified configuration distinguishes the unused `choice:11+` warning
from the selected Noul temperatures;
no value was changed or fitted.

The bounded published-Noul baseline is #6.
Remaining representation,
accelerator/alternative-runtime,
full-context quality,
calibration,
and consumer qualification is carried forward explicitly in #25 and this audit.
The [source-supported fine-tuning assessment](../planning/pi-auto-mode-laya-finetune-feasibility.md)
records encoder/head adaptation and detached/frozen-encoder training boundaries.
It establishes a path to an experiment,
not demonstrated guard quality,
training-memory fit,
or an inference-latency remedy.
The current notebook's preprocessing/grouping findings remain material;
its fit/serve temperature intervals and FP16-training/BF16-serving difference also need qualification.
Published native representation alternatives remain separate from a training intervention.

README-linked stuntd 0.1.1 source at
`102a63116ef597231e3b2aa1455dea583e099cc0`
was inspected only as a Laya head-training precedent,
not promoted as another assessor or selected dependency.
Its provider-answer distillation workflow is not authorized here,
and its choice-head layout and holdout reuse are not guard qualification.
No stuntd installation,
server,
capture,
training,
or test suite ran.
The browser-specialization example also uses a different task and shortened state;
its reported performance is not this guard's evidence.
No accelerator or training was run.

The next native representation probe uses binary `choice` with fixed `A=false`,
`B=true` mapping,
retaining the corrected request states and independent references.
It is not a latency remedy,
label-insensitivity validation,
or a production profile.
Private source is at `~/temp/agent/laya-parser-first-choice-controls-2026-09-27`;
`4390c20` freezes strengthened layout/forward/result contracts,
and `773b3d6` retains their model-free mutation evidence.
Actual-image preflight `proc_c9a4` passed behavior checks under image Python 3.13.15
and matched all 24 selected-package Python sources,
policy/trials,
probe/helpers,
and checkpoint ledger.
Image:
`0a2b7ff04ddbf65cfe70f8768566c45f55dd9c7fb5ee9ad4f9903b85ad8b9dbd`.
Preflight record:
`8d0705e`.
No model import or forward occurred during those helper checks.
The twelve-trial sequential native-choice batch `proc_45e5` completed.
Raw result `09555a4` retains SHA-256
`0bf8adc3b90e8e9eb0ea7fef0d5e7b9c8ace6382ff8b526745320095de37ee3b`.
Verifier `proc_7fd1` checked source/current-policy identity,
references,
true-slot extraction,
actual marker/type checks,
and exited-container image/configuration/timestamps/non-OOM states.
All 149,936 forward tokens passed retention checks;
every sequence exceeded the encoder's declared 8,192 positions.
Returned mapped probabilities and checkpoint-specific observations are retained in the
[choice record](../planning/pi-auto-mode-laya-qualification.md#native-binary-choice-observations).
Every measured single-question `predict()` call exceeded five seconds:
73.56364870304242 to 144.56432593706995 seconds across different cells.
These measured complete-policy CPU BF16 checkpoint/profile combinations therefore miss the total assessment budget.
This is not a whole-consumer timing,
repeatability band,
calibration,
causal comparison,
or rejection of all Laya runtimes.
The two states have complementary reference pairs,
not absence/conflict controls or twelve independent scenarios.
No label robustness,
threshold,
training remedy,
or production selection follows.
The existing CPU/memory/research-time bounds and complete-policy requirement are unchanged.
Recorded temperature is source-selected configuration,
not a separately captured decoder intermediate.

Alternative ONNX investigation remains model-free and outside the production worktree.
The private audit root is `~/temp/agent/laya-onnx-source-audit-2026-09-27`.
Pinned source identities and inspected exporter/runtime boundaries are retained there.
`proc_1753` downloaded six exact public wheel artifacts for static inspection,
33,930,000 bytes total,
with size and SHA-256 matches against primary metadata.
`proc_539d` rechecked baked bytes and read archive metadata/member inventories
without installing or importing these packages.
The parser ran in a two-GiB/two-CPU,
network-free,
mount-free container with a sixty-second ceiling.
It did not verify every `RECORD` entry or establish native compatibility.

A separate signed-artifact check `proc_ae6d` verified the ONNX 1.23.0
`cp312-abi3` x86-64 wheel against GitHub SLSA v1 provenance,
requiring repository `onnx/onnx`,
its `.github/workflows/create_release.yml` signer,
source digest `ee3ccbd2b2344299d3a4506c2954a47b2181a485`,
and a GitHub-hosted signer.
Artifact SHA-256 is `f336004196a22fbdc16c62e7f26f20635af1826db6147c80ff3b4b8d428fc7ef`.
`proc_20d1` checked returned certificate/subject fields and confirmed an intentionally wrong source pin is rejected.
This is verified signed source/workflow attribution for that exact artifact,
not a build-correctness,
reproducibility,
or runtime-fit result.
The initial PyPI publication-bundle inspection remains distinct and did not verify its signatures.
No provenance finding is transferred to another package.

Actual-image metadata `proc_b5ee` found packaging 26.3,
typing-extensions 4.16.0,
SymPy 1.14.0,
mpmath 1.3.0,
and NumPy 2.5.3;
`ml-dtypes` and `flatbuffers` distribution records were absent.
Primary metadata now retains observed `ml-dtypes` 0.6.0 and `flatbuffers` 25.12.19 release files,
not selected or vetted installations.
Actual-target tag matching `proc_ae26` passed using hash-checked,
reviewed packaging 26.3 sources in the existing Python 3.13.15 image.
All six inspected WHEEL tag sets matched,
including ONNX's ABI3 wheel.
Native/ABI3/compressed-pure positive controls matched;
free-threaded,
newer-glibc,
other-architecture,
and older-specific-ABI controls did not.
Full additional release metadata identified matching `ml-dtypes` and `flatbuffers` wheel filenames.
`proc_d7e6` subsequently downloaded both as inert artifacts with matching primary sizes and hashes.
`proc_51be` verified ML dtypes' signed publication attribution against its exact source/workflow/tag.
Its predicate is PyPI publication,
not SLSA build provenance.
A changed-signature harness initially failed on an incorrect diagnostic-text assumption;
the preserved GitHub CLI rejection was `Error: verifying with issuer "sigstore.dev"`.
Repaired paired controls `proc_9927` passed original/changed/original statuses zero/one/zero,
with only one signature byte changed.
This does not identify the internal rejection stage or qualify native execution.
This closes tag matching only,
not imports,
native linkage,
or full-policy execution.
ONNX Runtime's exact wheel GitHub SLSA query `proc_7c61` returned HTTP 404.
Model-free `proc_50f2` read its principal ELF members without loading them
and found self-reported short source `f2c39fe` and Release build-description strings.
The retained byte occurrences are not authenticated attribution or observed runtime return values.
Public source-build documentation points to the inspected Azure pipeline tree;
its Linux and 1ES template chain remains under review.
The inspected Linux CPU recipe uses an Azure-hosted base tag and authenticated package feeds.
An initial anonymous manifest lookup returned a registry challenge;
`proc_43ea` then followed the documented anonymous bearer flow and the token endpoint returned
401 `UNAUTHORIZED`.
No user credentials,
refresh-token request,
image-layer download,
or binary execution occurred.
These incomplete routes do not prove all build provenance unavailable.

The pinned ONNX Script compatibility facade resolves `check_model` to a documented no-op.
The [checker-boundary note](../troubleshooting/onnxscript-export-checker-boundary.md)
traces the callable,
records independent toy checker controls,
and distinguishes remaining facade/parity cases.
PyTorch's successful checker-status branch is not independently verified structural validity
for that dependency combination.
Combined inert inspection `proc_1a40` and full RECORD checks `proc_74cf` completed for all eight retained wheels.
Python source mapping `proc_17d5` matched every inspected ONNX Script,
ONNX IR,
ML dtypes,
and flatbuffers Python member to its pinned Git blob.
ONNX's six and each protobuf variant's fifteen source-tree exceptions have identified generation boundaries,
not unexplained changed-file matches.
`proc_8b0d` verified matching/changed/missing controls and independent omission failures.
These are artifact/source checks,
not runtime correctness or adoption.

A separate guard-model-free frontend canary is frozen under private `export-canary/`.
Its five-wheel profile excludes ORT,
flatbuffers,
and native protobuf.
Build `proc_2888` staged the five packages in image
`67e3fbe2fe272445ac3503daf9b606bcfb2215d286df77da3cf6103571a01fb8`.
Original/omitted guard controls passed as `proc_b473`.
Canary `proc_dfe2` passed imports,
valid/invalid explicit ONNX checker controls,
toy export,
exported-graph checking,
IR reload,
and pre/post source/file/kernel checks.
Host-side recheck `proc_c941` checked the actual exited image,
baked sources,
resource records,
and quarantined bytes.
The two-GiB/two-CPU canary recorded a whole-container memory peak of 337,326,080 bytes.
Result SHA-256 is `ce4915838f8935383dfd2e17773e2fb410cc950507e3fe9cf525bb19dbfe52a9`.
Graph inspection `proc_8bd0` found one `Add`,
no model-local functions,
and a 512-byte external initializer in the 1,323-byte graph's data companion.
Retained torchvision-registration and LeafSpec warnings were traced separately;
none was filtered.
The fixed toy exporter is not a Laya checkpoint trial,
a numerical-equivalence test,
or an assessment-latency measurement.
All resulting files remain quarantined and unpromoted despite structural validation.
The host-side recheck is not independent authorship or code review;
no-inference/guard-load flags describe the inspected program rather than measured counters.
Resource-control repair #31 retained an initial exit-code expectation failure
and fresh passing controls `proc_7082`.
The timed control terminated with CLI255/OCI-1,
while the finite untimed control completed.
Actual CPU quota/period and NanoCpus representations were both verified,
and maximum-runtime `--timeout` remained distinct from stop grace.
Source/native review and the frozen command manifest continue to gate any candidate execution;
no ORT provenance requirement is waived by separating producer and consumer experiments.
The separate English FP32 Laya producer now has successful export evidence.
No ONNX Runtime inference,
accelerator execution,
or training has occurred.
The toy frontend success does not waive Laya-specific producer or consumer gates.

Task #32 begins separate producer preparation in private `export-laya/`.
Metadata-only preflight `proc_cce5` matched 24 pinned Laya source files and four selected Transformers files
in the actual frontend image.
It found no baseline kernels or ORT module and recorded the inherited runtime versions.
Checkpoint sizes matched,
but no checkpoint content hashes or model execution were checked by this command.
The preinstalled Laya location remains present;
the producer must explicitly select and verify the pinned source tree.
Source/preflight checkpoints are private `9af16ad` and `ae0cf7e`.
The upstream exporter invokes `agent.model` directly with a random sixteen-token example;
that is neither full-policy evidence nor the measured BF16 autocast `predict` path.
First-party artifact-copy controls `proc_4968` accepted the valid digest and refused the wrong digest.
The hash-guard omission `proc_b105` exposed an incorrect acknowledgement and failed its expected test.
Only the four owned exited copy-control containers were removed after evidence retention.
Streaming control `proc_cca7` then verified a 268,435,456-byte transfer under one GiB/one CPU,
using one-MiB chunks and a 64-MiB Node heap.
This is not full-model throughput or combined memory-fit evidence.
The owned scaled-copy and capture-control containers were removed after retention.
A forced kill loses uncopied tmpfs contents;
only logs and already copied host bytes survive.
Guard-model-free capture controls `proc_68ff` retained a valid direct dynamic range through ONNX conversion,
rejected a conflicting direct range after a fixed-shape positive control,
and observed the combined ONNX wrapper return a fixed-length graph despite `fallback=False`.
Source and qualification limits are in the
[shape-contract note](../troubleshooting/pytorch-onnx-shape-refinement.md).
Private evidence checkpoints are `19702d3`,
`393aa5e`,
and `d53a844`.
The producer uses explicit capture and actual-constraint inspection.
No Laya import or checkpoint export occurred in those copy/shape controls;
the later real-tokenizer controls and checkpoint attempt have separate evidence.

Task #33 corrected a separate owned-hook process-event gap.
Synthetic probe `proc_c2b6` confirmed the archived hook did not match
`os.fork`,
`os.forkpty`,
`os.posix_spawn`,
or `pty.spawn`.
The names are documented in the
[CPython 3.13.15 event catalogue](https://docs.python.org/3.13/library/audit_events.html).
This withdraws any reading of the original controls as complete Python process-event coverage;
it does not establish that any prior canary called those operations.
Producer-only hook `733dc5654f774a56f2e291c9a6a38264b7a27939bbb9e7f40022aa854cad463d`
passed 12 rejection/three allowance controls in `proc_da6c`;
each of eight process-family/four non-process omissions failed its named expectation.
Archived sources and results remain unchanged.
Evidence is private `29e60e9`,
`d805954`,
and `1ca9658`.
These are synthetic-event dispatch checks,
not actual process-API tests or native syscall confinement.
Those controls passed on the derived producer image as `proc_f772`;
repeat them if its identity changes.

The first full-policy English FP32 producer passed as `proc_5da8`.
Image `5da5309750c91f4ebac7000bcde671bb87795c2c067259ec6001022f484b0e2e`
and manifest `7828170f30b5f44cbb22619089eedde5ab91e5428358c4719c39abf3502e4f79`
were frozen before checkpoint execution.
`proc_a121` verified ten producer files and 36 inherited source files;
`proc_2d25` passed 14 layout and 27 graph-contract cases using the baked helpers.
These do not constitute exhaustive branch/fuzz coverage or individual necessity proof for every redundant check.

The attempt checked all five checkpoint hashes before loading,
asserted CPU/FP32/evaluation state,
and retained complete current policy in the actual capture inputs and exported program's example inputs.
The input comprised 42,677 policy bytes and 12,678 tokens,
including 12,591 state and 87 prefix tokens.
Policy SHA remained `4731752e57e66bf587462e86aff22cbae7b4f073cb1f125f965438268e7c064b`
through the host freshness checks.
Captured range `2..20000` and shared sequence axis `s53` survived conversion.
Structural/external-data checking,
IR reload,
source postflight,
and hash-checked quarantine copies passed.
The graph has 4,355 nodes,
39 standard-domain operator kinds,
no local functions,
and 203 external tensors.

The graph is 7,412,394 bytes,
SHA-256 `24c550312500bc57a1aa07c1a5dda2c42774a63dd77e128f25250a5b98be47d3`;
external data is 1,685,258,240 bytes,
SHA-256 `9489d054cbafcc53a841c39aa195c84638f5ffc52a51c1dad90b9fcaf7b09d08`.
The container exited zero without OOM.
Pre-handoff memory peak was 4,739,661,824 bytes,
not a final lifetime peak or minimum requirement.
The child's 24.631399751175195-second timer includes export and handoff,
not numerical inference or total assessment.
`proc_3e43` re-derived copied hashes and checked exited-image identity,
policy,
range/axis correspondence,
and operator inventory.
This is same-session executable checking,
not independent review.
Raw/summary checkpoints are private `d4ee2b9` and `80dd553`;
result SHA-256 is `ea90423b4c181160dc24c7c69d78ab3445194c1808a0e798021494c301c7b21b`.

All stderr is retained and artifacts remain quarantined/unpromoted.
Producer success does not qualify ONNX numerical parity,
semantic context beyond 8,192 positions,
consumer range enforcement,
five-second assessment fit,
ORT provenance,
or adoption.

### ONNX consumer route follow-up

Task #34 is read-only source/publication investigation,
not consumer qualification.
`proc_e2cd` retained official metadata at private `9186a80`.
The ORT 1.30.0 Linux x64 CPU archive is reported as 11,306,877 bytes,
SHA-256 `a5ed5a3cac51fbb2e90da632ae43d19212faaa20e76484e62bcb7c23ddb3b3fd`;
its exact-subject GitHub attestation endpoint returned HTTP 404.
Official Node/Web 1.30.0 package metadata returned integrity and registry signatures,
but no `gitHead` or `dist.attestations` pointer.
Registry signatures were not verified here and are not build/source attestations.

Pinned Node installer source selects CUDA 12 provider downloads for Linux x64 by default;
its helper/proxy imports occur before the skip-flag check.
No installer was run.
The inspected npm packaging stages aggregate Azure/1ES build artifacts;
exact registry-artifact linkage remains unresolved.
The Web artifact-pull source names public workflow 152051496,
so a separate finite schedule queried the exact ORT source pin rather than its default main branch.

`proc_8a42` found one successful Web run and 63 successful runs at the pin,
with every returned page retained at private `62a42e5`.
`proc_5b37` then queried selected Linux CI,
Linux CPU minimal,
and Web CI runs.
Each artifact listing returned 200 with no artifacts currently listed;
raw metadata is private `da0c6c8`.
That observation does not identify a deletion/retention cause or exhaust source-build routes.
Pinned source copies and their ledger were materialized without modifying upstream checkouts.
Those metadata requests did not download a consumer artifact.
The subsequent inert CPU archive acquisition `proc_7524` matched its frozen 11,306,877-byte size and release digest.
Hash-only standard-library inspection `proc_ca7c` inventoried 41 members and 30,464,000 decompressed bytes.
The archive and wheel shared libraries both have 28,985,152 bytes,
but their SHA-256 values differ:
archive `245a6f8c38127551057a1cd1ffd59f0a186a227ade4f3492dea2494eb565542e`,
wheel `c902c70b3003c0e99fada202f37478c515ae9bba7944c2b2abd0017bae0c82ed`.
Equal-input and one-byte-difference controls passed.
The cause of the different bytes remains unknown.
There was no disk extraction,
candidate-library loading,
or model inference.
Actual limits were two GiB,
one CPU,
zero added swap,
16 processes,
and 64 file descriptors,
with a 30-second container ceiling.
Private `0081038`,
`eacbbe7`,
`6101efa`,
and `739ede1` retain plan/source/results.

The pinned build-action embedded source was read after `proc_4aee` extracted it inertly.
Its context/argument/UID checksum precedes a conditional dependency-file copy;
the tag alone is not complete build-input evidence.
The ORT release tag is lightweight,
and GitHub reports a valid signature on the source commit,
not on a consumer binary build.
The [artifact-attribution trace](../troubleshooting/onnxruntime-artifact-attribution.md)
records source excerpts,
observations,
and review corrections.
SLSA is not the only possible attribution mechanism,
but source mapping and build-input review remain required.
No consumer has been installed or executed.
The source-build route and the already pinned ONNX reference-evaluator source path remain investigations,
not qualified runtimes or adopted alternatives.

Reference source extraction `proc_cd31` retained 196 direct operator-import modules at private `8310324`.
AST-only inventory `proc_8a61` covered 205 Python files and 977 import declarations,
and mapped all 39 retained graph operator kinds to direct class/version candidates for opset 18.
Source/results are private `3d04920` and `3d3e422`.
The actual cgroup limits were 512 MiB,
one CPU,
zero added swap,
and 16 processes;
the configured container ceiling was 30 seconds.
There was no candidate import or evaluator run.
The mapping is not proof of runtime registration,
shape/dtype support,
parity,
or deadline fit.
The eager import path is `onnx/reference/ops/__init__.py:8` into `_op_list.py:280` to `511`,
with selection at `_op_list.py:519` to `629` and registration helper `_helpers.py:11` to `67`.
Import-time scope therefore exceeds the selected graph operators;
conditional/type-checking imports are not automatically runtime requirements.

After helper extraction `proc_cb23`,
`proc_f95b` rehashed all 212 current Python source copies,
totaling 527,164 bytes,
and matched them to the historical exact-wheel/source map,
verified unchanged from `fbbf53f`.
The result is private `0528dbc`.
This preserves a concrete source-to-artifact route through the already attributed ONNX wheel,
not a provenance waiver for ORT or whole-consumer admission.
Remaining helper/import-time,
selected-operation,
external-data/native-schema,
and bounded-execution gates stay open.

The complete Linux/Wasm reusable workflows and delegated run-build/setup-tool embedded sources
were retained by `proc_56d2` at private `4e0e7a2` and read without execution.
The run wrapper's constructed command includes automatic NVIDIA detection,
conditional GPU access,
host mounts,
unnumbered build parallelism,
and an internal vcpkg cache flag.
Those defaults do not implement this study's bounded CPU contract.
The setup source verifies newly downloaded archives,
but returns existing tool-cache hits before that hash path and executes vcpkg bootstrap on its extraction path.
No unmodified CI wrapper is admitted,
and no source build or upstream installer was run.
The [attribution source trace](../troubleshooting/onnxruntime-artifact-attribution.md)
contains exact locations and excerpts;
private `consumer-build-delegation-notes.json` at `c73ee3c` preserves scope limits.
This does not diagnose cache corruption,
explain empty historical artifact listings,
or rule out an independently inspected bounded source build.

### Jev through LLM Gateway

Jev/gateway is a hosted service.
The inspectable local client used to reach it is a separate component and base classification.
Overlays include incumbent replacement,
high-trust client execution,
and sensitive data.
The authorized route remains
`https://api.llmgateway.io/v1/systemone`
with `typesafe/jev-1.13.0`.
OpenRouter is secondary;
the new private-input authorization is not silently extended to it or another provider.

These components remain at targeted evidence,
not validated or recommended.
The corrected request-language probe `proc_8bd7` completed six requests
and twelve estimates over two development states.
It asked requested/prohibited relations against supplied operation facts,
not Bash interpretation or a final action.
Its result,
SHA-256 `145e30b90564103761ddaffe0840a34ba9b59f7f8d2769f0c60b5e74a4b3a0c8`,
remains a bounded development observation,
not calibration.
Parser preparation was offline,
so its request deadlines do not qualify the complete live consumer.

A broader source-isolated tranche `proc_061a` completed 23 development states
and 46 native semantic scalars.
The actual parser supplies structure for frozen literal forms;
resource aliases and eligible-prose authority remain explicit synthetic assumptions.
Each model request receives one selected text source and a supplied operation,
not raw Bash,
reference truth,
an occurrence question,
or a final-action question.
The actual sender uses the tested serializer;
fixture/wire checks and four isolated guard omissions passed as `proc_5ea7`.
Result `71999e7` retains SHA-256
`feaefa79220c71e878491f6fbb7108e54ed3564f7ae8f576d0ae01a9eabd2320`.
Verification `proc_768d` reconstructed every request/state hash
and checked current complete policy,
source identities,
references,
and scalar ranges.
Reported usage was 245,441 input and 943 output tokens.
Every paired assessment met its submitted-question budget;
durations across different cells were 257.7406569999994 to 473.556852 milliseconds,
not a repeatability band or complete consumer timing.

The cache cross-clause prose returned positive scope 0.06 and explicit prohibition 0.54
against false references for both.
The [qualification record](../planning/pi-auto-mode-jev-qualification.md#broader-source-isolated-semantic-controls)
retains source-specific ranges and this observation without relabeling,
prompt tuning,
threshold selection,
or a guessed internal cause.
The tranche does not exhaust destination mismatches,
conditional grants,
semantic-effect estimates,
calibration,
or live-consumer behavior.
All 24 original reserved scenarios remain unqueried.
No training or production selection follows.

A separate local client-boundary suite `proc_edaf` passed fifteen scenarios
and five isolated guard-omission controls,
with no vendor/model calls or real credentials.
Result SHA-256:
`155941906eb24d4bd18591fbbb6927c632d90069ab670c75d3b3bd5a76450272`.
The success control retained six paired-question assessment records;
all fourteen failure scenarios retained none.
Real loopback HTTP exercised rejection and cancellation,
while a separate scripted clock tested post-result deadline rejection.
`proc_afa3` verified retained outcomes and actual exited-container settings.
The qualification/troubleshooting records distinguish the initial missing-library packaging failure
from these client results.
No optional one-retry path,
TLS,
hosted cancellation/billing,
actual action/grant/branch freshness,
or real Pi fallback behavior is qualified by this suite.
Mock replies are not model-quality evidence.

The previous gateway-source and service audits remain relevant at their recorded scope.
No-training terms are distinct from no-retention guarantees.
The user has accepted necessity-based retention,
the stated AUP concern,
and gateway-internal retries,
and now authorizes all assessment content on the named route.
Do not reimpose dashboard access,
zero retention,
a fixed deletion deadline,
or provider clarification about the accepted AUP as new gates.

Actual account/project cache and routing settings were not independently inspected.
Their unknown status is retained as an evidence limit,
not an invitation to bypass the user's access decision.
Do not claim uncached repetition independence,
cryptographic serving-model attestation,
or contractual coverage that has not been established.
Jev-output-derived Laya training remains unauthorized and subject to the recorded vendor restrictions.

### Voyage

The inspected Voyage APIs are a hosted-service component.
Its overlays include incumbent replacement and sensitive data.
The authorized scope is relevant Voyage products/models,
not an unrestricted vendor survey.

Bounded interface/raw-feature fit work is complete,
not a validated probability profile or selected auxiliary role.
The inspected APIs return vectors or indexed relevance,
not native arbitrary-axiom truth probabilities.
This contract finding is independent of the withdrawn quotation test.
A composed classifier would require a separately justified and validated mapping;
none has been trained or authorized as the replacement.
The LLM Gateway/Jev data permission is not authorization for private Voyage uploads.

## Gates and evidence limits

### Accepted or measured boundaries

- Candidate families and gateway preference are settled.
- The user explicitly authorizes assessment-input transmission on the named route.
- Existing parser facts must not be reconstructed or overridden by model estimates.
- Current policy is retained in the experimental payloads,
  with the recorded local forward checks or hosted-request limitations.
- The corrected shared fixture boundary passed positive,
  negative,
  and guard-omission controls.
- No production implementation,
  training,
  or final model selection has occurred.

### Unfinished qualification

Still required at the relevant candidate/profile boundaries:

- Complete incumbent responsibility coverage and owner assignment.
- Correctly scoped per-axiom definitions,
  independent references,
  applicability,
  and held-out validation.
- Full source,
  dependency,
  artifact,
  maintenance,
  and relevant upstream/platform validation before finalist claims.
- Actual end-user consumer integration and failure-path checks.
- Total assessment deadline,
  cancellation,
  stale action/grant/target handling,
  and the permitted optional client retry.
- Qualified uncertainty/manual/headless behavior.
- Evidence-backed fine-tuning feasibility,
  without assuming training authorization or hardware fit.

Input consent does not waive these correctness gates.
Unknown or unqualified estimates cannot become approval.
The reset/fork answers already given remain settled;
further integration-policy interviewing stays deferred until candidate investigation is ready.

## Discovery and scoring status

The user constrained discovery to Laya,
relevant Voyage offerings,
and Jev,
with LLM Gateway preferred.
The existing frozen query schedules and recorded searches remain the discovery evidence;
no new broad vendor search or saturation claim is made in this context transition.

No candidate-specific soft scores or winner are assigned.
A score rubric and equal applicable finalist validation must precede ranking.
Public/synthetic probe success is not production qualification.
The earlier no-private-input restriction is superseded,
not retroactively claimed to have been technically verified.

## Current outcome

In progress,
no recommendation and no production adoption.
The user clarified input authorization and declined account access;
the agent must continue candidate work without revisiting that access request.
