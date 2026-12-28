# 0015. A plain list for programs that run no scripts, and one sitemap per language

- Status: accepted
- Date: 2026-12-21

## Context

Most search engines and the crawlers of AI search run no scripts. They got 0 words and 0 links from every page.

## Decision

- The server builds a plain list of what the page shows into the page. The scripts remove it when they start.
- There is one sitemap per language under an index, with `lastmod`. Stories are in it, articles are not.
- Each language has its own titles, phrased as people search; years are links; `WebSite` and breadcrumbs are given as structured data; every story and article has one canonical address; the fonts are asked for together with the scripts.
- The pictures for link previews are drawn on the server with `resvg` (SVG to PNG).

## Options considered

- **Inertia's server-side rendering:** the cloud cannot be laid out on the server, because it measures the screen and waits for fonts. It would give an empty stage and a Node process in production.
- **Articles in the sitemap:** about 73,700 pages without a sentence of their own would mostly be "crawled, not indexed". One article comes back in up to 86 of 107 months.
- **`hreflang` between the languages:** wrong here, because the pages of two languages show different content. Right only once the interface is translated.
- **`ItemList` as structured data:** Google shows it only for courses, films, recipes and restaurants. `Dataset` fits only when a month can be downloaded.
- **Pictures by a browser on the server:** too heavy for a few requests a month. **SVG as the picture:** most chats do not accept it.

## Consequences

- The index keeps each map under the limit of 50,000 addresses as languages are added.
- Articles stay reachable through their stories, and may be indexed. After the launch the indexing report of Search Console shows whether `noindex` is worth it for them.

## Links

[design.md](../design.md), "Without scripts"; Google on [JavaScript](https://developers.google.com/search/docs/crawling-indexing/javascript/javascript-seo-basics), [sitemaps](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap), [localized versions](https://developers.google.com/search/docs/specialty/international/localized-versions) and [spam policies](https://developers.google.com/search/docs/essentials/spam-policies); Bing on [`lastmod`](https://blogs.bing.com/webmaster/february-2023/The-Importance-of-Setting-the-lastmod-Tag-in-Your-Sitemap); [resvg](https://github.com/linebender/resvg).
