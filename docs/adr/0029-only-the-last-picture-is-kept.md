# 0029. The server keeps only the preview picture it drew last

- Status: accepted
- Date: 2026-12-28

## Context

Every month, every year and every story with a page has a picture for link previews, drawn on the server when it is asked for ([0015](0015-pages-without-scripts-and-sitemaps.md)). Drawing takes a whole processor for about 0.11 s, so pictures are drawn one at a time.

Kept in the framework's cache, which is a table of the database, they are bounded only by how long they are kept. The addresses of all of them stand in pages that the sitemaps list. There are 27,689 (1,596 months, 140 years and 25,953 stories, 2026-12-28), about 190 kB each and a third more as the text that the cache holds: 7 GB in the database after one program has asked for each once.

## Decision

- The server keeps one picture, the one drawn last, in its own memory, with everything that is drawn on it. A request for the same picture gets it; any other is drawn and takes its place.
- Whoever draws holds the lock of that place, so pictures are still drawn one at a time, and those who waited for the same picture find it there.
- Browsers and other caches may keep a picture for an hour, as before.

## Options considered

- **The framework's cache, for a shorter time:** the size would still depend on how fast somebody asks, not on a number we chose.
- **The framework's cache for months and years only,** because they are fewer: still 1,736 pictures and more than 400 MB, and two rules instead of one.
- **Keep nothing:** the least code. But a link that is shared is asked for by many programs in the same moment, on some networks by every server that shows it, and each would wait for a drawing of its own.
- **The last pictures up to a number, in memory:** saves drawings when several links are shared at once, but nothing we measured gives the number.

## Consequences

- Pictures take no room in the database. The kept picture takes about 200 kB of memory whatever is asked for; this number does not cover the requests that wait or the drawing under way.
- A request for the kept picture also waits for the drawings ahead of it.
- Two links shared at the same moment can redraw each other's picture each time.
- The program does not bound the number of requests that wait. The limit of requests in front of the server is what bounds it.
- A picture asked for again after another one is drawn again. That costs 0.11 s of one processor. One drawing at a time slows the pages a little (the page of a month from 57 to 82 ms with 10 visitors, measured on 2026-12-22) and does not stall them.
- A program that asks for every picture keeps one processor busy while it does, each time it comes. A limit of requests belongs in front of the server.

## Links

[architecture.md](../architecture.md), "Stored data"; `web/src/http/handlers/pictures.rs`.
