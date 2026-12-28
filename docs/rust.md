# Rust practices

How the Rust of `pipeline/` is written and tested. The style, the lints and the rules for tests hold for the website (`web/`) too.

## Tools

- Compiler, linter and tests run in Docker, so versions are the same everywhere. The container has 3 GB of memory and no swap.
- `pipeline/` is one crate: a library plus a thin `main.rs`, so that tests can call the library.
- `rustfmt` and `clippy` with `pedantic`; warnings are errors in `task check`. `unsafe` is forbidden, and `unwrap` and `expect` are allowed only in tests. The lints are set in the `[lints]` tables of `pipeline/Cargo.toml` and `web/Cargo.toml`; the reasons for exceptions are beside them.
- `anyhow` for errors that are only reported, `thiserror` where code reacts to the kind of error.

## Use libraries

Do not write what a well-known crate already does. The ones whose purpose is not plain from `Cargo.toml`:

| Crate | For |
|---|---|
| `ureq`, `backon` | HTTP, retries with growing pauses |
| `flate2` with `zlib-rs` | gzip |
| `lbzip2` (a program, not a crate) | bzip2 on all cores, with checksum verification |
| `bstr`, `btoi` | lines and numbers straight from bytes |
| `indexmap` with `rustc-hash` | numbered titles |
| `petgraph` | finds connections that alone hold two parts of a story together (`bridges`) |
| `genai`, `schemars`, `tokio` | one interface to the language models of many providers. Only `ai.rs` knows it; it is asynchronous, so `ai.rs` runs it in a small `tokio` runtime and the rest stays plain |
| `network_partitions`, `rand` | Leiden. Not on crates.io, so `Cargo.toml` names its repository and an exact commit. Only `communities.rs` may use it |
| `jiff` | calendar |
| `ts-rs` (website) | TypeScript types of the pages, made from the Rust structs |
| `resvg` (website) | draws the pictures for link previews |
| `subtle` (website) | compares the token of the monthly run in constant time |
| `proptest`, `tiny_http`, `tempfile` | tests |

Written by hand, because no crate fits: downloading one file over several connections as an ordered stream, and the two dump parsers.

## Style

Based on the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/), the [rust-analyzer style guide](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/style.md) and [Rust Design Patterns](https://rust-unofficial.github.io/patterns/).

- **Comments say why**, or state a fact that the code cannot show, such as a quirk of the dump format or a project rule. A comment that repeats a name is deleted. `///` is documentation for users of an item, `//` explains a single decision.
- Types and public items come first in a file, helpers last.
- Prefer `for`, `if` and early returns over long chains of `map`, `filter` and `then`. Name intermediate results.
- Many parameters belong in a struct.
- If two functions must be called in a fixed order, make them one.

## Tests

The same rules for the pipeline, the website and the browser tests; for the browser more in [frontend.md](frontend.md), "Browser tests".

- A test protects something a reader, or the person running the pipeline, would notice. Its name says what should happen. Test data has one row per line.
- Put a test at the lowest place that can fail for the right reason: a pure function before the server, the server before a browser. One sentence of the interface is asserted in one test.
- Every assertion can fail: break the code once and see it fail. A loop over elements first asserts that there are some.
- No fixed waits: wait for the thing itself. To show that something does not happen, first make the moment certain.
- A test leaves nothing behind and does not rely on what another test left. Temporary files are made with `tempfile`.
- No retries. A test that fails without a fault is fixed or deleted the same day.
- Speed is measured, not asserted: a time limit inside a test fails when the machine is busy.

`task check` covers the pipeline, `task web:check` the website; the CI runs both for every pull request. `pipeline/tests/extract.rs` runs a whole extract against a small fake server.

## Failing loudly

A download of many months runs without anybody watching, so doubtful input stops a month instead of producing a wrong extract:

| Situation | Result |
|---|---|
| more than 0.1% malformed rows, including a total that differs from its days | the month fails |
| the same title in two places | the month fails |
| a download thread stops early, or the file changes meanwhile | the month fails |
| existing extract made with other settings | error, nothing is overwritten |
| a day without any views | warning, and `empty_days` in the manifest |
| lost connection or overloaded server | retries for about half an hour |
| a server that asks for a wait of more than 10 minutes (`Retry-After`) | the month fails at once and the error gives the wait; run it again after that time |
| three failed months in a row | the run ends; started again, it continues where it stopped |

## Speed

The network is the limit, so parsing only has to keep up with it. Wikimedia allows 3 connections per address, and we use all 3.

- Download, unpacking and parsing run at the same time. Nothing is written to disk before the extract.
- Lines are read into one reused buffer and parsed as bytes. Titles are stored once and referred to by number.
- The clickstream is read first. It tells which titles are articles, so other titles are dropped while streaming.
- Measure before optimising further. `task extract` prints the time of each part.
