# 0016. Own server; proposals stay out of the repository

- Status: accepted
- Date: 2026-12-19

## Context

The site is to run on a server of its own. The repository is public, but a month that is not published must not be readable.

## Decision

The site runs on an own server. Proposals are kept out of the repository, so the repository can be public.

## Options considered

- **Months as files in the repository:** see [0013](0013-postgresql-one-jsonb-column.md).

## Consequences

- Logs and history must be fit for a public repository at all times: no proposals, secrets, server addresses or e-mail addresses.
