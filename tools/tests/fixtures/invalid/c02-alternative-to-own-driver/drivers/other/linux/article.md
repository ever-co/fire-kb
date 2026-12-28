---
# Synthetic test fixture (not KB content): a driver whose update recipe is S3.
id: driver.other.linux
type: driver
title: Example driver on Linux
brief: A synthetic driver used only by the KB tools' tests; a recent version unlocks the Vulkan backend.
sources:
  - { url: "https://example.org/driver", read: 2026-11-01 }
reviewed: 2026-11-01
vendor: other
os: linux
backend_gates:
  - { backend: vulkan, min_driver: "1.0" }
detect: { present: { fact: "gpus[best].driver.version", exists: true } }
never_when: { fact: summary.tags, has_any: [container, wsl2] }
recipes: [update, verify]
safety: S3
may_reboot: false
---

## What it unlocks

The Vulkan backend, from version 1.0 on.
