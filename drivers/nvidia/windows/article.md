---
id: driver.nvidia.windows
type: driver
title: NVIDIA display driver on Windows
brief: >-
  NVIDIA's display driver for Windows carries all an engine build needs of the system: the CUDA
  driver, the Vulkan driver and its loader. The engines bring their own runtime libraries. Which
  driver each CUDA build needs, how that is checked, and how a person updates it by hand. NVIDIA
  publishes no digest for the installer, so no recipe here runs it.
aliases: ["NVIDIA driver", "GeForce driver", "Game Ready driver", "Studio driver", "DCH driver", "nvidia-smi", "CUDA driver version"]
applies_to:
  all:
    - { fact: os.family, eq: windows }
    - { fact: "gpus[any].vendor", eq: nvidia }
status: active
vendor: nvidia
os: windows
# The driver from which a backend exists (specs/K15-driver-recipes-proofs D-K15-7). CUDA 13: NVIDIA's
# table of drivers that run any 13.x program, which has no column per system. CUDA 12: the toolkit
# the Windows archives pinned here carry is 12.4 Update 1, whose row is 551.78. A build's own
# condition says more: the CUDA 13.5 builds ask the driver for CUDA 13.5, which is the 620 branch.
backend_gates:
  - { backend: cuda13, min_driver: "580", min_compute_capability: "7.5" }
  - { backend: cuda12, min_driver: "551.78" }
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
  - { url: "https://docs.nvidia.com/cuda/cuda-toolkit-release-notes/index.html", read: 2026-11-20 }
  - { url: "https://docs.nvidia.com/cuda/archive/13.0.0/cuda-toolkit-release-notes/index.html", read: 2026-11-20 }
  - { url: "https://docs.nvidia.com/deploy/cuda-compatibility/index.html", read: 2026-11-15 }
  - { url: "https://docs.nvidia.com/datacenter/tesla/driver-installation-guide/windows.html", read: 2026-11-20 }
  - { url: "https://nvidia.custhelp.com/app/answers/detail/a_id/4777", read: 2026-11-20 }
  - { url: "https://nvidia.custhelp.com/app/answers/detail/a_id/2085", read: 2026-11-20 }
  - { url: "https://nvidia.custhelp.com/app/answers/detail/a_id/5676", read: 2026-11-20 }
  - { url: "https://nvidia.custhelp.com/app/answers/detail/a_id/5706", read: 2026-11-20 }
  # The maker's driver lookup: a version, a size and an address per driver, and no digest.
  - { url: "https://gfwsl.geforce.com/services_toolkit/services/com/nvidia/services/AjaxDriverService.php?func=DriverManualLookup&psid=127&pfid=995&osID=135&languageCode=1033&beta=0&isWHQL=1&dltype=-1&dch=1&upCRD=0&qnf=0&sort1=0&numberOfResults=3", read: 2026-11-20 }
reviewed: 2026-11-20
---

## What it unlocks

CUDA and Vulkan on an NVIDIA card. Any CUDA 13 program runs from driver 580 on, on a card of
compute capability 7.5 or newer; CUDA 13 left older cards. The CUDA 13.5 builds pinned here also
carry code the driver compiles when it loads, so they ask the driver itself which CUDA it
supports: 13.5 is the 620 branch. The CUDA 12 builds for Windows carry the 12.4 runtime and need
551.78. The Vulkan builds ask only that the loader lists the card.

## When to update

When the check says the driver is older than the build the card could use, and a person agrees.
By hand: on NVIDIA's driver page choose the card and Windows, take the newest driver offered,
run it and choose the driver alone; restart when it asks. The current packaging (DCH) installs
over the older one (Standard), and only DCH is offered for current cards.

## When not to update

Inside WSL2, a container or a virtual machine: the driver there is the host's. On a laptop, whose
maker's driver comes first by NVIDIA's own advice, and on a cloud machine. Where driver changes
were declined. When the card is older than compute capability 7.5: its last branch is 580, which
serves the CUDA 12 builds, and no newer driver will take it.

## Limits

NVIDIA publishes the installer's address and size and no digest, so it cannot be pinned and no
recipe runs it. An update is not undone by Fire: Windows keeps the driver before it, and a person
returns to it in the device manager. Until a restart the old driver may still be the one loaded.

## Notes

The unattended switches and the exit codes (0, and 1 for "restart needed") are documented for the
package's own setup program, not for the downloaded file that holds it. A driver below what a
build needs never stops a setup: the Vulkan build or the processor build is planned instead.
