//! # attos-hypervisor
//!
//! Foundation crate for the AttoOS deterministic hypervisor: a VM lifecycle
//! state machine with an explicit allowed-transition table, plus QEMU pin
//! records so every VM is bound to the exact hypervisor build that created it.
//!
//! Zero external dependencies; std only, offline-safe.
//!
//! ## Contract summary
//!
//! - A VM starts in [`VmState::Created`] and may only move along transitions
//!   listed in [`VmState::allowed_transitions`]. Anything else is a
//!   [`TransitionError`], never a silent coercion.
//! - [`VmState::Terminated`] is terminal: no transitions leave it.
//! - A [`Vm`] carries a [`QemuPin`] captured at construction. The pin is
//!   validated eagerly; an invalid pin fails VM creation (fail-closed).
//!
//! See `docs/VM-LIFECYCLE.md` for the full contract and scope notes.

pub mod lifecycle;
pub mod pin;

pub use lifecycle::{TransitionError, Vm, VmState};
pub use pin::{PinError, QemuPin};

#[cfg(test)]
mod tests {
    use super::*;

    fn pin() -> QemuPin {
        QemuPin::new("9.1.2", "v9.1.2-atto-os-1")
    }

    #[test]
    fn vm_is_created_in_created_state() {
        let vm = Vm::new(1, pin()).expect("valid pin");
        assert_eq!(vm.state(), VmState::Created);
        assert_eq!(vm.id(), 1);
        assert_eq!(vm.pin(), &pin());
    }

    #[test]
    fn vm_rejects_invalid_pin_at_creation() {
        let bad = QemuPin::new("", "abc");
        assert!(Vm::new(1, bad).is_err());
        let bad2 = QemuPin::new("9.1.2", "   ");
        assert!(Vm::new(2, bad2).is_err());
    }

    #[test]
    fn every_allowed_transition_succeeds() {
        // Walk the full documented lifecycle:
        // Created -> Running -> Paused -> Snapshotted -> Running -> Terminated
        let mut vm = Vm::new(1, pin()).unwrap();
        for to in [
            VmState::Running,
            VmState::Paused,
            VmState::Snapshotted,
            VmState::Running,
            VmState::Terminated,
        ] {
            vm.transition(to).unwrap_or_else(|e| panic!("{e:?}"));
        }
        assert_eq!(vm.state(), VmState::Terminated);
    }

    /// Path of transitions that puts a fresh VM into `state`.
    fn path_to(state: VmState) -> &'static [VmState] {
        match state {
            VmState::Created => &[],
            VmState::Running => &[VmState::Running],
            VmState::Paused => &[VmState::Running, VmState::Paused],
            VmState::Snapshotted => &[VmState::Running, VmState::Paused, VmState::Snapshotted],
            VmState::Terminated => &[VmState::Running, VmState::Terminated],
        }
    }

    #[test]
    fn transition_succeeds_iff_in_allowed_table() {
        // Exhaustive: for every (from, to) pair, the transition succeeds
        // exactly when `to` is in `from.allowed_transitions()`.
        for from in VmState::ALL {
            for to in VmState::ALL {
                let mut vm = Vm::new(7, pin()).unwrap();
                vm.transition_path(path_to(from)).unwrap();
                assert_eq!(vm.state(), from);
                let in_table = from.allowed_transitions().contains(&to);
                let result = vm.transition(to);
                assert_eq!(
                    result.is_ok(),
                    in_table,
                    "{from:?} -> {to:?}: in_table={in_table}"
                );
                if in_table {
                    assert_eq!(vm.state(), to);
                } else {
                    assert_eq!(vm.state(), from); // unchanged on rejection
                }
            }
        }
    }

    #[test]
    fn created_cannot_pause_or_snapshot_directly() {
        let mut vm = Vm::new(3, pin()).unwrap();
        for to in [VmState::Paused, VmState::Snapshotted] {
            match vm.transition(to) {
                Err(e) => {
                    assert_eq!(e.from, VmState::Created);
                    assert_eq!(e.to, to);
                }
                Ok(()) => unreachable!("Created -> {to:?} should be illegal"),
            }
            assert_eq!(vm.state(), VmState::Created);
        }
        // But Created -> Terminated (aborted boot) is legal.
        vm.transition(VmState::Terminated).unwrap();
    }

    #[test]
    fn running_cannot_snapshot_without_pausing_first() {
        let mut vm = Vm::new(4, pin()).unwrap();
        vm.transition(VmState::Running).unwrap();
        assert!(matches!(
            vm.transition(VmState::Snapshotted),
            Err(TransitionError { .. })
        ));
    }

    #[test]
    fn terminated_is_terminal() {
        let mut vm = Vm::new(5, pin()).unwrap();
        vm.transition(VmState::Running).unwrap();
        vm.transition(VmState::Terminated).unwrap();
        for to in VmState::ALL {
            assert!(vm.transition(to).is_err(), "Terminated -> {to:?}");
        }
        assert!(VmState::Terminated.is_terminal());
        assert!(!VmState::Running.is_terminal());
    }

    #[test]
    fn snapshot_restore_returns_to_running() {
        let mut vm = Vm::new(6, pin()).unwrap();
        vm.transition(VmState::Running).unwrap();
        vm.transition(VmState::Paused).unwrap();
        vm.transition(VmState::Snapshotted).unwrap();
        // Restore from the snapshot.
        vm.transition(VmState::Running).unwrap();
        assert_eq!(vm.state(), VmState::Running);
    }

    #[test]
    fn state_all_covers_every_variant() {
        assert_eq!(VmState::ALL.len(), 5);
        for s in VmState::ALL {
            // Every state's allowed list contains only valid states (trivially
            // true by construction, but guards the table against typos).
            for to in s.allowed_transitions() {
                assert!(VmState::ALL.contains(to));
            }
        }
    }
}