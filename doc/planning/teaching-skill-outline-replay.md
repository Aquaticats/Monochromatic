# Teaching outline replay against recorded failures

Status:
static specification replay of [the decision outline](teaching-skill-decision-outline.md),
not a demonstrated agent run,
a finished skill,
or evidence of learner mastery.
The working criteria are in [the acceptance draft](teaching-skill-acceptance.md).
Each verdict must fail an applicable branch obligation or its local exit test;
merely naming a historical failure does not prove the outline would catch it.

## Review is not authorization to rewrite

- **Input:**
  “Review this Promise lesson for a novice,”
  without an implementation request.
- **Deciding branch:**
  Determine the authorized teaching mode before producing a deliverable.
- **Required evidence:**
  Inspect the existing lesson and report observed behavior,
  source-backed concerns,
  and proposed corrections separately.
- **Verdict:**
  A new replacement lesson or an edited source file fails even if its teaching is excellent.
  The review verb did not authorize that mutation.
- **Legitimate countercase:**
  “Fix the lesson” authorizes a scoped implementation and verification.

## Specific-looking cooking directions for an unresolved dish

- **Input:**
  “Teach me to make rotated chicken”;
  the draft says “a little bit of salt”,
  “300degrees”,
  and “get raw chicken from grocery store”.
- **Deciding branches:**
  Resolve the consequential target,
  then make the action and its access path usable,
  then give the learner a source-backed check of their own result.
- **Required evidence:**
  The intended dish and available equipment are established
  before a recipe;
  measured quantities have units and valid sources;
  a specific delivery product is available to this learner or an in-person map is opened
  for the chosen route.
  The food-safety criterion is supported by the applicable source,
  not by elapsed oven time or appearance alone.
- **Verdict:**
  Exact-looking salt and oven figures or a genuine supermarket homepage cannot repair an unverified dish,
  unavailable product,
  or absent safety check.
- **Legitimate countercase:**
  A short definition that asks for no cooking action does not need shopping,
  equipment,
  or a fabricated thermometer prompt.

Note added 2026-12-15T18:25:01-05:00:
the discovery record [`teaching-skill.md`](teaching-skill.md) quotes the draft as “Set oven to 300degrees”,
matching the “300degrees” here;
[`teaching-skill-acceptance.md`](teaching-skill-acceptance.md) spells the counterexample “300 degrees”.
No capture of the original response is in these records to decide the exact spacing.

## Apples used as decoration after the multiplication table

- **Input:**
  A page opens with a multiplication table,
  then shows aligned apples without using the learner's familiar addition to establish equal groups.
- **Deciding branch:**
  Establish the predecessor method and its limit before the new abstraction.
- **Required evidence:**
  The learner can count aligned rows with addition;
  the same grouped task scales until that method becomes unwieldy;
  multiplication and the table answer the now-visible need.
- **Verdict:**
  Examples placed after a table do not satisfy the order criterion.
  The initially callback-unfamiliar Promise learner likewise needs that predecessor
  taught before a Promise API inventory.
- **Legitimate countercase:**
  Teaching a basic fact need not manufacture a failure
  or march through a historical predecessor.

## Developer vocabulary without a registration relationship

- **Input:**
  A click lesson says “register a listener;
  the browser calls your function” but never shows which button receives which event handler or the function supplied.
- **Deciding branch:**
  Teach the causal model for the learner's developer role.
- **Required evidence:**
  The learner can connect the chosen element,
  `addEventListener("click", handler)`,
  and the handler's code to the observed result;
  “register” is not merely vocabulary placed before a click animation.
- **Verdict:**
  Correct terms without a developer-owned relationship fail the role criterion.
- **Legitimate countercase:**
  Teaching an ordinary browser user how to use a button need not teach event-listener registration.

## Product architecture asked of a novice learning Promises

- **Input:**
  The learner wants to build a browser AI chat as a destination;
  the agent asks them to choose an AI API,
  customers,
  credentials,
  and service contract
  before teaching Promise coordination.
- **Deciding branches:**
  Establish the learner's evidenced capabilities,
  then assign lesson-owned fixtures to the teacher rather than to the novice.
- **Required evidence:**
  The requested lesson is about Promises;
  an offline controllable reply fixture can demonstrate the behavior;
  the learner has not requested production integration or shown the knowledge to specify an API contract.
  A question needs a goal-critical fork outside the teacher's own demonstration choice,
  not merely an answer that changes a possible plan.
- **Verdict:**
  The API-specification interview fails even if the eventual application might use a service.
- **Legitimate countercase:**
  A request to teach or integrate a specified real API makes its actual documented contract relevant;
  investigate it before asking about intent or authorization that the documentation cannot establish.

## A researched but still empty interview question

- **Input:**
  After listing plausible teaching principles,
  the agent asks,
  “What concrete failure did I miss?”
- **Deciding branch:**
  Name the unresolved decision and how its answer changes the next step before asking the user.
- **Required evidence:**
  A specific researched contrast names an unresolved
  user-dependent decision and shows what the plausible answers would change;
  this is not a knowledge gap the agent could investigate.
- **Verdict:**
  Generic background research does not make this question useful;
  the user is still being asked to invent the failure.
- **Legitimate countercase:**
  A demonstrated fork depends on the learner's intended goal or available resources,
  and the assistant has explained its reasoned reading.

## A plausible Promise belt with no native call

- **Input:**
  The accepted manual ticket uses `"Hello Ada"` and `Error("No reply")`,
  keeps bundle and inner-Promise snapshots,
  and records an observed-outcome receipt
  for the current Promise when the observer runs.
  A mutant Resolve control logs “called;
  ignored” without calling its native function;
  another variant delays the current receipt until Create.
  A self-consistent rewrite silently substitutes a service result or drops the required snapshots.
- **Deciding branches:**
  Establish the manual experiment's semantic contract,
  then check native action and event-time representation independently of the UI text.
- **Required evidence:**
  The user's accepted contract survives the redesign:
  manual fixture values,
  native resolving-function calls,
  and both core snapshots.
  The first call fixes the literal string or Error outcome;
  no receipt appears before the observer,
  one appears when it reports without another Create,
  and ignored calls or Create never duplicate it.
  The last Promise has a receipt.
- **Verdict:**
  Attractive logs,
  correct-looking labels,
  and a later record do not prove the promised native calls or temporal model.
- **Legitimate countercase:**
  An explicitly captured historical snapshot may remain frozen.
  A clearly labeled archive of prior tickets may update on replacement
  when its actual task is prior-ticket history,
  but cannot substitute for the accepted current observed-outcome receipt in this lesson.

## Complete reference with no independent learner task

- **Input:**
  A source-complete chat application works and explains its behavior,
  but the learner's only independent task changes `"Hello"` to `"Welcome"`.
- **Deciding branch:**
  Choose a learner-owned attempt and withdraw enough scaffolding to test the destination capability,
  while retaining a comparison afterward.
- **Required evidence:**
  The offered task reaches the destination's consequential responsibilities:
  independently coordinate a send,
  handle a failure,
  and explain the ownership and outcome decisions after taught prerequisites and scaffold removal.
- **Verdict:**
  A cosmetic edit does not exercise building the specified chat app.
  Operationally perfect reference code does not prove the learner performed that task.
- **Legitimate countercase:**
  An answer to a short factual question need not add an artificial independent application-building project.

## Identical Waiting displays from different learner programs

- **Input:**
  In disposable workshop code,
  one `Promise.withResolvers()` stays unresolved;
  another resolves `"Hello Ada"` but never renders it.
  Both previews say `Waiting…`
  and have an empty error record.
  The existing rejection starter separately has a useful task,
  hint,
  and unhandled-rejection diagnostic.
- **Deciding branch:**
  Give the learner a usable way to check their own consequential
  result before interpreting a mismatch or prescribing another attempt.
- **Required evidence:**
  The learner can check whether Send's handler ran,
  whether the literal fixture's resolver was called,
  and whether a result was rendered;
  each check names how to obtain its signal and what it cannot establish.
  A bounded next check or request for help follows inconclusive evidence.
- **Verdict:**
  “Waiting means pending,
  try again” fails.
  An expert-only instruction to “inspect the Promise” also fails if no accessible observation method is taught.
- **Legitimate countercase:**
  The lesson's handled rejection exercise already has a specific hint and a useful error result;
  do not call that path an observed defect.

## Print inventory that misses meaning or state restoration

- **Input:**
  A PDF contains every expected phrase but duplicates observed receipts,
  reorders them,
  or leaves browser disclosures expanded after printing.
- **Deciding branches:**
  Preserve both authored presentations and verify their transition.
- **Required evidence:**
  The browser interaction still works,
  the print counterpart preserves source and explanation with exact event identity,
  count,
  and order,
  and print or cancellation restores the learner's disclosure choices.
- **Verdict:**
  Text presence alone does not satisfy print completeness or state preservation.
- **Legitimate countercase:**
  A user-selected quick Markdown answer without a browser interaction does not need an artificial PDF print controller.

## Live exchange used to waive a requested lesson artifact

- **Input:**
  The user requests a teachable,
  interactive,
  printable lesson while also discussing the material in a live conversation.
  The agent classifies the current turn
  as live tutoring and supplies only a text reply,
  dropping the requested artifact.
- **Deciding branches:**
  Determine deliverable authority,
  then preserve each promised medium.
- **Required evidence:**
  The confirmed HTML default and full print substance remain in scope when an authored lesson is requested;
  a chat turn can establish goals without silently cancelling that deliverable.
- **Verdict:**
  Calling the request live tutoring is not an opt-out from the lesson.
- **Legitimate countercase:**
  A short factual answer or an expressly requested
  Markdown alternative does not require inventing a browser interaction.

## Positive design feedback mistaken for learner mastery

- **Input:**
  The user says the corrected Promise lesson is great and browser tests pass.
- **Deciding branch:**
  Separate artifact behavior,
  content review,
  design feedback,
  and observed learner performance when reporting the result.
- **Required evidence:**
  A claim of independent skill is supported by the learner's actual attempt and explanation,
  not by naming browser-test results as its evidence.
- **Verdict:**
  “A novice can now build the app alone” fails without that evidence.
- **Legitimate countercase:**
  The artifact can be shipped or revised without a new learner study;
  the user's settled veto is not an approval gate.
