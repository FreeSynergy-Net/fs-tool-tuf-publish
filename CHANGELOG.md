# Changelog

Version = tag. No tag is set by the work branch.

## 0.1.0

### English

- First version as a tool of its own: `fs-tool-tuf-publish` (binary and library `fs_tool_tuf_publish`), moved byte-identical (code and tests) out of `fs-packages` (crate `fs-packages-tuf-publish`, commit 561ebfb4888303bbb68583df8cff9ae7830eb35d); changed only: the names (`fs-tool-tuf-publish`), the test dependency (`fs-lib-tuf` 0.1 from the registry `freesynergy` instead of the path to `fs-packages-tuf`), a Pattern line in `main.rs`.
- `generate` never overwrites keys or `root.json` (refuses a folder that holds them, files created with O_EXCL, key files 0600 on Unix); `--version` and `--help` exit 0.
- Binary repo: `Cargo.lock` is committed, `publish = false` (the binary is delivered by the release run of the tag, built fresh by CI, not as a registry crate); CI pins are fs-release ec349bdb.
- Written with the help of Claude (Anthropic).

### Deutsch

- Erste Fassung als eigenes Werkzeug: `fs-tool-tuf-publish` (Binary und Lib `fs_tool_tuf_publish`), byte-gleich (Code und Tests) aus `fs-packages` (Crate `fs-packages-tuf-publish`, Commit 561ebfb4888303bbb68583df8cff9ae7830eb35d) uebernommen; geaendert nur die Namen, die Test-Abhaengigkeit (`fs-lib-tuf` 0.1 aus der Registry `freesynergy` statt Pfad auf `fs-packages-tuf`) und eine Pattern-Zeile in `main.rs`. `Cargo.lock` liegt im Repo, `publish = false`. Geschrieben mit Hilfe von Claude (Anthropic).
