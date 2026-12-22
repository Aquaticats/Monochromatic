//! What:
//!  Behavioral controls for the held pull and inspect cases of the fuzz base image resolver.
//! Why:
//!  The captured fixture replay shortens the deadline and omits the stand-in child,
//!  so these controls prove the resolver reaches its deadline,
//!  continues from a host copy or refuses with the captured sentence,
//!  and leaves no process started by the held stand-in running.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe({ name: fuzzBaseImage.name, children: [ ...held cases ] });
//! ```

mod assert_image_resolution_timeouts_support;

#[test]
fn held_pull_with_child_continues_from_host_copy_within_deadline_and_leaves_no_process() {
    assert_image_resolution_timeouts_support::replay::held_pull_with_child_continues_from_host_copy(
    );
}

#[test]
fn held_pull_with_child_without_host_copy_refuses_and_leaves_no_process() {
    assert_image_resolution_timeouts_support::replay::held_pull_with_child_without_host_copy_refuses();
}

#[test]
fn held_inspect_with_child_refuses_and_leaves_no_process() {
    assert_image_resolution_timeouts_support::replay::held_inspect_with_child_refuses();
}
