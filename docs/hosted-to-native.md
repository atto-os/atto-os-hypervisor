# KVM guest and native transition

Status: proposal for review; not an implementation or qualification claim.

Prototype a bootable guest with own page tables, privileged domain switching, interrupt handling and VirtIO. Run real AOT Atto actors in multiple protected TenantVMs. KVM is a development target, not a requirement for native AttoOS. Test hostile guest access and domain faults; distinguish guest kernel from host VMM.

Canonical vision: https://github.com/atto-os/.github/pull/5
