//! What:
//! Reading the port out of the address of the service.
//! Why:
//! A wrong port would lead the door to a program of the computer that is not the service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the port of the service', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// Every test reads one address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { portIn } from './port_of_the_service.ts';
/// ```
use super::port_in;

/// The usual address gives its port,
/// and an address without one is refused.
#[test]
fn the_port_comes_out_of_the_address() {
    assert_eq!(port_in("127.0.0.1:4242").expect("has a port"), 4242);
    assert_eq!(port_in("[::1]:4000").expect("has a port"), 4000);
    assert!(port_in("127.0.0.1").is_err());
    assert!(port_in("127.0.0.1:not-a-number").is_err());
}
