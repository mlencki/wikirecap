# 0013. PostgreSQL, with each proposal in one `jsonb` column

- Status: accepted
- Date: 2026-12-20

## Context

The website stores one document per month and language, a few MB in all.

## Decision

PostgreSQL, with each proposal in one `jsonb` column. It is the option with the least to look after: one service and one backup.

## Options considered

- **SQLite with Litestream:** a file and its replication are more to look after than one database service with its backup.
- **MongoDB:** a separate service for a few MB.
- **Plain JSON files on the server:** history and interrupted writes would need own handling.
- **PocketBase:** see [0003](0003-months-publish-themselves.md).
- **Months as files and pull requests in the repository, with Cloudflare previews:** proposals would be visible in a public repository.

## Consequences

- A stored document is read with today's types, so a new field needs a default or a new version ([architecture.md](../architecture.md), "Stored data").
- Every page of a month reads its whole document.
