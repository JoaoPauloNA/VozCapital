#[path = "../src/electron.rs"]
mod electron;
use electron::*;
use std::cell::Cell;
struct Fake<'a> {
    same: bool,
    existing: bool,
    active: &'a Cell<Option<bool>>,
    changes: &'a Cell<usize>,
}
impl Tree for Fake<'_> {
    type Element = u8;
    fn same_target(&self) -> bool {
        self.same
    }
    fn focused(&self) -> Option<u8> {
        (self.existing || self.active.get() == Some(true)).then_some(1)
    }
    fn enabled(&self) -> Option<bool> {
        self.active.get()
    }
    fn set(&self, v: bool) -> bool {
        self.changes.set(self.changes.get() + 1);
        self.active.set(Some(v));
        true
    }
}
#[test]
fn temporary_only() {
    for (same, existing, initial, changes) in [
        (true, true, Some(false), 0),
        (true, false, Some(true), 0),
        (true, false, None, 0),
        (false, false, Some(false), 0),
        (true, false, Some(false), 2),
    ] {
        let state = Cell::new(initial);
        let n = Cell::new(0);
        let result = acquire(Fake {
            same,
            existing,
            active: &state,
            changes: &n,
        });
        assert_eq!(result.is_ok(), same && (existing || initial.is_some()));
        drop(result);
        assert_eq!(n.get(), changes);
        assert_eq!(state.get(), initial);
    }
}
