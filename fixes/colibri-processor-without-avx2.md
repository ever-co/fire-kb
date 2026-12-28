---
id: fix.colibri-processor-without-avx2
type: fix
title: Colibri's published programs need AVX2, FMA and BMI2
brief: >-
  The programs in Colibri's release archives for x86-64 are built for processors with AVX2, FMA
  and BMI2. On an older processor the pinned release checks before it runs anything, prints one
  line naming what is missing and ends; earlier releases stopped at the first such instruction
  with no message. There is no published build for those processors.
aliases: ["no avx2", "illegal instruction", "engine exited unexpectedly", "old processor", "x86-64-v3"]
applies_to:
  all:
    - { fact: os.arch, eq: x86_64 }
    - not: { fact: cpu.isa, has: avx2 }
slots: [text]
status: active
signals:
  - { log_matches: "which this engine build needs" }
sources:
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/docs/quickstart.md", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/c/cpu_check.h", read: 2026-11-19 }
  - { url: "https://github.com/JustVugg/colibri/blob/v2.1.0/.github/workflows/release.yml", read: 2026-11-19 }
reviewed: 2026-11-19
diagnosis: >-
  The processor lacks an instruction set the published programs were built for.
do_not:
  - "Do not switch the engine's processor check off: the program then stops at the first instruction the processor lacks."
---

## Symptoms

A program of the engine ends at once with status 1 and one line that names the instruction sets
this processor does not have. With a release before 2.0.0 the program ends with an illegal
instruction and the server only reports that its engine stopped.

## Cause

The release is built for one level of x86-64 processors, the one with AVX2, FMA and BMI2, so that
one archive is fast on every recent machine. Intel processors before 2013 and AMD processors
before 2015 do not have them. The check runs before any other code and is itself built for the
plainest x86-64 processor.

## Fix

Use another engine on this machine. The engine's install variants ask for AVX2 and FMA, so a plan
does not offer it here. Its publisher's answer is a build from source for the machine's own
processor, and Fire builds nothing.

## What not to do

Do not set the switch that skips the check. It exists for emulators that run more than they
report.

## Notes

The probe names no BMI2 flag. A processor with AVX2 and FMA and without BMI2 passes the variants'
condition and is stopped by the install's verification, which reads the program's own line. Read
from the publisher's documentation and source; not run.
