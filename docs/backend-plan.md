# Full-system deterministic testing backend plan

Start with QEMU TCG and its documented instruction-count / record-replay facilities, not a new hardware hypervisor. See https://www.qemu.org/docs/master/system/replay.html . Pin QEMU version, machine, CPU, firmware, devices, image hash and configuration. Begin single-vCPU; multi-vCPU replay is unsupported until demonstrated. Keep network/storage inputs isolated from live host nondeterminism. No production networking or real device passthrough in replay runs.

Acceptance: independently record and replay a boot image and compare guest markers and canonical event evidence; reject mismatched image/configuration. Preserve logs on mismatch. An actual Atto-generated guest is required for compiler support; a Rust bootstrap is a distinct milestone. No claim of instruction-accurate physical time or hard real-time certification.

Snapshot branching is a later capability: validate device state, pending events and trace position; label unsupported devices explicitly. Keep runner interfaces in atto-os-dst and deterministic event contract in atto-os-spec.
