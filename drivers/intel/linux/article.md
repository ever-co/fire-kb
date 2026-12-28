---
id: driver.intel.linux
type: driver
title: Intel graphics driver on Linux
brief: >-
  On Linux the driver of an Intel graphics processor is part of the system: the kernel's i915 or
  xe module, its firmware, and Mesa's Vulkan driver. There is usually nothing to install for a
  Vulkan build. A SYCL build also needs Intel's Level Zero driver, a user-space package. What must
  be true, by card generation, and how that is checked.
aliases: ["i915", "xe driver", "ANV", "Mesa", "Intel Arc on Linux", "Level Zero", "compute runtime", "intel-opencl-icd", "render group"]
applies_to:
  all:
    - { fact: os.family, eq: linux }
    - { fact: "gpus[any].vendor", eq: intel }
status: active
vendor: intel
os: linux
# The driver is the kernel's own, so its version is the kernel's (specs/K15-driver-recipes-proofs
# D-K15-7). 6.2 is the kernel from which Intel calls an Arc A-series desktop card fully supported;
# the body gives the later kernels of the later generations.
backend_gates:
  - { backend: vulkan, min_driver: "6.2" }
  - { backend: sycl, min_driver: "6.2" }
detect: { present: { fact: "gpus[best].driver.kernel_module", in: [i915, xe] } }
never_when: { fact: summary.tags, has_any: [wsl2, container, vgpu, vm] }
recipes: [verify]
safety: S0
may_reboot: false
sources:
  - { url: "https://dgpu-docs.intel.com/legacy/supported-hardware/i915-driver-gpus.html", read: 2026-11-20 }
  - { url: "https://dgpu-docs.intel.com/legacy/supported-hardware/xe-driver-gpus.html", read: 2026-11-20 }
  - { url: "https://dgpu-docs.intel.com/legacy/hardware-table.html", read: 2026-11-20 }
  - { url: "https://docs.mesa3d.org/drivers/anv.html", read: 2026-11-20 }
  - { url: "https://raw.githubusercontent.com/openvinotoolkit/openvino/master/docs/articles_en/get-started/install-openvino/configurations/configurations-intel-gpu.rst", read: 2026-11-20 }
  - { url: "https://github.com/intel/compute-runtime/releases/tag/26.40.40196.8", read: 2026-11-20 }
  - { url: "https://raw.githubusercontent.com/intel/compute-runtime/master/documentation/LEGACY_PLATFORMS.md", read: 2026-11-20 }
  - { url: "https://github.com/intel/llvm/blob/sycl/sycl/doc/GetStartedGuide.md", read: 2026-11-20 }
  - { url: "https://github.com/Niko1221/Strata/blob/v0.2.16/docs/INTEL_ARC.md", read: 2026-11-20 }
reviewed: 2026-11-20
---

## What it unlocks

Vulkan, through Mesa's driver for Intel graphics. And SYCL, for a build that carries the SYCL
runtime and asks the system for the Level Zero driver: Intel's compute runtime, user-space
libraries with no kernel part. Two kernel modules exist: i915 holds the Arc A-series and the
processors' graphics up to the first Core Ultra generations, xe the Arc B-series and the newer
processors.

## When to update

Rarely, and not by a recipe here: the driver comes with the kernel. When the check says no
Intel module holds the card, the kernel is older than the card. Intel's tables give full
support from kernel 6.2 for an Arc A-series desktop card, 6.12 for the B580 and B570, 6.11 for
Lunar Lake's graphics and 6.17 for Panther Lake's. The way there is the distribution's own
newer kernel. Where SYCL does not list the card, the Level Zero driver is
missing: the distribution's package of it, or Intel's.

## When not to update

Inside WSL2, a container or a virtual machine. Never by building a kernel or a module on the
machine for a setup. A graphics processor older than the eleventh generation is not served by
the current compute runtime: its last line is a legacy one, and a newer package drops it.

## Limits

Intel's tables separate "initial" from "full" support, and an initial kernel may need a boot
option that no recipe here sets. Mesa asks for the graphics firmware from the twelfth
generation's mobile processors and the Arc A-series on. Access needs the account in the
`render` group; a change of groups holds from the next sign-in.

## Notes

The compute runtime's packages are published with a SHA-256 per file, so they can be pinned;
a recipe for them is a task of its own, class S3, and is not written yet. The check reads which
module holds the card, whether Vulkan lists it, on a card whether SYCL does, and the group.
