# Architecture decision records

Write a new record when a choice about the product, the architecture or a technology would be costly to undo, or when somebody would otherwise ask why; everyday working rules go to `CONTRIBUTING.md` or [rust.md](../rust.md). Take the next number, copy the sections of an existing record and add a line to the table. A record says what holds now: when a decision changes, rewrite its record.

Decided does not mean built: a record whose decision is not built yet says so in its status.

| Number | Decision | Status | Date |
|---|---|---|---|
| [0001](0001-scope.md) | Scope: the month's most popular stories, nothing more | accepted | 2026-12-19 |
| [0002](0002-languages.md) | Polish, English and five more languages | accepted | 2026-12-21 |
| [0003](0003-months-publish-themselves.md) | A month publishes itself when its checks pass | accepted | 2026-12-21 |
| [0004](0004-monthly-stories-daily-views-yearly-recap.md) | Stories stay monthly; titles grow by day, and a year adds them up | accepted | 2026-12-21 |
| [0005](0005-order-of-stories.md) | The website orders stories by their most read article | accepted | 2026-12-22 |
| [0006](0006-frontend-fills-the-screen.md) | The frontend: no scrolling, titles fill the screen | accepted | 2026-12-20 |
| [0007](0007-rust-for-the-pipeline.md) | Rust for the pipeline | accepted | 2026-12-19 |
| [0008](0008-leiden-in-memory.md) | Leiden in memory with `network_partitions`, no graph database | accepted | 2026-12-20 |
| [0009](0009-separate-stories-with-groups.md) | Separate stories, with groups above them | accepted | 2026-12-19 |
| [0010](0010-review-by-a-language-model.md) | A language model reviews the stories | accepted | 2026-12-20 |
| [0011](0011-monthly-run-in-github-actions.md) | The monthly run is in GitHub Actions, its extracts in GitHub Releases | accepted | 2026-12-20 |
| [0012](0012-laravel-rust-inertia-react.md) | Laravel Rust with Inertia and React for the website | accepted | 2026-12-20 |
| [0013](0013-postgresql-one-jsonb-column.md) | PostgreSQL, with each proposal in one `jsonb` column | accepted | 2026-12-20 |
| [0014](0014-daily-views-in-one-table.md) | Daily views in one table; the year is a query | accepted | 2026-12-21 |
| [0015](0015-pages-without-scripts-and-sitemaps.md) | A plain list for programs that run no scripts, and one sitemap per language | accepted | 2026-12-21 |
| [0016](0016-own-server-private-proposals.md) | Own server; proposals stay out of the repository | accepted | 2026-12-19 |
| [0017](0017-errors-to-sentry.md) | Errors of the live site go to Sentry | accepted | 2026-12-21 |
| [0018](0018-visits-from-the-proxy-log.md) | Visits are counted from the proxy's log, without a script or cookies | accepted | 2026-12-21 |
| [0019](0019-scope-of-browser-tests.md) | Browser tests cover what a visitor does | accepted | 2026-12-21 |
| [0020](0020-agpl-licence.md) | The code is under AGPL-3.0 | accepted | 2026-12-28 |
| [0021](0021-site-as-a-container-image.md) | The site is deployed as a container image built in GitHub Actions | accepted | 2026-12-24 |
| [0022](0022-shared-token-for-the-monthly-run.md) | The monthly run shows a shared token to the site | accepted | 2026-12-25 |
| [0023](0023-watcher-in-its-own-container.md) | The site looks for new dumps in a container of its own, with a long-running command | accepted | 2026-12-25 |
| [0024](0024-deployment-by-a-webhook.md) | GitHub Actions asks the server to deploy, and the server pulls | accepted | 2026-12-25 |
| [0025](0025-month-stored-by-story.md) | A month is cut into what its pages need when it is stored | accepted | 2026-12-26 |
| [0026](0026-watcher-sends-the-mail.md) | The watcher sends an e-mail when a run has ended, through Resend | accepted | 2026-12-26 |
| [0027](0027-most-read-months-built-outside.md) | Months before the clickstream show the most read articles, and are built outside the repository | accepted | 2026-12-26 |
| [0028](0028-titles-rise-from-the-row-behind.md) | Titles rise from the row of the text behind them, the lead first, then a wave | accepted | 2026-12-28 |
| [0029](0029-only-the-last-picture-is-kept.md) | The server keeps only the preview picture it drew last | accepted | 2026-12-28 |
