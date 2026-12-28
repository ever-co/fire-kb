---
id: driver.nvidia.linux
type: driver
title: NVIDIA driver on Linux
brief: >-
  NVIDIA's driver on Linux is a kernel module and user-space libraries that must be of one version.
  A distribution packages it its own way, and the kernel module has to match the running kernel and,
  under Secure Boot, be signed with a key the machine trusts. Which driver each CUDA build needs,
  how that is checked, and what a person does on each distribution. No recipe here installs it.
aliases: ["NVIDIA driver", "nvidia-smi", "nvidia-open", "nvidia-driver package", "ubuntu-drivers", "DKMS", "nouveau", "open kernel modules", "proprietary kernel modules"]
applies_to:
  all:
    - { fact: os.family, eq: linux }
    - { fact: "gpus[any].vendor", eq: nvidia }
status: active
vendor: nvidia
os: linux
# The driver from which a backend exists (specs/K15-driver-recipes-proofs D-K15-7). CUDA 13: the row
# NVIDIA prints for 13.0 on Linux. CUDA 12: the Linux archives pinned here are built with 12.8, whose
# first row is 570.26 (no row is printed for 12.8.2). A build's own condition says more: the CUDA
# 13.5 builds ask the driver for CUDA 13.5, which is the 620 branch.
backend_gates:
  - { backend: cuda13, min_driver: "580.65.06", min_compute_capability: "7.5" }
  - { backend: cuda12, min_driver: "570.26" }
detect: { present: { fact: "gpus[best].driver.kernel_module", eq: nvidia } }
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
  - { url: "https://download.nvidia.com/XFree86/Linux-x86_64/620.70.06/README/kernel_open.html", read: 2026-11-20 }
  - { url: "https://download.nvidia.com/XFree86/Linux-x86_64/620.70.06/README/commonproblems.html", read: 2026-11-20 }
  - { url: "https://nvidia.custhelp.com/app/answers/detail/a_id/3142", read: 2026-11-20 }
  - { url: "https://ubuntu.com/server/docs/how-to/graphics/install-nvidia-drivers/", read: 2026-11-20 }
  - { url: "https://api.launchpad.net/1.0/ubuntu/+archive/primary?ws.op=getPublishedSources&source_name=nvidia-graphics-drivers-580&exact_match=true&status=Published", read: 2026-11-20 }
  - { url: "https://wiki.debian.org/NvidiaGraphicsDrivers", read: 2026-11-20 }
  - { url: "https://wiki.debian.org/SecureBoot", read: 2026-11-20 }
  - { url: "https://docs.nvidia.com/datacenter/tesla/driver-installation-guide/fedora.html", read: 2026-11-20 }
  - { url: "https://docs.nvidia.com/datacenter/tesla/driver-installation-guide/red-hat-enterprise-linux.html", read: 2026-11-20 }
  - { url: "https://www.redhat.com/en/blog/introducing-new-and-simplified-ai-accelerator-driver-experience-rhel", read: 2026-11-20 }
reviewed: 2026-11-20
---

## What it unlocks

CUDA and Vulkan on an NVIDIA card. CUDA 13 from driver 580.65.06 on a card of compute capability
7.5 or newer; the CUDA 13.5 builds pinned here ask the driver itself for CUDA 13.5, the 620
branch. The CUDA 12 builds for Linux are built with 12.8 and need 570.26. There are two kernel
modules: the open one is the only one for the newest generation and the default, the proprietary
one serves the four generations before it, and cards older than those stay on the 580 branch.

## When to update

When the check says the driver is missing or older than the card's build needs, and a person
agrees. On Ubuntu, with the distribution's own driver tool: it picks a branch, and under Secure
Boot only modules built and signed for the running kernel. On Debian, after enabling the
components that hold the driver. On Fedora, and on Red Hat's system before 10.1, from NVIDIA's
own repository; from 10.1, modules Red Hat builds and signs, in a repository to enable. Restart.

## When not to update

Inside WSL2: the Windows host's driver is mapped in, and a Linux driver installed there hides it.
In a container or a virtual machine. On a cloud machine, whose image carries its provider's
driver. Where driver changes were declined. Never from the maker's installer file where the
distribution packages the driver: the next kernel update leaves that module behind.

## Limits

No recipe installs this driver. A distribution moves its driver packages with every update and
builds the modules again for every kernel, so a stated version does not hold, and Debian's
newest release carries a branch below what the CUDA 12.8 and 13 builds need. A module built on
the machine is not signed with the distribution's key: under Secure Boot it loads only after
its key is enrolled at the next start, at the machine's own screen.

## Notes

After an update the new libraries sit beside the old loaded module until a restart, and every
tool reports a version mismatch: `fix.nvidia-driver-library-mismatch`. Only one driver holds a
card: where the open-source `nouveau` module holds it, it is set aside first (Debian's packages
do that themselves), and that too needs a restart.
