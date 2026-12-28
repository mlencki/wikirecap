# 0005. The website orders stories by their most read article

- Status: accepted
- Date: 2026-12-22

## Context

There are two natural orders of stories: by strength, as the pipeline sorts them, and by views.

## Decision

The website shows the story with the most read article first. The pipeline keeps its order by strength for choosing the 30 stories.

## Options considered

- **The order by strength on the website too:** not taken. The page is about what people read, so its order follows views.

## Consequences

Strength decides which stories enter the document, not where they stand.

## Links

[data.md](../data.md), step 5.
