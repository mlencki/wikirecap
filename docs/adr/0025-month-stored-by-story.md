# 0025. A month is cut into what its pages need when it is stored

- Status: accepted
- Date: 2026-12-26

## Context

Every page of a month, a story or an article needs a small part of the document of its month, and the document is 1.5 MB of JSON on average, for a page of 10 to 40 kB. Under many requests at once, reading whole documents takes every processor and all the memory of the server. A month changes about once a month and is read all the time, so the work belongs where it is stored.

## Decision

- What the pages need is made once, when a month is stored, in the same transaction as the document, and no request reads the document:
  - `months.titles`: the titles of every story after the review. The text behind every page, the sitemap and the year page need only these.
  - `months.overview`: the stories as the page of the month shows them, with the daily views of at most 8 articles each. In a column of its own, because the pages of stories and articles do not need it, and PostgreSQL does not read a large column that is not asked for.
  - the table `stories`: one row for each story after the review, found by the month and the title of its lead, with its members and the clicks between them.
- The corrections of the review are applied then too.
- The server keeps no months in memory.
- The column `months.proposal` stays and is still written, though no request reads it. From it a migration can cut the months in another way.

## Options considered

- **Keep the months read last in memory:** cheap only for the months that are kept, and its memory grows with the requests in flight.
- **Keep each finished page in the framework's cache:** the cache is in the database, so every page would be stored a second time there.
- **Read parts of the document with JSON queries:** PostgreSQL still unpacks the whole document for each, and the query would have to repeat the review.
- **One row per article:** an article page would read less, but a story page would read up to hundreds of rows, for a part that is already small.
- **The same pieces in a table of their own beside `months`:** one more join for every page, and nothing gained: a column that is not selected costs nothing.

## Consequences

- A page reads the titles of its month and one story, or the overview, whichever month it is: 150 requests a second for random pages of every month are answered in 9 ms (median) with 45 MB.
- What is stored depends on code: the rules of the review, which stories have a page, how many articles the page of a month gets, and the types `StoredStory`, `Title`, `Member` and `MemberClicks`. A change of these needs a migration that calls `cut_stored_months` again.
- A start with such a migration takes minutes, because every stored month is read once. The site answers nothing until then, so `compose.prod.yml` gives its health check ten minutes before a failure counts.
- The database holds most of each month twice: 480 MB more for 749 months.

## Links

[architecture.md](../architecture.md), "Stored data"; `web/src/imports.rs`, `web/src/stories.rs`, `web/src/models/`.
