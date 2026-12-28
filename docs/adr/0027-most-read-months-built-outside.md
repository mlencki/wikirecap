# 0027. Months before the clickstream show the most read articles, and are built outside the repository

- Status: accepted
- Date: 2026-12-26

## Context

Stories come from the clicks between articles, and Wikimedia publishes those only from November 2017 (English, German, Spanish) or January 2018 (French, Italian, Polish, Portuguese). How often each article was read is known back to December 2007. Those months can show what people read, but not which articles they read together.

Reading them takes much more than the monthly run does: three file formats on two servers, titles that are raw request paths, and today's redirects. They are finished months, so all this is needed once.

## Decision

- **A month has a kind.** It is `stories` or `most_read`, stands in the document (`kind`) and is stored with the month (`months.kind`). A document without it is a month of stories.
- **The site answers by the kind.** A most read month holds the most read articles, in stories of one title or several. A story of several titles has a page, as in a month of stories, but without streams, and there a title opens Wikipedia. A story of one title has no page and opens Wikipedia from the month. There are no article views, because they are made of clicks. What a kind means is decided in one place on the server, `web/src/stories.rs`; the pages are told what their titles open. A story opens in the same way in every month.
- **The old months are built once, on an ordinary computer, by a program that is kept outside this repository.** Their finished documents are imported by hand. The repository keeps the monthly run for new months and what the site needs to show the old ones.
- **Obvious titles of a most read month are joined into stories, by the data and a language model together.** Two titles are candidates when both have a spike and their daily views go together. The model gets the 50 titles and the candidates and answers with the final stories; it may drop candidates, join them and add titles by what it knows of the world. This is done by the program outside, and is another step than the review of stories made from clicks ([0010](0010-review-by-a-language-model.md)). The rules are in [data.md](../data.md).
- **A month with days that are missing at the source is published by hand.** The check for days without views would hold it back, so it is imported without `--publish` and then published. The gap stays visible on the line of days, and the About page describes it.

## Options considered

- **Keep the readers of the old files in the pipeline:** anyone could make the old months again. But it is code to maintain and review that no monthly run ever uses.
- **A second type of document:** the import, the database and the page of the month would each need a second path. A most read month fits the existing document: its stories have one title or several, without clicks.
- **A second component for the page:** the cloud, the days and the arrows are the same. Only where a title leads differs, and the page already had both kinds of link.
- **A page for a story of one title too:** every title would open in the same way, but the page would show one title that the month already shows.
- **Read the raw hourly files of 2007 to 2011:** the original source, but about 2 TB (an estimate). The daily files made from them are 518 GB.
- **Join titles by the data alone:** no model and nothing to doubt but the thresholds. Tried on five months in seven languages, it joined unrelated titles that peaked on one day, and missed titles of one event that peaked on different days, such as the players of one tournament.
- **Leave every title alone:** nothing can be joined wrongly, but titles of one event stand scattered over the screen.
- **Leave the site at 2018:** nothing to build, but ten years of what people read would be missing although the data is public.

## Consequences

- The months stored before need no import: the new column says `stories` for them, and the version of the document stays 1.
- The data of the old months cannot be made again from the repository alone. The sources and the rules are in [data.md](../data.md); the method is kept with the program outside.
- In a most read month, that titles belong together is what a model says, not what readers did. It can be wrong, and nobody read all the answers; they are saved with a reason for each story, with the program outside. The views are always those of the data. The About page says that a grouping can be wrong and that the numbers are the counted views.
- The page of such a story says only that its articles are related, never that they were read together or on the same days: the model also joins titles of one event that peaked on different days.
- Months of different periods are not counted alike: before May 2015 there are only requests to the desktop site, automated ones included. Titles that technical request names lead to, titles of one character, former main pages and a few articles with automatic traffic, chosen by hand, are left out of their lists; which ones is written in a list for each language, kept with the program outside. Other automatic traffic stays in. The About page says so; the page of a month does not.
- A new month whose clickstream is late does not become a most read month: the pipeline here makes only months of stories.
- A change of the document has to keep reading most read months too, because they cannot simply be made again.

## Links

[data.md](../data.md), "Months before the clickstream"; [architecture.md](../architecture.md), "Stored data"; `shared-types/src/lib.rs`, `web/src/stories.rs`, `web/resources/js/links.ts`.
