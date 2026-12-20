//! Integration tests exercising the public API of `attos-hypervisor`.

use attos_hypervisor::{PinError, QemuPin, TransitionError, Vm, VmState};

#[test]
fn full_lifecycle_via_public_api() {
    let pin = QemuPin::new("9.1.2", "v9.1.2-atto-os-1");
    let mut vm = Vm::new(101, pin.clone()).unwrap();
    assert_eq!(vm.state(), VmState::Created);

    vm.transition(VmState::Running).unwrap();
    vm.transition(VmState::Paused).unwrap();
    vm.transition(VmState::Snapshotted).unwrap();
    // Restore from the snapshot.
    vm.transition(VmState::Running).unwrap();
    vm.transition(VmState::Terminated).unwrap();

    assert_eq!(vm.state(), VmState::Terminated);
    assert_eq!(vm.pin(), &pin);
}

#[test]
fn illegal_transition_reports_both_states() {
    let mut vm = Vm::new(1, QemuPin::try_new("9.1.2", "r").unwrap()).unwrap();
    let err: TransitionError = vm.transition(VmState::Snapshotted).unwrap_err();
    assert_eq!(err.from, VmState::Created);
    assert_eq!(err.to, VmState::Snapshotted);
    // State is unchanged after a rejected transition.
    assert_eq!(vm.state(), VmState::Created);
}

#[test]
fn created_may_terminate_directly() {
    let mut vm = Vm::new(2, QemuPin::try_new("9.1.2", "r").unwrap()).unwrap();
    vm.transition(VmState::Terminated).unwrap();
    assert!(vm.state().is_terminal());
}

#[test]
fn invalid_pin_fails_vm_creation() {
    let bad = QemuPin::new("", "");
    match Vm::new(3, bad) {
        Err(PinError::EmptyVersion) => {}
        other => panic!("expected EmptyVersion, got {other:?}"),
    }
}

#[test]
fn transition_path_helper() {
    let mut vm = Vm::new(4, QemuPin::try_new("9.1.2", "r").unwrap()).unwrap();
    vm.transition_path(&[VmState::Running, VmState::Paused, VmState::Snapshotted])
        .unwrap();
    assert_eq!(vm.state(), VmState::Snapshotted);

    let err = vm
        .transition_path(&[VmState::Snapshotted, VmState::Paused])
        .unwrap_err();
    assert_eq!(err.from, VmState::Snapshotted);
    assert_eq!(vm.state(), VmState::Snapshotted);
}

#[test]
fn every_state_reachable_and_exhaustive_table() {
    // Each of the five states is reachable from Created along the table.
    let mut seen = vec![VmState::Created];
    let mut frontier = vec![VmState::Created];
    while let Some(s) = frontier.pop() {
        for to in s.allowed_transitions() {
            if !seen.contains(to) {
                seen.push(*to);
                frontier.push(*to);
            }
        }
    }
    for s in VmState::ALL {
        assert!(seen.contains(&s), "{s:?} unreachable from Created");
    }
}