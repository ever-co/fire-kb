# scan/

Where other tools keep engines and models, and how to read each store without changing it:
`scan/<store-or-engine>.yaml` holds `scan.<store-or-engine>`. Engines refer to these in `adopt.scan`.

A specification of `kind: shared-library` names a library the system must provide, by the file name its
loader is asked for (`library: [{ os, file }]`), and nothing of a store. The probe looks for it in the loader's
own folders and reports which were found as the facts `found.libraries` and `found.libraries_missing`, which a
recipe variant's `when` reads (`{ fact: found.libraries, has: scan.<id> }`). Spec K16, D-K16-15; Fire's F02
D-F02-83. Two are written: `scan.libstdcxx` and `scan.libgomp`,
which whisper.cpp's Linux install asks for (spec K16, D-K16-15).

Schema: `schema/1/scan.schema.json`.
