# 0017. Errors of the live site go to Sentry

- Status: accepted
- Date: 2026-12-21

## Context

Whoever runs the site has to learn about errors on the live site, in the backend and in the browser, free or at a low cost.

## Decision

Hosted Sentry, free plan (one user, 5,000 errors a month, kept for 30 days), EU region, for the backend and the browser. It groups errors into a list. No IP addresses, replay or tracing are sent.

## Options considered

- **An own hook with ntfy:** about 100 lines of own code. Nothing goes to another company, but it has no list of errors with grouping.
- **Sentry on the own server:** needs at least 7 GB of memory, too much for a small server.
- **Bugsink or GlitchTip on the own server:** light enough (from about 100 and 256 MB), but one more service to update and back up. Both also have hosted plans in the EU: GlitchTip is free for 1,000 errors a month.

## Consequences

Sentry is a US company, so the data processing addendum is accepted, and the About page says that reports of errors go to a third-party service, without its name. Events are stored in Germany; the account and the keys stay in the US. What is sent and what never is: [architecture.md](../architecture.md), "Errors".

## Links

[prices](https://sentry.io/pricing/), [where data is stored](https://docs.sentry.io/organization/data-storage-location/), [what the browser script sends by default](https://docs.sentry.io/platforms/javascript/data-management/data-collected/), [data processing addendum](https://sentry.io/legal/dpa/), [needs of an own Sentry](https://github.com/getsentry/self-hosted/blob/master/install/_min-requirements.sh), [Bugsink](https://www.bugsink.com/docs/single-server-production/), [GlitchTip](https://glitchtip.com/documentation/install). Read on 2026-12-21.
