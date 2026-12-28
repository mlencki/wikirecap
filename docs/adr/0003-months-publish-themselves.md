# 0003. A month publishes itself when its checks pass

- Status: accepted
- Date: 2026-12-21

## Context

A month could be looked at and corrected before it becomes public, or appear by itself. The first needs a person every month.

## Decision

A month is public as soon as the monthly run has produced it and its checks pass. Nobody looks at it first; a person acts only when a problem appears.

- A month whose checks fail is not published, and whoever runs the site is told what failed. That is the one safety net.
- A wrong month is withdrawn by hand with `task web:hold`.
- Whoever runs the site is notified when a month is published and when a run or a check fails.

## Options considered

- **A private preview with corrections by hand:** somebody signs in, corrects the stories of each month and publishes it, or a timer does after some days. It needs accounts, forms and a person every month.
- **PocketBase as the backend:** rejected while months were still to be corrected by hand, because that logic would still have been written by hand.

## Consequences

- The review by a language model ([0010](0010-review-by-a-language-model.md)) and the checks matter more, because no person stands behind them.
- The monthly run hands every language to the site, which publishes it when its document lists no problems ([0022](0022-shared-token-for-the-monthly-run.md)). Loading a month by hand still works.
- The site starts the run by itself ([0023](0023-watcher-in-its-own-container.md)), so no person is needed from the dump to the public month.
- An e-mail tells which languages of a month are public, which were held back, or that the run failed ([0026](0026-watcher-sends-the-mail.md)).
