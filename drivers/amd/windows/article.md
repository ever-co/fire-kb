---
id: driver.amd.windows
type: driver
title: AMD Radeon display driver on Windows
brief: >-
  AMD's display driver for Windows (the Adrenalin package) carries the Vulkan driver and its loader,
  and it is all the system needs for an engine build that brings its own ROCm runtime. What the
  builds pinned here need of it, how that is checked, and how a person updates it by hand. No
  digest of the installer could be read, so no recipe here runs it.
aliases: ["AMD driver", "Radeon driver", "Adrenalin", "AMD Software", "Radeon Software", "HIP on Windows", "ROCm on Windows"]
applies_to:
  all:
    - { fact: os.family, eq: windows }
    - { fact: "gpus[any].vendor", eq: amd }
status: active
vendor: amd
os: windows
# No maker states a floor for a backend here (specs/K15-driver-recipes-proofs D-K15-7, §4). The one
# figure with something behind it: 26.10.1 is the driver the publisher of a build pinned here
# (Strata's package for AMD cards, which carries a ROCm 10.2 runtime) reports its measurements on.
# AMD's own table lists one version, 26.11.2, as supported with ROCm 10.2, and does not call it a
# minimum. An older driver may well run the build: nothing read says where it stops.
backend_gates:
  - { backend: rocm, min_driver: "26.10.1" }
detect: { present: { fact: "gpus[best].driver.version", exists: true } }
never_when: { fact: summary.tags, has_any: [wsl2, container, vgpu, vm] }
prefer_keep_when:
  any:
    - { fact: summary.tags, has: laptop }
    - { fact: os.is_cloud, eq: true }
recipes: [verify]
safety: S0
may_reboot: false
sources:
  - { url: "https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html", read: 2026-11-20 }
  - { url: "https://rocm.docs.amd.com/en/latest/about/release-notes.html", read: 2026-11-20 }
  - { url: "https://rocm.docs.amd.com/en/latest/install/rocm.html", read: 2026-11-20 }
  - { url: "https://drivers.amd.com/relnotes/command-line-installation.pdf", read: 2026-11-20 }
  - { url: "https://www.khronos.org/conformance/adopters/conformant-products/vulkan", read: 2026-11-20 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/AMD_HIP.md", read: 2026-11-20 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/STRIX_HALO_WINDOWS.md", read: 2026-11-20 }
reviewed: 2026-11-20
---

## What it unlocks

Vulkan on a Radeon card or a Ryzen processor's graphics: the current drivers are listed as
conformant to Vulkan 1.4, and the Vulkan builds pinned here need 1.2. And the vendor's compute
path for a build that carries its own ROCm runtime: such a build needs the display driver and
nothing else installed. AMD lists ROCm 10.2 on Windows for the RX 9000 and RX 7000 desktop
cards, the PRO cards of those families and recent Ryzen processors' graphics, on Windows 11.

## When to update

When the check says no driver answers or Vulkan does not list the card, and a person agrees. By
hand: on AMD's driver page choose the card, take the package offered for it, run it; restart
when it asks. Where a build for AMD's compute path fails to start on an old driver, the driver
its publisher measured on, or the one AMD lists with ROCm 10.2, is the one to reach.

## When not to update

Inside WSL2, a container or a virtual machine. On a laptop: the computer maker's driver carries
the switching between its two graphics processors, and a generic package replaces it. On a
cloud machine. Where driver changes were declined.

## Limits

No recipe installs this driver. AMD's driver pages could not be read by an automated reader on
the day this was written, and no digest of the installer was seen, so nothing can be pinned.
Unattended switches are documented only for the workstation package of 2019. No source states
the oldest driver a build with its own ROCm runtime runs on.

## Notes

A card the compute path does not list is served by the Vulkan build. An override that makes a
card pass for another is no way round the list: on Linux it has frozen machines
(`fix.amd-gfx-override-freeze`).
