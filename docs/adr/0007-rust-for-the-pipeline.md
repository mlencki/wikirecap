# 0007. Rust for the pipeline

- Status: accepted
- Date: 2026-12-19

## Context

A month is about 4.3 GB of dumps, to be processed on an ordinary computer. The prototype was written in PHP.

## Decision

The pipeline is written in Rust.

## Options considered

- **Flow PHP:** 5–9 times slower, also with JIT clearly slower.
- **Go:** about as fast as Rust: 31 s against 24 s for the clickstream, 109 s against 110 s for the pageviews. Rust was chosen as the faster of the two on the clickstream. Since [0012](0012-laravel-rust-inertia-react.md) the website is in Rust too and shares its types with the pipeline, which Go would not allow.
- **Unpacking bzip2 with a Rust crate** (`mibz2`, `pbz2`) instead of the program `lbzip2`: the crates that use all cores are young and little used. Look again if calling a program becomes a problem.

## Consequences

Fewer people know Rust than PHP or Go, so the code stays plain enough for a newcomer to the language ([rust.md](../rust.md)).
