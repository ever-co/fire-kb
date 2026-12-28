---
id: driver.amd.linux
type: driver
title: AMD Radeon driver on Linux
brief: >-
  On Linux the driver of a Radeon card is part of the system: the kernel's amdgpu module, the
  firmware files it loads, and Mesa's Vulkan driver. There is usually nothing to install. What
  must be true for the Vulkan builds and for the builds that carry their own ROCm runtime, and how
  that is checked: a kernel that knows the card, Vulkan listing it, and access to the device.
aliases: ["amdgpu", "RADV", "Mesa", "Radeon on Linux", "amdgpu-dkms", "render group", "kfd"]
applies_to:
  all:
    - { fact: os.family, eq: linux }
    - { fact: "gpus[any].vendor", eq: amd }
status: active
vendor: amd
os: linux
# The driver is the kernel's own, so its version is the kernel's (specs/K15-driver-recipes-proofs
# D-K15-7). 6.8 is the oldest kernel with the kernel's own numbering that AMD's table lists for
# Radeon cards with ROCm 10.2 (Ubuntu 22.04's); a Red Hat kernel carries the driver under an older
# number. A build's own condition says more: the RX 9070 family needs 6.8 by its engine's own
# documentation, and a large-memory Ryzen processor a far newer kernel by AMD's.
backend_gates:
  - { backend: rocm, min_driver: "6.8" }
detect: { present: { fact: "gpus[best].driver.kernel_module", eq: amdgpu } }
never_when: { fact: summary.tags, has_any: [wsl2, container, vgpu, vm] }
recipes: [verify]
safety: S0
may_reboot: false
sources:
  - { url: "https://rocm.docs.amd.com/en/latest/about/release-notes.html", read: 2026-11-20 }
  - { url: "https://rocm.docs.amd.com/en/latest/install/rocm.html", read: 2026-11-20 }
  - { url: "https://rocm.docs.amd.com/en/latest/how-to/system-optimization/strixhalo.html", read: 2026-11-20 }
  - { url: "https://docs.kernel.org/gpu/amdgpu/amd-hardware-list-info.html", read: 2026-11-20 }
  - { url: "https://docs.mesa3d.org/drivers/radv.html", read: 2026-11-20 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/AMD_HIP.md", read: 2026-11-20 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/DOCKER.md", read: 2026-11-20 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/STRIX_HALO.md", read: 2026-11-20 }
reviewed: 2026-11-20
---

## What it unlocks

Vulkan, through Mesa's driver for Radeon cards, which serves every card the kernel module does
and gives Vulkan 1.4 on all but the oldest. And the vendor's compute path for a build that
carries its own ROCm runtime: it needs the kernel module, the compute device node, and an
account allowed to open it. AMD's own ROCm install adds a packaged kernel driver for desktop
cards; a build that brings its runtime does not need that package.

## When to update

Rarely, and not by a recipe here: the driver comes with the kernel. When the check says the
kernel module does not hold the card, the kernel is older than the card: the RX 9070 family
needs kernel 6.8 by its engine's documentation, a large-memory Ryzen processor 6.18 or its
distribution's enabled kernel by AMD's. The way there is the distribution's own newer kernel.
When Vulkan does not list the card, Mesa's Vulkan driver package is missing.

## When not to update

Inside WSL2, a container or a virtual machine. Never by building a kernel or a module on the
machine for a setup: a module nobody signed does not load under Secure Boot, and a kernel
change is the distribution's to make.

## Limits

Neither AMD nor the kernel's documentation states the first kernel for a card; the figures
above are an engine's and a guide of AMD's for one processor. No firmware version is stated
anywhere read. Access needs the account in the `render` group, and AMD names `video` too; a
change of groups holds from the next sign-in.

## Notes

The check reads which module holds the card, whether Vulkan lists it and whether the account is
in `render`. It cannot read the ROCm a machine has or whether the compute device opens. An
override that makes a card pass for another has frozen machines: `fix.amd-gfx-override-freeze`.
