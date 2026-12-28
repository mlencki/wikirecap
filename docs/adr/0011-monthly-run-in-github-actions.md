# 0011. The monthly run is in GitHub Actions, its extracts in GitHub Releases

- Status: accepted; the site starts the workflow ([0023](0023-watcher-in-its-own-container.md)), which hands its months back ([0022](0022-shared-token-for-the-monthly-run.md))
- Date: 2026-12-20

## Context

The site's server is small. A month means downloading 4.3 GB and some minutes of heavy work.

## Decision

- The monthly run is in GitHub Actions, which keeps heavy work off the server. The backend checks daily for new files and starts the workflow.
- The extract of a month goes to GitHub Releases, one release per month (`data-2026-11`), as one archive.
- Releases of data and of the program are told apart by the tag: `data-2026-11` against `v1.2.3`. A release of data is titled "Data 2026-11" and is never marked as the latest; a workflow for releases of the program listens to `v*` tags only.

## Options considered

- **Running on the server, also as a self-hosted runner:** it would take about all of its memory, and GitHub warns against self-hosted runners in public repositories.
- **A private B2 bucket for the extracts:** the first suggestion. Releases are free, keep the git history small and need no other service.

## Consequences

- About 53 MB a month for seven languages, as one archive, so a month can be recalculated without downloading 4.3 GB again.
- The extracts become public with the repository, which is fine for extracts of open data. Proposals and AI answers must never go there, nor into logs or artifacts ([0016](0016-own-server-private-proposals.md)).
- The check runs several times a day, not daily, and asks about every month the site lacks: months come late and out of order.
- Seven languages peak at 2.73 GB, close to the 3 GB of the pipeline's container, so the workflow gives it 6 GB of the runner's 7.9 GB.
