# 0010. A language model reviews the stories

- Status: accepted
- Date: 2026-12-20

## Context

Clicks alone can chain an atrocity to unrelated entertainers. Telling such topics apart needs the meaning of the articles; no variant of the algorithm did it without breaking good stories.

## Decision

- A language model, now Claude Haiku, reviews the stories through the API. Its corrections that fit the data are applied automatically.
- It may split stories, remove articles and add groups, but not break up groups.
- The model and its provider are a setting, not part of the code, so the project does not depend on one company.
- This is an exception to the rule of free components.

## Options considered

- **Letting it break up groups:** a group already has three signals behind it, and in the trial the only clearly wrong correction broke up a correct group.
- **Repairing the stories by the algorithm alone** (higher resolution, CPM, cutting weak links): each variant broke good stories before it repaired most of the bad ones.

## Consequences

- Two runs of the same question give partly different corrections: in December 2026 about 60% of the splits came back in a second run. The model repaired 13 to 14 of 15 clear mistakes.
- Since [0003](0003-months-publish-themselves.md) nobody sees the corrections before publication. A review that was asked for and failed stops the month.

## Links

[data.md](../data.md), step 4.
