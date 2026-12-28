# syntax=docker/dockerfile:1
# dev: compiler and tools, source mounted from the host.
FROM rust:1.100.1-slim-trixie AS dev
RUN rustup component add clippy rustfmt \
 && apt-get update && apt-get install -y --no-install-recommends lbzip2 \
 && rm -rf /var/lib/apt/lists/*
# Same user id as on the host, so created files are not owned by root.
# The named volumes in compose.yml inherit the ownership of these directories.
RUN useradd --uid 1000 --create-home dev \
 && mkdir -p /app /cache/target /cache/cargo && chown -R dev:dev /app /cache
# Four compilers at once at most: the container has 3 GB of memory and no swap.
ENV CARGO_HOME=/cache/cargo CARGO_TARGET_DIR=/cache/target CARGO_BUILD_JOBS=4
USER dev
WORKDIR /app/pipeline
