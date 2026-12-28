# 0021. The site is deployed as a container image built in GitHub Actions

- Status: accepted; deployed as [0024](0024-deployment-by-a-webhook.md) says
- Date: 2026-12-24

## Context

The site compiles to one program that reads three folders beside itself: `public/` with the built frontend, `resources/views/` and `storage/`. Compiling it takes minutes and gigabytes of memory, more than the site's small server should spend.

## Decision

- The site is one container image, built by the last stages of `docker/web.Dockerfile`: the frontend is built with Node.js, the program with Rust in release mode, and the final image holds only the program, `public/`, `resources/views/` and an empty `storage/`. It has no compiler, no Node.js and no source.
- GitHub Actions builds it (`.github/workflows/image.yml`): on a pull request that touches the site it is built and started with `compose.prod.yml` beside an empty database (`docker/try-site.sh`, locally `task web:image`), and again on `main`; for a release of the program it is also pushed to the registry of GitHub, tagged with the version and with `latest`.
- The container brings the database up to date (`migrate --force`) and then serves. The settings of a server come from its environment, so one image fits every environment.

## Options considered

- **The program alone, copied to the server and run as a service:** the folders beside it would have to be copied in step with it, and going back a version would be done by hand.
- **Building on the server:** see the context.
- **A registry outside GitHub:** one more service and one more account; GitHub's is free for this size and uses the token the workflow already has.

## Consequences

- A deployment is: pull the image of a version, replace the container. Going back is the image of the version before.
- The image is 197 MB, 51 MB of it the program; the running site took 17 MB of memory with an empty database.
- Without the caches a build takes about 8 minutes on an ordinary computer, most of it the program. Only the layers are kept between runs on GitHub, so a change of the Rust code compiles everything again.
- The migrations run when a container starts, which is right for one container. Several at once would need them run apart.
- Logs written to `storage/` vanish with the container unless the server gives it a volume.

## Links

The framework's `deployment.md` (in the installed `laravel-rust` crate); [architecture.md](../architecture.md).
