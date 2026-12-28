# Recorded hub answers

**Synthetic data, not KB content.** These files have the shape of the model hub's API answers as they were read
on 2026-11-19 — a listing page is a list of repositories with the fields `kb candidates fetch` asks for, a record
is one repository with its files, their sizes and large-file digests, and its GGUF metadata — but every
repository, commit and digest in them is invented for the tests of spec K13 (`tools/tests/candidates.rs`).

- `listing-1.json`, `listing-2.json`: the two pages of one listing, five repositories each.
- `records.json`: per repository, the status the hub answers with and the body.
- `listing-wide.json`, `records-wide.json`: one page of a listing asked without a task, and its records: a
  repository under each of two tasks that are taken (one of them an image-and-text model whose reported
  architecture is its projector's), one under a task that is not, and four under no task — one whose file
  declares an architecture on the list, one that declares another, one that declares none, one with no licence.

Between them they hold one case of everything the generator has to tell apart: a conversion with a base; a
conversion of a curated model, one of whose files is already a curated pin; a repository with no licence tag, one
with a tag the table does not hold, a private one, one whose record the hub will not give, one with no build, one
whose only build is curated, a gated non-commercial one; and files that are a second build of one label, a split
file, a projector, a file with no digest, a label off the ladder and a path outside the hub's form.
