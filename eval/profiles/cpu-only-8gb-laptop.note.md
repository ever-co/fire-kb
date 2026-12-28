# cpu-only-8gb-laptop.json

**Written** by hand on 2026-11-13 from published figures for
this class of machine. **No machine like this exists in the project yet**,
so this file is a fixture for planning and **never evidence about hardware**.

What it describes: the smallest machine Fire should still be useful on. A Windows 11 laptop with
8 GiB of memory, a two-performance-and-eight-efficiency-core processor with the 256-bit vector
sets and no 512-bit ones, an integrated graphics processor with no memory of its own, 31 GiB free
on one solid-state volume, on mains power. A software renderer was left out of `gpus[]` and is
listed in `ignored_adapters[]`, which is why it carries `DISPLAY_ADAPTER_IGNORED`.

It is "processor-only" by the knowledge base's reckoning, not by the probe's: the probe reports
one integrated device with `vram_total_bytes: null` and `shared_memory_bytes` set, and
`classes/rules.yaml` is what decides that the processor path is the one to plan. Nothing in this
file says the machine is too small for anything — that is the knowledge base's call, and this
fixture exists so it can be tested making it.

Replace this file with a recorded capture the day such a machine exists.
