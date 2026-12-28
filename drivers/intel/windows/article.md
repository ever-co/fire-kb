---
id: driver.intel.windows
type: driver
title: Intel graphics driver on Windows
brief: >-
  Intel's graphics driver for Windows carries the Vulkan driver and its loader for Arc cards and
  for the graphics of Core Ultra and Core processors. Which package covers which hardware, how the
  driver is checked, and how a person updates it by hand. Intel prints a SHA-512 for the installer
  and no SHA-256, so it cannot be pinned yet and no recipe here runs it.
aliases: ["Intel graphics driver", "Intel Arc driver", "Arc Graphics driver", "Iris Xe driver", "gfx_win", "Intel Driver and Support Assistant"]
applies_to:
  all:
    - { fact: os.family, eq: windows }
    - { fact: "gpus[any].vendor", eq: intel }
status: active
vendor: intel
os: windows
# The one figure Intel's documentation ties to a backend on Windows (specs/K15-driver-recipes-proofs
# D-K15-7): the host driver from which its inference toolkit reaches the graphics processor from
# inside WSL2. For Windows itself the same document states no minimum, and nothing ties a driver
# version to a Vulkan version; the Vulkan builds ask the loader's own listing of the card.
backend_gates:
  - { backend: openvino, min_driver: "30.0.100.9955" }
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
  - { url: "https://www.intel.com/content/www/us/en/download/785597/intel-arc-iris-xe-graphics-windows.html", read: 2026-11-20 }
  - { url: "https://www.intel.com/content/www/us/en/download/864990/intel-11th-14th-gen-processor-graphics-windows.html", read: 2026-11-20 }
  - { url: "https://www.intel.com/content/www/us/en/support/articles/000006773/graphics.html", read: 2026-11-20 }
  - { url: "https://www.intel.com/content/www/us/en/support/articles/000091180/graphics.html", read: 2026-11-20 }
  - { url: "https://www.intel.com/content/www/us/en/support/articles/000005469/graphics.html", read: 2026-11-20 }
  - { url: "https://www.intel.com/content/www/us/en/support/articles/000005598/graphics.html", read: 2026-11-20 }
  - { url: "https://www.intel.com/content/www/us/en/support/articles/000008628/graphics.html", read: 2026-11-20 }
  - { url: "https://www.intel.com/content/www/us/en/support/articles/000005524/graphics.html", read: 2026-11-20 }
  - { url: "https://raw.githubusercontent.com/openvinotoolkit/openvino/master/docs/articles_en/get-started/install-openvino/configurations/configurations-intel-gpu.rst", read: 2026-11-20 }
reviewed: 2026-11-20
---

## What it unlocks

Vulkan on an Arc card and on the graphics of a Core Ultra or Core processor: Intel lists Vulkan
1.3 for these, and the Vulkan builds pinned here need 1.2. One package covers the Arc cards and
Core Ultra; the processors of the 11th to 14th generation have a package of their own, kept in
a legacy support model; older ones have older packages. Intel's inference toolkit reaches the
graphics processor from inside WSL2 from host driver 30.0.100.9955 on.

## When to update

When the check says no driver answers or Vulkan does not list the card, and a person agrees. By
hand: on Intel's download page for the package that covers the hardware, take the installer,
run it; restart when it asks. Intel's own update assistant does the same and chooses the
package.

## When not to update

Inside WSL2, a container or a virtual machine. On a computer whose maker customised the driver,
which is most laptops: Intel says its generic driver overwrites that one, and its installer can
refuse with a notice that the driver is not validated for the computer. On a cloud machine.
Where driver changes were declined.

## Limits

No recipe installs this driver. Intel prints the installer's SHA-512 and no SHA-256, and a pin
here is a SHA-256. One unattended example is documented and no list of switches; its overwrite
switch is the one that would replace a newer or customised driver, which nothing here may do.
An update is not undone by Fire: Intel documents the device manager's roll-back and removal.

## Notes

The installer's exit codes are documented: 0 for done, 2 and 14 for a restart, others for a
refusal. A driver that does not list the card for Vulkan never stops a setup: the processor
build is planned instead.
