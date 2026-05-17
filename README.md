# copyfiles-now

Experimental Rust + npm scaffold for a future copyfiles replacement.

Current alpha supports `--help`, `--version`, and scaffold output only. It does not copy files yet.

The goal is to move `copyfiles`-style traversal, globbing, path mapping, and IO into a native Rust command while keeping npm-friendly usage.

## Status

- Current implementation: CLI scaffold with `clap` argument parsing.
- Supported commands: `--help`, `--version`, and scaffold output.
- Not implemented: file copying, glob expansion, `--up`, `--exclude`, `--flat`, metadata handling, and compatibility tests.
- Replacement status: planned, not functional.

See [`docs/implementation-roadmap.md`](docs/implementation-roadmap.md) and [`docs/compatibility-matrix.md`](docs/compatibility-matrix.md) for deeper tracking.

## Install from source/current alpha

Build the current alpha from this repository:

```bash
git clone https://github.com/ocodista/copyfiles-now.git
cd copyfiles-now
npm install
npm run build:native
```

Run the native binary directly:

```bash
./target/release/copyfiles-now --version
./target/release/copyfiles-now --help
```

Run through the npm wrapper:

```bash
node bin/copyfiles-now.js --version
```

During alpha, the wrapper looks for a native binary in:

1. `native/<platform>-<arch>/copyfiles-now`
2. `target/release/copyfiles-now`
3. `target/debug/copyfiles-now`

## Current usage

These commands work today from a source checkout:

```bash
./target/release/copyfiles-now --help
./target/release/copyfiles-now --version
node bin/copyfiles-now.js --version
```

Passing copy-style arguments only shows scaffold output and a warning:

```bash
./target/release/copyfiles-now 'src/**/*.css' dist --up 1
```

Expected current behavior:

```text
copyfiles-now: native scaffold ready.
Target replacement: copyfiles.
See docs/implementation-roadmap.md for the MVP plan.
warning: compatibility execution is not implemented yet; received 4 argument(s).
```

No files are copied.

## Planned compatibility

`copyfiles-now` will only claim replacement status after golden fixtures verify behavior against `copyfiles`.

Planned MVP compatibility:

- Basic copy from one or more globbed sources into a destination.
- `--up` / `-u` path component stripping.
- `--exclude` / `-e` filtering.
- `--flat` / `-f` flattening.
- Accurate exit codes and user-facing errors.

Mode and timestamp behavior still needs research. See [`docs/compatibility-matrix.md`](docs/compatibility-matrix.md).

## Benchmarks

Only startup has a local measurement. These numbers only measure version output. They do not measure copy throughput because copying is not implemented.

Reproduce the startup benchmark with:

```bash
bash bench/startup.sh
```

The script builds the Rust binary, installs the `copyfiles` fixture, and runs `hyperfine` against version output.

Local startup run:

| Command | Mean | Stddev | Notes |
| --- | ---: | ---: | --- |
| `bench/fixtures/node_modules/.bin/copyfiles --version` | 42.5 ms | 1.2 ms | `copyfiles` 2.4.1 |
| `target/release/copyfiles-now --version` | 1.3 ms | 0.3 ms | Native scaffold |

Environment for the table above:

- Date: 2026-05-17.
- OS: macOS/Darwin 25.2.0, arm64.
- CPU: Apple M2 Pro.
- Memory: 16 GB.
- Disk: internal APFS SSD.
- Node.js: v24.15.0.
- npm: 11.12.1.
- Rust: rustc 1.91.1.
- hyperfine: 1.20.0, 5 warmups, 30 runs.
- Fixture: temporary npm project with `copyfiles@2.4.1`.

Caveat: `hyperfine` warned that the native command completed under 5 ms, so shell startup can affect precision. Treat the result as a startup signal, not a product benchmark.

See [`docs/benchmark-roadmap.md`](docs/benchmark-roadmap.md) and [`bench/README.md`](bench/README.md) for benchmark methodology.

## Architecture

Current code:

- `bin/copyfiles-now.js` locates and runs the native binary.
- `src/main.rs` parses CLI flags with `clap` and prints scaffold output.
- `Cargo.toml` builds a small release binary with thin LTO and stripped symbols.

Planned engine:

- Resolve source globs with deterministic traversal.
- Map destination paths for `--up`, `--flat`, and exclude rules.
- Copy files with bounded concurrent IO.
- Preserve metadata only where compatibility requires it.
- Keep default output quiet and CI-safe.

See [`docs/architecture.md`](docs/architecture.md).

## Development

Useful commands:

```bash
npm run check:native
npm run build:native
npm run bench
npm run pack:dry
```

Rust commands:

```bash
cargo check
cargo build --release
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

## Roadmap

- Pin supported `copyfiles` behavior and versions.
- Add golden fixtures for CLI compatibility.
- Implement basic copying before optimizing throughput.
- Add `--up`, `--exclude`, and `--flat` compatibility.
- Add integration tests for errors and exit codes.
- Add throughput, memory, and flamegraph results after copying works.
- Ship prebuilt npm binaries for common platforms.

See [`docs/implementation-roadmap.md`](docs/implementation-roadmap.md).

## License

MIT. See [`LICENSE`](LICENSE).
