# Architecture

`copyfiles-now` optimizes for startup latency, throughput, and predictable CLI behavior.

## Modules

| Module | Responsibility |
| --- | --- |
| Source resolver | Expand glob inputs with ignore-aware traversal and deterministic output ordering. |
| Path mapper | Apply --up, --flat, --exclude, and destination rules without string churn. |
| Copy engine | Use bounded concurrent file copies with atomic destination directory creation. |
| Metadata policy | Preserve mode and timestamps only when compatibility requires it. |
| Progress UX | Show concise progress for large copies and quiet CI-safe output by default. |

## Constraints

- Avoid unnecessary shell spawning.
- Avoid sync IO on hot paths.
- Avoid retaining full result sets when streaming works.
- Prefer bounded parallelism over unbounded fan-out.
- Preserve compatibility before publishing benchmark claims.

## Rust crates to evaluate

- `clap` for CLI parsing.
- `rayon` for CPU-bound fan-out.
- `tokio` for async process and IO flows.
- `ignore`, `walkdir`, and `globset` for filesystem-heavy tools.
- `crossterm` for portable terminal UX.
