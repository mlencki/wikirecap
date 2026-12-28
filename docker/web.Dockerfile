# syntax=docker/dockerfile:1
# dev: compiler, Node.js and the Laravel CLI, source mounted from the host. The image of the server is at the end.
FROM node:24.24.0-trixie-slim AS node-pinned
# One compiler for the tests and for the program on the server.
FROM rust:1.100.1-slim-trixie AS rust-pinned

FROM rust-pinned AS dev
COPY --from=node-pinned /usr/local/bin/node /usr/local/bin/
COPY --from=node-pinned /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
 && rustup component add clippy rustfmt \
 && apt-get update && apt-get install -y --no-install-recommends ca-certificates curl git pkg-config xz-utils \
 && rm -rf /var/lib/apt/lists/*
ADD --checksum=sha256:d0c3a526a409e2e078c12a26f1d8df258bd4a59d35dba0bd09b63119b80d1e60 \
    https://github.com/laravel/cli-releases/releases/download/v0.5.5/laravel-cli-x86_64-unknown-linux-gnu.tar.xz /tmp/cli.tar.xz
RUN tar -xJf /tmp/cli.tar.xz -C /usr/local/bin --strip-components=1 --wildcards '*/laravel' && rm /tmp/cli.tar.xz
# Same user id as on the host, so created files are not owned by root.
# The named volumes in compose.yml inherit the ownership of these directories.
RUN useradd --uid 1000 --create-home dev \
 && mkdir -p /app /cache/target /cache/cargo && chown -R dev:dev /app /cache
# Four compilers at once at most: the container has 3 GB of memory and no swap.
ENV CARGO_HOME=/cache/cargo CARGO_TARGET_DIR=/cache/target CARGO_BUILD_JOBS=4
USER dev
WORKDIR /app/web

# The stages below make the image that runs on the server: `docker build -f docker/web.Dockerfile .`

# assets: the frontend as browsers get it, in public/build.
FROM node-pinned AS assets
WORKDIR /app/web
# .npmrc keeps the install scripts of dependencies switched off, as in development.
COPY web/package.json web/package-lock.json web/.npmrc ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY web/vite.config.ts web/tsconfig.json ./
COPY web/resources resources
COPY web/public public
RUN npm run build

# build: the whole server as one program, with the migrations and the fonts of the preview pictures inside.
FROM rust-pinned AS build
WORKDIR /app
COPY shared-types shared-types
COPY web/Cargo.toml web/Cargo.lock web/build.rs web/
COPY web/src web/src
COPY web/database web/database
COPY web/resources/fonts web/resources/fonts
# The target folder is a cache that survives between builds, so the program is copied out of it.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/web/target \
    cd web && CARGO_BUILD_JOBS=4 cargo build --release --locked && cp target/release/wikirecap-web /wikirecap-web

# site: the program and the three folders it reads beside itself. No compiler, no Node.js, no source.
# The same release of Debian as the compiler's image: the program uses the C library it was built with.
FROM debian:trixie-slim AS site
# Certificates for every HTTPS connection the program opens: the error reports, and the watcher's requests and e-mail.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --uid 1000 --create-home site
WORKDIR /app
COPY --from=build /wikirecap-web /usr/local/bin/wikirecap-web
COPY --from=assets /app/web/public public
COPY web/resources/views resources/views
RUN mkdir -p storage/app storage/logs && chown -R site:site storage
# The name is in the title of every page. Without it the framework would put its own there.
ENV APP_NAME=WikiRecap APP_ENV=production APP_DEBUG=false SERVER_HOST=0.0.0.0 SERVER_PORT=8000
USER site
EXPOSE 8000
# The tag of the release, such as v1.2.3: the only source of the version that the site names. Empty for any other build.
# Last, so that a new number builds nothing again.
ARG SITE_VERSION=
ENV SITE_VERSION=$SITE_VERSION
# The database is brought up to date before the new version answers; then the server takes the place
# of the shell, so that it gets the signal to stop.
CMD ["sh", "-c", "wikirecap-web migrate --force && exec wikirecap-web"]
