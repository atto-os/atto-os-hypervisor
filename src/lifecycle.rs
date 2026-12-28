//! VM lifecycle state machine with an explicit allowed-transition table.

use crate::pin::QemuPin;

/// The lifecycle states of a virtual machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VmState {
    /// Constructed, not yet booted.
    Created,
    /// Booted and executing vCPUs.
    Running,
    /// Suspended; vCPUs are quiesced, guest memory is retained.
    Paused,
    /// A point-in-time image was taken while paused (or is being restored).
    Snapshotted,
    /// Shut down or killed. Terminal: nothing leaves this state.
    Terminated,
}

impl VmState {
    /// Every variant, for exhaustive iteration in tests and tables.
    pub const ALL: [VmState; 5] = [
        VmState::Created,
        VmState::Running,
        VmState::Paused,
        VmState::Snapshotted,
        VmState::Terminated,
    ];

    /// The explicit allowed-transition table.
    ///
    /// | from          | allowed to                                   |
    /// |---------------|----------------------------------------------|
    /// | Created       | Running, Terminated (failed/aborted boot)     |
    /// | Running       | Paused, Terminated                            |
    /// | Paused        | Running (resume), Snapshotted, Terminated     |
    /// | Snapshotted   | Running (restore), Terminated                 |
    /// | Terminated    | — (terminal)                                  |
    pub fn allowed_transitions(self) -> &'static [VmState] {
        match self {
            VmState::Created => &[VmState::Running, VmState::Terminated],
            VmState::Running => &[VmState::Paused, VmState::Terminated],
            VmState::Paused => &[VmState::Running, VmState::Snapshotted, VmState::Terminated],
            VmState::Snapshotted => &[VmState::Running, VmState::Terminated],
            VmState::Terminated => &[],
        }
    }

    /// True when no transition leaves this state.
    pub fn is_terminal(self) -> bool {
        matches!(self, VmState::Terminated)
    }
}

/// A rejected transition: the state machine is the only authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitionError {
    pub from: VmState,
    pub to: VmState,
}

impl core::fmt::Display for TransitionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "illegal VM transition {:?} -> {:?}", self.from, self.to)
    }
}

impl std::error::Error for TransitionError {}

/// A virtual machine bound to the QEMU pin it was created under.
#[derive(Debug, Clone)]
pub struct Vm {
    id: u32,
    state: VmState,
    pin: QemuPin,
}

impl Vm {
    /// Create a VM in [`VmState::Created`], validating the QEMU pin eagerly.
    pub fn new(id: u32, pin: QemuPin) -> Result<Self, crate::pin::PinError> {
        pin.validate()?;
        Ok(Self { id, state: VmState::Created, pin })
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn state(&self) -> VmState {
        self.state
    }

    pub fn pin(&self) -> &QemuPin {
        &self.pin
    }

    /// Apply a transition iff it is in the allowed table.
    pub fn transition(&mut self, to: VmState) -> Result<(), TransitionError> {
        if self.state.allowed_transitions().contains(&to) {
            self.state = to;
            Ok(())
        } else {
            Err(TransitionError { from: self.state, to })
        }
    }

    /// Apply a path of transitions in order; fails closed on the first
    /// illegal step, leaving the VM at the last legal state.
    pub fn transition_path(&mut self, path: &[VmState]) -> Result<(), TransitionError> {
        for &to in path {
            self.transition(to)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin() -> QemuPin {
        QemuPin::new("9.1.2", "rev-1")
    }

    #[test]
    fn transition_table_is_consistent() {
        // No self-transitions, and the table only names known states.
        for s in VmState::ALL {
            for to in s.allowed_transitions() {
                assert_ne!(s, *to, "self transition {s:?}");
            }
        }
    }

    #[test]
    fn transition_path_fails_closed_midway() {
        let mut vm = Vm::new(1, pin()).unwrap();
        let err = vm
            .transition_path(&[VmState::Running, VmState::Paused, VmState::Created])
            .unwrap_err();
        assert_eq!(err.from, VmState::Paused);
        assert_eq!(vm.state(), VmState::Paused); // left at last legal state
    }
}