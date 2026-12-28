# 0014. Daily views in one table; the year is a query

- Status: accepted
- Date: 2026-12-21

## Context

A month is baked into one document. Views across months, such as a year, would each need a new step in the pipeline and a new import.

## Decision

The daily views of every extracted article stand in one table of the website, `article_views`. The year is a query on it.

## Options considered

- **A new bake in the pipeline for each view:** what the table avoids.
- **One row per article and day:** simpler to filter, but several times larger than a row per month with the days in an array.

## Consequences

- 1.17 million rows for 107 months of two languages, 411 MB with indexes.
- Stories stay monthly documents ([0004](0004-monthly-stories-daily-views-yearly-recap.md)).
