# this-machine.json

**Recorded** on 2026-11-13 by `fire probe --json --out …`, on the development machine this crate
was written on: a Windows 10 desktop (build 19045), four-core x86-64 processor, 32 GiB of DDR3,
an integrated Intel graphics processor, one solid-state volume.

It is the fixture `tests/golden.rs` compares a fresh probe against. If the machine really changes
— memory added, a driver updated, a graphics card fitted — record it again with the same command
and say so in the commit message; the test exists to make that a deliberate act.

What it does **not** prove: nothing about NVIDIA, AMD or Apple hardware, nothing about Linux or
macOS, and nothing about a laptop's battery and thermal behaviour. The three written profiles
beside it stand in for those until a machine exists (spec F02, Q-F02-16).
