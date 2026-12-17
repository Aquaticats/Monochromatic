/**
 `SIGKILL` to one committing agent at each point of its commit that a harness can observe from outside,
 while another agent commits, followed by recovery through an ordinary wrapper invocation and a follow-up commit.

 A commit has four client-side points before the service owns it:
 the message editor open (preparation is under way, the message is not final),
 the message editor done (the message is final, nothing is sent),
 the commit queued at a frozen service (prepared and connected, nothing is sent),
 and the commit landed (the service is frozen the instant the branch moves, so the agent dies in its exchange with it).
 A seeded time offset can land anywhere, including inside the exchange with the service.
 The first three points leave nothing to land, so the victim's commit must not appear;
 the later ones leave a landed commit that must appear once.

 @module
 */

export { SIGKILL_SCENARIOS, } from './scenario-sigkill-fixture-the-kill-scenarios.ts';
