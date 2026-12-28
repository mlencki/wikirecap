# 0002. Polish, English and five more languages

- Status: accepted
- Date: 2026-12-21

## Context

The site started with the Polish and the English Wikipedia. A language can be added only when Wikimedia publishes its clickstream, because stories come from it.

## Decision

Five more languages: German, French, Spanish, Italian and Portuguese.

## Options considered

- **All 21 other Wikipedias in the Latin alphabet that have a clickstream:** more to run and to look after than the first version needs.

## Consequences

- The five were tried on 2026-11 and passed every check without a change of thresholds. Their past months go back to 2018-01.
- Seven languages in one run need more memory than the pipeline's container has ([0011](0011-monthly-run-in-github-actions.md)).
