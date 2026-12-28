# apple-silicon-laptop.json

**Written** by hand on 2026-11-13 from Apple's published
figures. **No machine like this exists in the project yet**, so this file is
a fixture for planning and **never evidence about hardware**.

What it describes: an Apple-silicon laptop. macOS 15.1 on ARM64, six performance and six
efficiency cores, 36 GiB of memory shared between the processor and the graphics device, a
graphics wired-memory limit of 27 GiB, one volume, **on battery** — which is why it carries
`ON_BATTERY`, and why it is the fixture to plan against when the knowledge base's battery rules
are written.

What is deliberately `null`: the graphics core count, the recommended working-set size and the
device family. All three need an Apple framework at link time, which the six cross-builds do not
have, so the probe reports them as `not_implemented_on_platform` rather than guessing (spec F02,
D-F02-28 and Q-F02-12). `gpus[0].shared_memory_bytes` **is** filled, because that is the fact the
knowledge base's shared-memory rules work from.

Replace this file with a recorded capture the day such a machine exists.
