# Performance hypotheses

Every benchmark claim must map to a hypothesis below.

| Area | Hypothesis | Validation |
| --- | --- | --- |
| Startup | Native CLI starts faster than copyfiles and its dependency graph. | hyperfine copyfiles --version vs copyfiles-now --version |
| Traversal | One Rust traversal avoids repeated glob package work. | 100k source files, mixed extensions |
| Throughput | Bounded concurrent copies saturate disk without event-loop bottlenecks. | large file and many small files scenarios |
| Memory | Streaming source-to-destination mapping avoids retaining every copy job. | RSS comparison during large copy |

## Anti-goals

- Do not claim speedups from incomplete work.
- Do not hide behavior gaps behind benchmark wins.
- Do not optimize for one fixture if it regresses real projects.
