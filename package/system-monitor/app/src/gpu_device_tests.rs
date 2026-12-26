//! What:
//!     The controls of `gpu_device.rs`.
//!     Opening a card needs one,
//!     so that part is tested by starting the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('orderOf', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './gpu_device.ts';
/// ```
use super::*;

/// The cards of a computer with two and a program that imitates one.
fn cards() -> Vec<(String, wgpu::DeviceType)> {
    return vec![
        ("llvmpipe".to_string(), wgpu::DeviceType::Cpu),
        ("Radeon 610M".to_string(), wgpu::DeviceType::IntegratedGpu),
        ("Radeon RX 7600".to_string(), wgpu::DeviceType::DiscreteGpu),
    ];
}

/// The system's order counts,
/// except that a real card goes first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('real cards are tried in the order of the system', () => ...);
/// ```
#[test]
fn real_cards_are_tried_in_the_order_of_the_system() {
    assert_eq!(order_of(&cards(), None), [1, 2, 0]);
    assert_eq!(order_of(&cards(), Some("rx 7600")), [2]);
    assert!(order_of(&cards(), Some("GeForce")).is_empty());
    assert!(order_of(&[], None).is_empty());
}

/// A promise that is not ready at once is asked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('waiting ends with the answer', async () => ...);
/// ```
#[test]
fn waiting_ends_with_the_answer() {
    let mut asked: u32 = 0;
    let answer: &str = wait_for(std::future::poll_fn(|_context| {
        asked += 1;
        return if asked < 3 {
            Poll::Pending
        } else {
            Poll::Ready("done")
        };
    }));
    assert_eq!((answer, asked), ("done", 3));
}
