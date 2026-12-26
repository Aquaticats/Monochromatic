//! One-drop helper for the drop target tests.

/// Imports what the tests of the drop target import.
/// What:
///     `super::*` is every name the parent file knows:
///     the drop target under test,
///     its fake data object and the COM types of its `Drop` call.
/// Why:
///     This helper was cut out of that file and builds the same call,
///     so it needs the same names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as dropTargetTests from './drop_target_tests';
/// ```
use super::*;

/// What:
///     `drop_once` creates one COM drop target,
///     calls its `Drop` with a fake data object holding `paths`,
///     and returns the one delivered path list.
///     `paths` is each dropped path's exact UTF-16 units.
/// Why:
///     Every test checks the whole COM drop path,
///     including the one-call delivery and effect answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dropOnce(paths: number[][]): string[] { ... }
/// ```
pub(super) fn drop_once(paths: Vec<Vec<u16>>) -> Vec<PathBuf> {
    // What:     `sender` and `receiver` carry the one delivered list from the callback.
    // Why:      The test checks what the drop target handed on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [sender, receiver] = messageChannel<string[]>();
    // ```
    let (sender, receiver) = mpsc::channel::<Vec<PathBuf>>();
    // What:     `shared_sender` makes the channel sender Sync for the delivery callback.
    // Why:      `DropDeliver` requires a callback shareable across threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sharedSender = { send: sender.send };
    // ```
    let shared_sender = Mutex::new(sender);
    // What:     `deliver` is the callback the drop target invokes with the path list.
    // Why:      It sends the list to the test thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deliver: DropDeliver = (paths) => sharedSender.send(paths);
    // ```
    let deliver: DropDeliver = Arc::new(move |delivered_paths| {
        // What:     Locks the shared sender for this call.
        // Why:      The mutex satisfies `Sync`; COM calls arrive synchronously here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const locked = sharedSender.lock();
        // ```
        let locked = shared_sender
            .lock()
            .expect("the test sender lock is healthy");
        // What:     Sends the delivered list to the test.
        // Why:      The test compares the exact paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // locked.send(paths);
        // ```
        let _ = locked.send(delivered_paths);
    });
    // What:     `target` is the COM drop target object under test.
    // Why:      Calling its interface method exercises the generated COM vtable and Drop handler.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target: IDropTarget = new DropTarget(deliver);
    // ```
    let target: IDropTarget = DropTarget {
        deliver,
    }
    .into();
    // What:     `data` is a COM data object holding the fixture paths.
    // Why:      Drop reads its CF_HDROP medium exactly as it reads Explorer's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const data: IDataObject = new FakeDropData(paths);
    // ```
    let data: IDataObject = FakeDropData {
        paths,
    }
    .into();
    // What:     `effect` starts as a copy effect and receives Drop's answer.
    // Why:      The test checks the target answered DROPEFFECT_COPY.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let effect = DROPEFFECT_COPY;
    // ```
    let mut effect: DROPEFFECT = DROPEFFECT_COPY;
    // What:     Calls IDropTarget::Drop once with the whole fake data object.
    // Why:      This is the one call Explorer makes for a whole selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // target.Drop(data, 0, {x: 0, y: 0}, effectRef);
    // ```
    // SAFETY: all COM objects and the effect slot live through the call.
    let dropped = unsafe {
        target.Drop(
            &data,
            MODIFIERKEYS_FLAGS(0),
            POINTL {
                x: 0,
                y: 0,
            },
            &mut effect,
        )
    };
    dropped.expect("the drop is accepted");
    assert_eq!(effect, DROPEFFECT_COPY, "the target asks for a copy effect");
    // What:     Returns the one delivered path list.
    // Why:      The test compares its exact order and units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return receiver.receiveWithin(5s);
    // ```
    return receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the drop delivers exactly one list");
}
