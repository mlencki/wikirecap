# Product

## What it is

A public site that shows what people read on Wikipedia in a month. A **story** is a set of articles people read together, for example a film, its director and its cast. A **group** joins stories about one topic.

- Each Wikipedia has its own stories. The site knows seven languages: English, French, German, Italian, Polish, Portuguese and Spanish. A language appears once it has a published month. The interface is English.
- Months from before Wikimedia published clicks, back to December 2007, show the most read articles ([data.md](data.md), "Months before the clickstream").
- Only the popular articles of a month, not the whole of Wikipedia.
- It is run by one person and is not commercial.

## Name and wording

- Name: **WikiRecap**. Subtitle: "What people read on Wikipedia, {month} {year}".
- "Wikipedia" may appear in descriptive text, but not in the product name or domain. Do not use Wikimedia logos or copy Wikipedia's look ([adr/0001](adr/0001-scope.md)).
- Every page says in the footer: "Not affiliated with the Wikimedia Foundation." Next to it, "About this site" leads to one page that says what the site is, where the numbers come from, that it is not affiliated, who made it and how to write to them, and what happens with a visitor's data. A panel of its own says that the site is not part of Wikipedia and asks readers to support Wikipedia. Its link leads to Wikimedia's own donation page: the trademark policy allows links, not fundraising with the marks, so this site never collects money.

## Addresses and search engines

- `/` leads to the newest published month.
- Every month and every story with a page has its own title, description and picture for link previews, set on the server so that programs see them without scripts.
- `/sitemap.xml` lists one map per language. A map holds the published months, their stories with a page and the years; the English one also has the About page. Article views are left out ([adr/0015](adr/0015-pages-without-scripts-and-sitemaps.md)).
- `robots.txt` asks crawlers that collect pages to train AI models to stay away (`web/resources/views/robots.html` names them). Search engines, link previews and agents that open a page for a person are welcome.

## Privacy

No page sets a cookie, so no consent banner is needed. There is no analytics, and fonts come from our server. The browser asks other servers for two things only: the preview of an article, from Wikipedia, and a short report to Sentry when a script of the page fails ([architecture.md](architecture.md), "Errors"). The header `Cross-Origin-Embedder-Policy: credentialless` keeps Wikimedia's cookies out.

Before anything adds a cookie or a request to another server, change the privacy notice on the About page. Visits are counted from the log of the proxy ([adr/0018](adr/0018-visits-from-the-proxy-log.md)).

## The month, step by step

The workflow `Month` does steps 2 to 6. The site starts it, or a person does.

1. **Start.** The site checks several times a day whether Wikimedia has published the files of a month it lacks.
2. **Extract.** The dumps become an extract: the most read articles of each language and the clicks between them.
3. **Stories.** Articles read together form stories; related stories form groups.
4. **Review.** A language model reviews the strongest stories. Its corrections that fit the data are applied automatically.
5. **Checks.** Suspicious results, such as missing data or one huge story, are flagged.
6. **Publish.** A month whose checks pass is public at once. One whose checks fail is stored, but not published.
7. **Notify.** Whoever runs the site gets an e-mail: which languages are public, which are held back, or that the run failed.

Nobody looks at a month before it is public; the checks are the only safety net. If a published month turns out wrong, `task web:hold -- 2026-11` withdraws it. `task web:publish -- 2026-11` publishes one that was held back (`--lang pl` for one language).

## Views

Look and animations: [design.md](design.md). No view scrolls, on any screen.

1. **Month:** the most read stories fill the screen like a cloud, related ones side by side. Clicking a story opens it. A line below shows the views of every day; choosing or playing the days shows every title as big as it was read that day. Arrows, the arrow keys and a swipe lead to the months before and after.
2. **Story:** its articles, with streams for the clicks between them. Clicking a title opens the article.
3. **Article:** the article in the middle, where its readers came from on one side (search engines, other websites, other Wikimedia sites, unknown, other articles) and where they went on the other. The title in the middle and articles outside the story open Wikipedia; another title of the story opens its own view. Resting the pointer on an article shows its preview from Wikipedia.
4. **Year** (`/en/2026`): the month view for a whole year, with the forty most read articles of its published months, each alone, as many as fit. The line plays the year in steps of seven days. Clicking a title opens it in the month in which it was read most. The year is opened in the list of months. A year that is not over says which months it covers ("January to November"); one with a month missing in between says how many it has ("10 months").

In a month from before the clickstream a story has no streams and there is no article view: its titles open Wikipedia. A story of a single title has no page either; its title opens Wikipedia from the month.

The browser's Back button works at every step, Escape goes one view up, and everything can be reached with the keyboard. No statistics panels or dashboards.

## Growth over time

The data has views for every day, so titles grow and shrink in the month and the year. Clicks between articles are published only as monthly totals, so the story and article views have no days, and there are no stories of a whole year.

## Out of scope

- Searching for any article, or a path from article X to Y.
- Wikipedias that are not written in the Latin alphabet.
- A screen of its own for browsing older months: the arrows and the list of months lead to every one.
