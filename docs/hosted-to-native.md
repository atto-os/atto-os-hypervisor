# Plan the transition from Linux hosting to a bootable AttoOS kernel

Draft for review · [AttoOS design proposal](https://github.com/atto-os/.github/pull/5)

The first target is a Linux application hosting OresVM. The next is an independent AttoOS guest kernel. The Linux host runs a VMM using KVM. The guest kernel is the component we port to physical machines. The VMM stays on the host.

## Milestones

1. Capture a Linux baseline with two TenantVMs, an AOT actor in each, a denied cross-domain read and a successful authorized message. Record the isolation mechanism.
2. Boot a freestanding guest with a serial console, memory map, exception handlers and timer. Run one unprivileged AOT actor. Require a timer interrupt followed by a clean return to guest code.
3. Give two guest domains separate mappings. A forbidden access must fault within the offending domain while the other actor completes its next turn. Repeat with multiple virtual CPUs. One outer VM boundary alone cannot establish this result.
4. Add VirtIO storage and networking. Exercise cancellation and restart with pending I/O. Compare decisions and visible effects against the hosted baseline.
5. Boot the same kernel core through a native boot adapter. Requalify interrupts, page protection, DMA and device reset on named hardware. Keep the hosted target available.

Record source and image digests, toolchain, virtual CPU model, acceleration mode, device configuration and serial trace. Label emulated runs separately from KVM. Neither establishes a physical worst-case execution time. Treat the host and VMM as trusted for this experiment.
