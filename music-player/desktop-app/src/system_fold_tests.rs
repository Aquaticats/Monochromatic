//! Tests of the system fold answer:
//! no system answers a fold today,
//! and the callback is told now.

use std::sync::mpsc;

use crate::fold::FoldAnswer;

#[test]
fn the_system_fold_adapter_answers_no_fold_known_at_once() {
    let (told, heard) = mpsc::channel::<FoldAnswer>();
    let _following = super::follow(move |answer| {
        let _ = told.send(answer);
    });
    assert_eq!(heard.try_recv(), Ok(FoldAnswer::NoFoldKnown));
}
