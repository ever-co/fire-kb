---
id: guide.llama-cpp-devices
type: guide
title: How llama.cpp numbers and selects devices
brief: >-
  Each llama.cpp backend numbers its devices in an order of its own, so a plan's stable device id
  has to be mapped to the engine's device name or selector at start. Per backend at the pinned
  build: the order, the name, the identifier the engine exposes and how one device is selected.
aliases: ["device order", "which GPU", "select GPU", "device index", "--device", "CUDA_VISIBLE_DEVICES", "GGML_VK_VISIBLE_DEVICES", "Vulkan0", "multi GPU"]
slots: [text]
status: active
applies_to: { fact: summary.best_device_id, ne: cpu }
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-vulkan/ggml-vulkan.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-cuda/ggml-cuda.cu", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-sycl/dpct/helper.hpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/src/ggml-metal/ggml-metal-device.m", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/src/llama.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/common/arg.cpp", read: 2026-11-15 }
  - { url: "https://github.com/ggml-org/llama.cpp/blob/b12287/ggml/include/ggml-backend.h", read: 2026-11-15 }
  - { url: "https://docs.nvidia.com/cuda/cuda-programming-guide/05-appendices/environment-variables.html", read: 2026-11-15 }
  - { url: "https://rocm.docs.amd.com/en/latest/reference/system-optimization/gpu-isolation.html", read: 2026-11-15 }
  - { url: "https://github.com/ever-co/fire/blob/fd98078b96a428d07c513e6a767848d84b836af6/specs/F02-machine-probe/spec.md", read: 2026-12-27 }
reviewed: 2026-11-15
---

## Summary

The engine names a device `<backend><n>`: `Vulkan0`, `CUDA1`, `ROCm0`, `SYCL0`, `MTL0`. The number is
the device's place in that backend's own list, which is not the order of the machine profile's
`gpus[]` and can change with a driver. A plan names its device by the probe's stable id, so Fire maps
the id to the engine's name at start and refuses when nothing matches (Fire's F02 D-F02-53). With one
card of a backend there is nothing to map: it is device 0.

## When it applies

Whenever the best device is a card and the machine has more than one device the backend can see:
two cards, or a card beside processor graphics. Apple silicon has one device.

## How it works

At `b12287`, per backend:

| Backend | Order | Identifier the engine exposes | Selector |
|---|---|---|---|
| Vulkan | the loader's, less devices without 16-bit storage and second drivers of one GPU (`ggml-vulkan.cpp:5365-5499`) | bus address, when the driver offers it (`:15555-15630`) | `--device Vulkan<n>`; `GGML_VK_VISIBLE_DEVICES`, an index into the loader's raw list (`:5368-5383`) |
| CUDA | the CUDA runtime's (`ggml-cuda.cu:6792-6797`), fastest first by default (NVIDIA) | bus address (`:6800-6809`) | `CUDA_VISIBLE_DEVICES=GPU-<uuid>` |
| ROCm | the HIP runtime's, same code | bus address | `ROCR_VISIBLE_DEVICES` (index or UUID), Linux; `HIP_VISIBLE_DEVICES` (index), Windows |
| SYCL | default device, then the platform's GPUs, Level Zero first, most compute units first (`dpct/helper.hpp:1007-1089`) | none | `--device SYCL<n>` |
| Metal | one device, the system default (`ggml-metal-device.m:1118-1133`) | none | none needed |

## Rules

- Never pass a device number taken from the profile's order.
- CUDA: select by the profile's `uuid`; the selected card is then `CUDA0`.
- Vulkan, HIP: match the profile's `pci.address` with the bus address the engine exposes.
- SYCL with more than one card: no identifier to match, so refuse rather than guess.

## Examples

A desktop with processor graphics and one card: without `--device` the engine uses the card alone,
because it drops processor graphics when a card with memory of its own exists (`src/llama.cpp:235-285`).

Two NVIDIA cards: `CUDA_VISIBLE_DEVICES=GPU-<uuid of the planned card>` leaves one, named `CUDA0`.

## Limits

`--list-devices` prints each device's name, description and memory, not its bus address
(`common/arg.cpp:1149-1171`), so the listing alone cannot map two cards of one model. The load log
names the address of each device used (`src/llama.cpp:306-309`). Nothing here was run on a machine
with two cards.

## Notes

`--main-gpu` and `--tensor-split` count in the list `--device` leaves (`src/llama.cpp:289-300`). The
service definition states this table as data, `service.devices` (specs/K03-m4-devices D-K03-1): CUDA
by UUID in `CUDA_VISIBLE_DEVICES`; Vulkan by the position Fire reads in the loader's list, in
`GGML_VK_VISIBLE_DEVICES`, with the loader's implicit layers off for both the reading and the engine;
Metal, one device.
