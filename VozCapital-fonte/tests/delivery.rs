// Standalone state machine, no AX, TCC, storage, audio or clipboard.
#[path="../src/delivery.rs"]
mod delivery;
use delivery::*;

#[test]
fn sample_commits_once() {
    let mut sample=Sample::Preview;
    assert_eq!(sample.next(true,true,true),Step::Wait);
    assert_eq!(sample.next(true,false,true),Step::Write);
    assert_eq!(sample.next(true,true,true),Step::Wait);
    assert_eq!(sample.next(true,false,true),Step::Confirmed);
    for mut stage in [Sample::Preview,Sample::Final] {
        assert_eq!(stage.next(false,true,true),Step::Stop);
    }
}

#[test]
fn private_failure_and_cancellation_recover_exactly_once() {
    for outcome in [Outcome::Rejected, Outcome::Canceled] {
        let mut draft=Delivery::default();
        assert!(!draft.sent("resultado sintético",true));
        assert!(draft.resolve(Outcome::Pending).is_none());
        assert!(draft.waiting());
        assert_eq!(draft.resolve(outcome).as_deref(),Some("resultado sintético"));
        assert!(!draft.waiting());
        assert_eq!(draft.resolve(outcome),None);
    }
    let mut draft=Delivery::default();
    assert!(draft.sent("imediato",false));
    assert!(!draft.waiting());
    assert!(!draft.sent("confirmado",true));
    assert_eq!(draft.resolve(Outcome::Confirmed),None);
    assert!(!draft.waiting());
}
