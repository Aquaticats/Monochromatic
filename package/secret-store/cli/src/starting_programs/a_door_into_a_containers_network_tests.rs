//! What:
//! Tests reading the state that Podman sends to the door hook.
//! Why:
//! A container with large annotations must still open its door.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a door into a containers network', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// It reads the process number and allows the annotations of the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readContainerState } from './a_door_into_a_containers_network.ts';
/// ```
use super::read_container_state;

/// What:
/// The largest state the door accepts,
/// in bytes.
/// Why:
/// Kubernetes allows 256 KiB of annotations,
/// and this leaves room above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_ACCEPTED_STATE = 1024 * 1024;
/// ```
const LONGEST_ACCEPTED_STATE: usize = 1024 * 1024;

/// What:
/// The process number put in the test state.
/// Why:
/// It shows that the state was understood after its large text was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_PID = 123;
/// ```
const CONTAINER_PID: u32 = 123;

/// What:
/// Makes one container state of exactly the given length.
/// Why:
/// The test checks the limit at its exact edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateOfLength(length: number): string;
/// ```
fn state_of_length(length: usize) -> String {
    let prefix = format!(
        "{{\"pid\":{CONTAINER_PID},\"annotations\":{{\"note\":\""
    );
    let suffix = "\"}}";
    let padding: usize = length - prefix.len() - suffix.len();
    let state: String = format!("{prefix}{}{suffix}", "a".repeat(padding));
    assert_eq!(state.len(), length);
    return state;
}

/// What:
/// A state up to 1 MiB is read,
/// and one byte more is refused.
/// Why:
/// Podman passes Kubernetes annotations through the state,
/// which can be larger than 64 KiB.
#[test]
fn a_container_state_up_to_one_mib_is_read() {
    let at_limit = state_of_length(LONGEST_ACCEPTED_STATE);
    let pid: u32 = read_container_state(at_limit.as_bytes())
        .expect("a state of 1 MiB is read");
    assert_eq!(pid, CONTAINER_PID);
    let beyond = state_of_length(LONGEST_ACCEPTED_STATE + 1);
    assert!(
        read_container_state(beyond.as_bytes()).is_err(),
        "a state longer than 1 MiB is refused"
    );
}
