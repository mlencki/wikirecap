# 0008. Leiden in memory with `network_partitions`, no graph database

- Status: accepted
- Date: 2026-12-20

## Context

Stories are communities in a graph of clicks, found with the Leiden algorithm. The prototype used Neo4j.

## Decision

Leiden runs in memory, in the pipeline. The library is `network_partitions` from the graspologic project, used only in `pipeline/src/communities.rs`. It is kept in one place so that it is easy to replace.

## Options considered

- **Neo4j, locally or in production:** not needed for what is shown. Detection only uses the top 5,000 articles and takes about 0.1 s.
- **Other Rust libraries:** `single-clustering` and `clust-libreville-rs` were about as good. `leiden-rs` had lower quality and produced disconnected stories. Infomap, a different method, was clearly worse.

`network_partitions` is as good as the reference implementation and MIT licensed. Measured in December 2026 on November 2026: of 72 articles of known stories, a median of 58.5 (Polish) and 70 (English) shared a story with their lead, against 59.5 and 70 with the reference implementation and 41 and 51 with Infomap.

## Consequences

It is not on crates.io, so `Cargo.toml` names its repository and an exact commit.
