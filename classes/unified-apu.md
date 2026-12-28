---
id: class.unified-apu
type: class
title: Large-memory APU
brief: >-
  Machines whose best device is an integrated GPU with at least 32 GiB of addressable memory: the
  AMD and NVIDIA desktop-class chips that share one large pool between CPU and GPU. They behave like
  a big unified-memory machine rather than like an integrated GPU, which is why they have a family.
aliases: ["APU", "Strix Halo", "Ryzen AI Max", "DGX Spark", "unified APU", "mini-PC"]
applies_to: { fact: summary.family, eq: unified-apu }
status: active
family: unified-apu
slot_defaults: { text: on, embeddings: on, stt: on, tts: on, image: on, video: "tier>=xl" }
sources:
  - { url: "https://github.com/ggml-org/llama.cpp/discussions/16578", read: 2026-11-11 }
  - { url: "https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html", read: 2026-11-11 }
  - { url: "https://www.amd.com/en/blogs/2025/faqs-amd-variable-graphics-memory-vram-ai-model-sizes-quantization-mcp-more.html", read: 2026-11-20 }
  - { url: "https://rocm.docs.amd.com/en/latest/how-to/system-optimization/rdna3-5.html", read: 2026-11-20 }
  - { url: "https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getphysicallyinstalledsystemmemory", read: 2026-11-20 }
  - { url: "https://learn.microsoft.com/en-us/windows/win32/api/dxgi/ns-dxgi-dxgi_adapter_desc", read: 2026-11-20 }
  - { url: "https://docs.kernel.org/gpu/amdgpu/driver-misc.html", read: 2026-11-20 }
reviewed: 2026-11-13
---

## What defines it

The best device is an integrated GPU and the driver reports at least 32 GiB of GPU-addressable
memory. Below that line an integrated GPU does not change which models fit, so it stays in its
vendor's own family. Usable model memory is the addressable pool minus the larger of 4 GiB and
15 per cent, because that pool is the same memory the operating system runs in. On a GB10 it is the
memory available now minus the larger of 8 GiB and 15 per cent (`guide.gb10-memory`).

These machines land in tier `xl` or `xxl` on memory alone while having the bandwidth of a laptop
chip, so the tier overstates what they do quickly.

## What runs well

Large mixture-of-experts models, which is what these machines are bought for: only a fraction of the
weights is read per token, so a 100B-class model at four bits runs at a usable speed even though the
bandwidth is far below a discrete card's. A public thread measured one 120B mixture-of-experts model
at 47.5 tokens per second at the start of the context and 35.4 at a depth of 32K on an AMD
128 GB machine, and 60.6 falling to 40.6 on an NVIDIA one.

Dense models of the same file size are much slower on the same machine, because every weight is read
for every token. The split between the two is the main thing to explain to a user here.

## Limits

A firmware setting can give part of the installed memory to the GPU before the system starts. The
system then reports less memory than is installed, and the driver reports a card memory that is
that part and not what the machine can give. AMD's default on a 128 GB machine is 0.5 GB, and for
compute on Linux it advises keeping the part small, because the driver also maps system memory on
demand, by default up to about half of it.

Two readings show such a part: the installed memory in the firmware's tables against the memory the
system reports, and the card's dedicated memory beside its shared memory. Neither is confirmed on a
machine of ours and no rule reads them yet, so usable memory here is what the driver says.

The vendor stack still applies: an AMD APU needs a gfx target the current compute release lists, and
falls back to Vulkan when it is not listed.

## Notes

Prompt processing is the weak side of these machines, so a long document takes noticeably longer to
read than the generation speed suggests. The slot defaults above are proposals, not measured,
and video stays off below tier `xl` because of time per clip rather than memory.
