# Compatibility matrix

`copyfiles-now` will not claim drop-in status until these rows pass golden tests.

| Feature | Status | Notes |
| --- | --- | --- |
| Basic copy | Planned | Copy one or more globbed sources into a destination. |
| --up / -u | Planned | Drop leading path components exactly like copyfiles. |
| --exclude / -e | Planned | Filter source paths with compatible glob semantics. |
| --flat / -f | Planned | Flatten destination tree and define collision behavior. |
| Mode/timestamp flags | Research | Pin behavior before optimizing metadata operations. |

## Status values

- `Research`: behavior is still being pinned.
- `Planned`: behavior is accepted for MVP.
- `Implemented`: code exists and has tests.
- `Verified`: behavior matches fixtures and benchmarks can be published.
- `Won't match`: documented incompatibility with migration guidance.
