# fs-tool-tuf-publish: sign and write TUF metadata for a catalog

`fs-tool-tuf-publish` is a small command line tool with two commands. `publish <dir>` takes `catalog.xml`, the trusted `root.json` and the three role key files (`targets.pk8`, `snapshot.pk8`, `timestamp.pk8`, Ed25519) from `<dir>` and writes the signed TUF metadata (targets, snapshot, timestamp) and the target file; versions only go up. `generate <dir>` makes the keys and a first signed `root.json`.
Pattern: Adapter – the crate `tough` (not changed by us) behind the two functions `publish` and `generate`; the binary only parses arguments. Standard: TUF (The Update Framework). Reading side: the library `fs-lib-tuf` (used in the tests).
It does NOT keep keys safe and does not decide where the signing key comes from: the root keys of `generate` are meant to be stored offline by the person, and the role keys are plain files that the caller must protect. It does not upload anything and does not check the catalog content.
Licence: MIT OR Apache-2.0. Claude (Anthropic) helped write this code; it is checked by tests and an independent review.
Origin: moved byte-identical out of `fs-packages` (crates/fs-packages-tuf-publish, commit 561ebfb4888303bbb68583df8cff9ae7830eb35d).
