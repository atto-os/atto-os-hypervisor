# VM lifecycle contract

Status: foundation crate (`attos-hypervisor` 0.1.0), zero external
dependencies, std only. This document describes the module contract and,
honestly, what is and is not proven yet.

## States

| State | Meaning |
|---|---|
| `Created` | Constructed, not yet booted. |
| `Running` | Booted; vCPUs executing. |
| `Paused` | Suspended; vCPUs quiesced, guest memory retained. |
| `Snapshotted` | Point-in-time image taken (or being restored). |
| `Terminated` | Shut down or killed. **Terminal.** |

## Allowed transitions (explicit table)

| from | allowed to |
|---|---|
| `Created` | `Running`, `Terminated` (aborted/failed boot) |
| `Running` | `Paused`, `Terminated` |
| `Paused` | `Running` (resume), `Snapshotted`, `Terminated` |
| `Snapshotted` | `Running` (restore), `Terminated` |
| `Terminated` | — (terminal) |

The table lives in code (`VmState::allowed_transitions`) and is the sole
authority: `Vm::transition` succeeds if and only if the target is in the
table. A rejected transition returns `TransitionError { from, to }` and
leaves the VM unchanged — no partial application. `transition_path` applies a
sequence of steps and fails closed on the first illegal step.

## QEMU pin records

Every `Vm` carries a `QemuPin { version, commit }` captured at construction:

- The pin is validated eagerly; an empty field or interior whitespace fails
  VM creation (`PinError`). Fail-closed, never a defaulted pin.
- Pins are value-comparable (`PartialEq`), so a snapshot/restore record can
  assert the restoring hypervisor matches the creating one.

## What is tested

- **Every allowed transition** succeeds (exhaustive over all 25
  `(from, to)` pairs: succeeds iff in table).
- **Every illegal transition** is rejected with a correct error and no state
  change.
- Full documented lifecycle `Created→Running→Paused→Snapshotted→Running→
  Terminated`, plus snapshot-restore and abort paths.
- Pin validation: empty version, empty commit, interior whitespace,
  value equality; invalid pin fails `Vm::new`.
- All five states are reachable from `Created` along the table;
  `Terminated` is the only terminal state.
- `transition_path` fails closed mid-path and leaves the last legal state.

## What is NOT yet proven (scope notes)

- This is a **model** of the lifecycle, not a hypervisor. There is no KVM,
  no vCPU, no guest memory — the state machine is pure data.
- No QEMU is invoked yet: the pin is *recorded*, not *verified against a
  running process*. Verifying that a live QEMU build matches the recorded
  pin is future work (see issues).
- No snapshot/restore e2e: "restore" is modeled as a `Snapshotted→Running`
  transition, not an actual memory-image reload.
- Concurrency, timing, and crash semantics (e.g. what state a VM is in
  after a host crash mid-transition) are out of scope for 0.1.0.

Model checks are not implementation proofs: the table is exhaustive by
construction, but its correctness as a *policy* is a design decision that
future conformance work should validate against real QEMU behavior.