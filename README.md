# TimeMachine

Version a working file and undo an overwrite or deletion from a local SQLite history.

## Try it

Install stable Rust and run from the repository root.

```sh
cargo run -- save notes.txt
cargo run -- history notes.txt
cargo run -- restore notes.txt 1
```

Run save before each risky edit. History IDs are global. Restore checks the path and saves the current bytes before an atomic replacement. Keep .timeline.db private and run from the same folder. Regular files up to 16 MiB only. No metadata, permissions history, automatic watching or directory snapshots. Avoid concurrent edits during restore.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.
