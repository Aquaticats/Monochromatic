//! What:
//! The hook of Podman keeps the settings it got when its work fails.
//! Why:
//! Podman does not start a container whose hook failed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('preparing a container', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// A panic stands for any mistake inside the work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keptInsideAPanic } from '../preparing_containers/settings_for_a_container.ts';
/// ```
use crate::preparing_containers::changing_the_settings_of_a_container::kept_inside_a_panic;

/// A panic in the work gives the fallback back and writes one line to the log.
#[test]
fn a_panic_keeps_the_old_settings() {
    let input: Vec<u8> = b"{ \"ociVersion\": \"1.2.0\" }\n".to_vec();
    let mut log: Vec<String> = Vec::new();
    let output: Option<Vec<u8>> = kept_inside_a_panic(
        || -> Option<Vec<u8>> {
            panic!("a mistake inside the hook");
        },
        None,
        &mut |line| log.push(line.to_owned()),
    );
    assert_eq!(output, None, "the caller writes the input back");
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(log[0].contains("failed inside itself"), "{log:?}");
    assert_eq!(input, b"{ \"ociVersion\": \"1.2.0\" }\n".to_vec());
}
