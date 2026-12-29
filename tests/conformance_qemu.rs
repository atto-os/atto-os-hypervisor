//! Integration: hypervisor QEMU pins against attos-conformance's
//! evidence classes.
//!
//! `EvidenceClass::QemuGuest` means "guest run under pinned QEMU".
//! A `Vm` can only be constructed under a validated `QemuPin`, so a
//! QEMU-guest receipt is only ever built for a pinned VM; an
//! unpinned VM cannot exist to be receipted.

use attos_conformance::{EvidenceClass, Outcome, Receipt};
use attos_hypervisor::{
    lifecycle::{TransitionError, Vm, VmState},
    pin::{PinError, QemuPin},
};

#[test]
fn pinned_vm_can_be_receipted_as_qemu_guest() {
    let mut vm = Vm::new(1, QemuPin::try_new("9.1.2", "rev-1").unwrap()).unwrap();
    vm.transition(VmState::Running).unwrap();
    assert_eq!(vm.state(), VmState::Running);
    assert_eq!(vm.pin().version, "9.1.2");

    let receipt = Receipt::new("vm-1", "qemu-guest", Outcome::Pass, 12, EvidenceClass::QemuGuest)
        .unwrap();
    assert!(receipt.admits());
    assert_eq!(receipt.class, EvidenceClass::QemuGuest);
}

#[test]
fn unpinned_vm_cannot_be_constructed() {
    assert_eq!(
        Vm::new(1, QemuPin::new("9.1.2", "bad rev")).unwrap_err(),
        PinError::InteriorWhitespace
    );
    assert_eq!(
        Vm::new(1, QemuPin::new("", "rev-1")).unwrap_err(),
        PinError::EmptyVersion
    );
}

#[test]
fn snapshot_state_is_only_reachable_via_pause() {
    let mut vm = Vm::new(1, QemuPin::new("9.1.2", "rev-1")).unwrap();
    assert_eq!(
        vm.transition_path(&[VmState::Running, VmState::Snapshotted]),
        Err(TransitionError {
            from: VmState::Running,
            to: VmState::Snapshotted,
        })
    );
    assert_eq!(vm.state(), VmState::Running);
    vm.transition_path(&[VmState::Paused, VmState::Snapshotted])
        .unwrap();
    assert_eq!(vm.state(), VmState::Snapshotted);
}
