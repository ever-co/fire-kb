# this-machine-full.json

**Recorded** on 2026-11-14 by `fire probe --full --json --out …`, with an optimised build of Fire,
on the same development machine as `this-machine.json`: a Windows 10 desktop (build
19045), four-core x86-64 processor, 32 GiB of DDR3, an integrated Intel graphics processor, one
solid-state volume.

It is the same machine at the probe's **full** depth, which is what adds the quick measurements:
the memory bandwidth and the disk's read speeds. The knowledge base's prior for a processor is a
fraction of the measured memory bandwidth, so the fast recording beside this one is offered
nothing, and this one is what lets a plan be made for the one real machine the project has.

The measurement moves. Three takes a few seconds apart read 15.35, 16.80 and 13.99 GB/s (read,
best of three, four threads) with other work running on the machine. This file is the first
take, not the best. Nothing compares against that figure exactly, and nothing should.

**This recording is to be replaced, and nothing is expected of it yet.** It was taken before the
probe's measurement was made independent of how Fire is built (spec F02, D-F02-33). It is not
the figure an unoptimised build reads — that one is three to four times lower — but the load on
the processor at the time was not written down, and the figure moves with it. Once a build with
that change exists, the machine is recorded again from it at a quiet moment, with the load
noted here, the derived profiles are written again from it, and only then are plans expected of
this machine and of the desktops derived from it. Until then the gate plans for them and holds
them to nothing but a correct outcome.

`this-machine.json` stays as it is: `tests/golden.rs` compares a fresh fast probe against it, and
a measured figure would make that comparison fail by its nature.

What it does **not** prove is what the other note says: nothing about any other vendor's
hardware, operating system or a laptop.

**Brought forward on 2026-11-15, not recorded again** (spec F02, section 7): the facts the M4 Windows readers
now read on this machine — the adapter's bus address and so its id, the sockets, the memory nodes, the power
plan, the subsystem guests, the accelerators and whether the adapter drives a display — were taken from a
fresh fast probe (the network block is kept as recorded: this machine's connection is marked metered, and a
planning fixture must not take a connection's setting along), with the hash that follows from the new id; every measurement and every other reading
is the 2026-11-14 recording's. `this-machine.json` was brought forward the same way, so the two still share
their hash.
