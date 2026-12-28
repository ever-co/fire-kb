# linux-nvidia-server.json

**Written** by hand on 2026-11-13 from the vendors' published
figures. **No machine like this exists in the project yet**, so this file is a fixture for
planning — a shape the estimator, the ranking and the planner work against — and **never evidence
about hardware**. Nothing may cite it as a measurement.

What it describes: a Linux server. Ubuntu 24.04, a 32-core x86-64 processor with the 512-bit
vector sets, 384 GiB of memory, two discrete NVIDIA devices of 48 GiB each on full-width links, a
separate volume for the model store, mains power, no battery.

What is deliberately `null`: the memory kind, transfer rate and width, because the firmware table
is root-only on Linux and the probe does not ask (spec F02, Q-F02-11); and everything else the
Linux column of spec F02 §4 marks as M4.

Replace this file with a recorded capture the day such a machine exists.
