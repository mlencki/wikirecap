# Data and processing rules

Titles use underscores exactly as in the dumps; replace them with spaces only for display.

## Source files

Base: `https://dumps.wikimedia.org/other`

| File | URL |
|---|---|
| Clickstream, per language | `/clickstream/{YYYY-MM}/clickstream-{code}wiki-{YYYY-MM}.tsv.gz` |
| Pageviews, all wikis | `/pageview_complete/monthly/{YYYY}/{YYYY-MM}/pageviews-{YYYYMM}-user.bz2` |

The day of publication varies, and the two files do not come together. Check that both exist.

### Clickstream

Tab-separated: `prev`, `curr`, `type`, `n`. Titles may contain quotes and commas, so do not use a CSV parser. `n` is a total for the whole month.

- `type` is `link`, `other` or `external`. Transitions are rows with `link` or `other`.
- For outside sources `prev` is `other-search`, `other-empty`, `other-internal`, `other-external` or `other-other`.
- Skip rows whose `curr` is the main page, and transitions whose `prev` is the main page. The main pages are listed in `pipeline/src/wiki.rs`, for every Wikipedia in the Latin alphabet that has a clickstream.
- Skip and count malformed rows: not 4 columns, a `type` that is none of the three, an `n` that is not a number, or an empty title.

### Pageviews

Space-separated, 6 or 5 columns: `project title [page_id] access total days`.

- Keep the projects of the chosen languages, such as `en.wikipedia`. The file is ordered by project, so reading stops after the last of them.
- One title has several adjacent rows, one per access method: `desktop`, `mobile-web` and `mobile-app`. Add them up while streaming.
- `days` is a list of letter + count: `A` = day 1 … `Z` = 26, then `[ \ ] ^ _` = 27–31. Example: `A21B16` means 21 views on day 1 and 16 on day 2.
- Rows without a page id have `null` in its column, or only 5 columns.
- A row is malformed when it has another number of columns, another access method, an empty title, a page id that is neither `null` nor a number, a list of days that is empty or cannot be read, a day that the month does not have, or a `total` that is not the sum of the days.

### Titles with quotes

Newer dumps write `The_"Big"_Cat` as `"The_\"Big\"_Cat"`: pageviews since 2023-03, the clickstream since 2024-04. Undo this in both files: when a title starts and ends with a quote and contains `\"`, remove the outer quotes and replace `\"` with `"`. Leave other titles alone, because older dumps have real titles such as `"Cat!"`.

## Step 1: articles and extract

An article is any `curr` title in the clickstream except the main page. Articles without pageviews are left out.

Join the pageviews by page id, because the clickstream uses one title for the whole month and the pageviews the title at the time of the view:

- Rows without an id count for the page with the most views under the same title. Until spring 2026 these were mostly the rows of the mobile apps ([T409358](https://phabricator.wikimedia.org/T409358)).
- A page belongs to the clickstream title under which it was read last. Compare the daily views from the last day backwards. This matters when a new article takes over the old title.
- Views under another title are moved to that title only when its clicks (all visits in the clickstream) exceed its views by more than 10%, and only if the move brings the two closer. If the other title is in the clickstream too, the same must hold for it. Start with the largest. Redirects carry the id of their target too, but the clickstream leaves most of their views out, so adding them all would inflate many articles.
- Without a known id, join by title. Drop views that match neither way.
- Titles with fewer than 100 views in the month are ignored, to save memory. Under one title, a page with fewer than 100 views counts for the title's main page.

Per article:

`title, daily[], total, desktop_share, from_search, from_empty, from_internal, from_external, from_other`

- `desktop_share` = desktop views / total, rounded half up to 4 places (0 when total is 0).
- `suspect` (probably bots; left out) = total ≥ 100,000 and desktop share ≤ 0.05 or ≥ 0.90.

The **extract** holds, per language:

- the 5,000 most read non-suspect articles of the month;
- the 200 most read non-suspect articles of each day, if not already included, so that the daily top 200 is complete;
- suspect articles, in a separate file;
- every transition touching any of these articles, with its type (`link` or `other`);
- unmatched titles: those found in only one of the dumps, with at least a tenth of the views (or clicks) of the last article in the monthly top. An article renamed after the month ended is here twice: the old title with views and a page id, the new one with clicks. This allows a repair without a new download.

`pipeline/tests/fixtures/2026-11/expected.json` holds the row counts of November 2026 per language, to compare an extract of that month with.

Dumps are streamed and never stored. All later steps use only the extract and the Wikipedia API.

### Files of an extract

`data/extracts/{YYYY-MM}/` contains, for every language, `{code}-articles.tsv.gz`, `{code}-suspects.tsv.gz`, `{code}-transitions.tsv.gz` and `{code}-unmatched.tsv.gz` (all with a header), and one `manifest.json` with counts and sources. Articles are sorted by total views, so the first 5,000 rows are the monthly top. Stories use only those; the rest are for daily views.

- `task extract -- 2026-11 --languages es` adds a language to a finished month and does not touch the others. `pageviews_rows` in the manifest then adds up the runs.
- A language whose clickstream is missing in a month (16 of them start in 2024-08) is skipped with a message. A month in which no chosen language has one is skipped if its pageviews exist. If they do not, the month is not published yet, and the run fails.
- An article missing from a month had at most `lowest_top_views` views in it (see the manifest). This limits the error when months are added up.

The release `data-{YYYY-MM}` of the repository holds the extract as `wikirecap-extract-{YYYY-MM}.tar`, to be unpacked in `data/extracts/`. The monthly run uses it instead of the dumps, adds a language that it lacks, and never replaces it with an archive of fewer languages. A run that cannot extract one of its languages fails before anything is kept. If an upload fails, the release can be left without its archive, and then every run of that month fails at the download: delete the release, and the next run makes it again.

### Views in the website's database

The `articles` files of a month are copied into the table `article_views` of the website: one row per language, month and title, with the views of every day as an array, the total and the five `from_*` counts. `task web:import -- 2026-11` does it together with the proposal, `task web:import-views` for every extracted month, and the monthly run sends the files to the site. The command under them is `views:import <folder of a month>`; `--lang de` loads one language.

Importing a month again replaces its rows. Every file is checked before anything is stored, and a fault stops the import and changes nothing. Invalid UTF-8 in a title is stored as U+FFFD.

The year view is one query on this table (`web/src/years.rs`):

- It counts only months that are published in that language and have their views loaded.
- A title of which at least 90% of the clickstream visits of the year had no source is left out: that is traffic of programs. A title without any clickstream visits in the year stays. In a year with months of both kinds only the months with a clickstream know the visits, and they decide for the whole year.
- Years are added up by title, so an article that was renamed during a year counts as two.

## Step 2: stories

1. Take the top 5,000 articles and the transitions between them; ignore self-links.
2. Weight of an undirected pair: `w(a,b) = (n(a→b) + n(b→a)) / max(1, min(total(a), total(b)))`.
3. Drop pairs with `w < 0.03`. Multiply the others by `(1 + max(0, r)) / 2`, where `r` is the Pearson correlation of the two articles' daily views. Articles read on different days then count half as much.
4. Run weighted Leiden (modularity) with resolution 2.0 and seeds 1 to 20, and keep the result with the highest modularity.
5. Communities of at least 2 articles are stories.

Per story:

- `members`: by total views, descending, then title.
- `lead`: the first member.
- `daily`: sum of members' daily views.
- `strength`: `max(daily) − median(daily)`; for an even number of days the median is the mean of the middle two, rounded down.

Order stories by strength, descending, then lead.

## Step 3: groups

Compare the 30 strongest stories, using the 6 most read members of each. Two stories are joined when all three hold:

| Signal | Definition | Threshold |
|---|---|---:|
| timing | best Pearson correlation of the two stories' `daily`, over shifts of −2…+2 days, not below 0 | ≥ 0.8 |
| clicks | clicks between the compared members, both directions, where at least one end is the lead of its story / total views of the smaller story (all members) | ≥ 0.0009 |
| text links | share of member pairs (A × B) where either article links to the other | ≥ 0.08 |

Groups are the connected components of joined stories. Components are found over all 30 stories, so two visible stories can be joined through one that is not shown.

Text links come from the Wikipedia API (`prop=links`). They are saved in `data/links/<month>/<lang>.json`, so a repeated run makes no requests unless a new article appears among the compared ones. The API gives the links as they are today, including those from templates, and only for the current title of an article.

Clicks between two side members are not counted, because they are often between general articles, such as countries. Two stories linked only through a third article are not joined; the review in step 4 can put them in one group.

## Step 4: review by AI

A language model gets the 30 strongest stories with all their articles (views, best day, strongest clicks) and the groups. It also gets the weak links: connections that alone hold at least 3 articles in a story. It answers with splits and groups; the instructions are in `pipeline/src/review.md`.

- Groups are joined first, then articles are split off. The group stays with the part that keeps the old lead, unless the lead is alone there: then the other part gets it. A single article that leaves does not become a story.
- A correction with an unknown story or title, or one that would leave nothing behind, is rejected as a whole and reported.
- The answer is saved in `data/reviews/<month>/<lang>.json` with the question, the instructions and the model. It is used again only when all three are the same. A saved file that cannot be read is asked for again.
- Without a usable answer the stories stay unchanged and the run prints a warning. `task propose` also lists it in `problems`, so the month is not published unreviewed (step 5). A monthly run started without the review sends nothing to the site.

The model is a setting: `--model` or `WIKIRECAP_MODEL`, written as `provider::name`, by default `anthropic::claude-haiku-5-5`. The key comes from the provider's usual variable, such as `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` or `GEMINI_API_KEY`. The instructions were tried only with Claude Haiku, so after a change of the model look at its corrections of a few months.

## Step 5: proposal

`task propose -- 2026-11` writes `data/proposals/<month>/<lang>.json` for every chosen language. Its JSON schema is made from `shared-types/src/lib.rs` and printed by the program's `schema` command.

- The 30 strongest stories with all their articles, in the order of step 2. The website decides how many to show, so a story that the review removes brings up the next one. Its own order is another: the story with the most read article comes first (`web/src/stories.rs`).
- Per article: total and daily views, sources, and the 12 strongest incoming and outgoing transitions. Per story: strength and the clicks between members.
- `kind` says what the month is made from. The pipeline always writes `stories`; the other kind is `most_read` ("Months before the clickstream").
- Groups and corrections give stories by number, counted from 1.
- `review` holds the corrections from step 4, kept apart from the stories, which are as step 3 left them. The website applies them when it stores the month (`web/src/stories.rs`), and `task stories` in the pipeline (`pipeline/src/review.rs`). Both call one function with the rules above, `shared-types/src/corrections.rs`.

The run fails with an error, and lists `problems` in the document, when:

| Check | Limit |
|---|---:|
| days without views, or an article without views for all days | none |
| malformed rows in either dump | 0.1% of all rows |
| stories | at least 30 |
| articles in the largest story | at most 250 |
| a review that was asked for with `--review`, but failed | none |

The checks of stories look at them after the review, as readers will see them. The limit of 250 is there to catch stories glued together by a fault, not big events. Corrections that were rejected are only counted in the output; `task stories` shows them.

A chosen language that the extract does not have is skipped with a warning. The run stops before anything is asked or written when the extract has none of them, is of another month, or was made with a smaller `--top`. The output never contains titles.

## Months before the clickstream

A month from before the first clickstream of its language, back to 2007-12, is a **most read month**. The clickstream begins in 2017-11 for English, German and Spanish and in 2018-01 for French, Italian, Polish and Portuguese.

These months were processed locally, once ([adr/0027](adr/0027-most-read-months-built-outside.md)). The monthly run does not make them.

The document of such a month has the same form, with `kind` set to `most_read`:

- The 50 most read articles with their total and daily views, in stories of one title or several. The most read title of a story comes first, and so does the story with the most read title.
- No clicks: `clicks`, `incoming` and `outgoing` are empty and the sources are 0. `groups` and `review` are empty too; the website would not use them. `strength` must be there, as in every document, but the website does not use it.

Which titles stand together in a story was decided in two steps:

1. From the data: two of the 50 titles were candidates when both had a spike (the highest day at least 2.5 times the median day) and their daily views correlated at 0.8 or more. Days that are missing at the source were left out.
2. A language model (Claude Sonnet 5.6) got the 50 titles with their views and peak days, and the candidates, and answered with the final stories. It could drop a candidate, join candidates, and add titles of the list by its own knowledge. It was told to join only what a reader would find obvious and to leave a title alone when unsure. A title that was not on the list was ignored, and a title named twice stayed in its first story.

So the views come from the data, but that titles belong together came from the model, and it may have been wrong. This is not the review of step 4, which corrects stories made from clicks.

Their extracts are in the releases too, in the same format. They hold the articles of each language, and clicks only where a clickstream exists.

The documents are imported by hand, with their daily views, which the year view needs. For some days no counts exist at the source: such a month lists them in `problems` ("days without views"), so it is imported without `--publish` and then published by hand, and the days stay empty on the line of days.

Where the counts are from, and what was counted, depends on the period:

| Months | Source | Counts |
|---|---|---|
| from 2015-05 | Wikimedia, `pageview_complete` | views as today |
| 2011-11-16 to 2015-04 | Wikimedia, `pagecounts-ez` and `pageview_complete` | requests to the desktop site, automated ones included |
| 2007-12-09 to 2011-11-15 | University of Trento, "Wikipedia pagecounts-raw sorted by article" | the same |

The lists of months before 2015-05 leave out titles that technical request names such as `Index.html` lead to, titles of one character, former main pages, and a few articles chosen by hand whose traffic was automatic. They were taken out of the article tables, so neither the month nor the year view has them. The next titles moved up, so a list is still full; other automatic traffic stayed in the counts.

A title whose letters were broken at the source (it holds the replacement sign U+FFFD) names no article and was left out, in every month before 2018.
