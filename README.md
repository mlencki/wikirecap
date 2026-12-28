<h1 align="center">WikiRecap</h1>

<p align="center">
  <strong>What people read on Wikipedia last month:</strong><br>
  the biggest stories, the articles in them, and how readers moved between those articles.
</p>

<p align="center">
  <a href="https://wikirecap.com"><strong>wikirecap.com</strong></a>
</p>

<p align="center">
  <a href="https://www.youtube.com/watch?v=O2O4rMgaef4">
    <img src="https://img.youtube.com/vi/O2O4rMgaef4/maxresdefault.jpg" alt="Watch the WikiRecap trailer on YouTube" width="720">
  </a>
</p>

## What it is

Every month Wikimedia publishes how often each article was read and how many readers clicked from one article to another. WikiRecap turns those two files into a picture of the month.

- A **story** is a set of articles that people read together, for example a film, its director and its cast. A **group** joins stories about one topic.
- Months from before Wikimedia published clicks, back to December 2007, show the most read articles.
- Each language of Wikipedia has its own stories. The site knows seven: English, French, German, Italian, Polish, Portuguese and Spanish.
- Every number on the screen comes from the data. Nothing is scrolled: each view fills the screen, on a monitor and on a phone.

| Month | Story | Article |
|---|---|---|
| [![The month: its most read stories as a cloud of titles](docs/images/month.png)](docs/images/month.png) | [![A story: its articles and the clicks between them](docs/images/story.png)](docs/images/story.png) | [![An article: where readers came from and where they went](docs/images/article.png)](docs/images/article.png) |
| The most read stories fill the screen. A line of days below lets every title grow and shrink as it was read. | The articles of one story, with streams for the clicks between them. | Where readers came from and where they went next. |

The pictures use made-up titles, as the tests do. A fourth view adds the months up to a **year**.

## How it works

```
Wikimedia dumps ──► pipeline (Rust) ──► one JSON document per language and month ──► website
                       extract, stories,                                              months, stories,
                       groups, review, checks                                         articles, years
```

1. **Extract.** The dumps are streamed, never stored. What is kept is an extract: the 5,000 most read articles of each language and the clicks between them.
2. **Stories.** Articles that were read together are found with the Leiden algorithm on the clicks, weighted by how alike their daily views were.
3. **Groups.** Stories that peaked together, share clicks and link to each other in their text form a group.
4. **Review.** Optionally a language model proposes corrections; only those that fit the data are applied.
5. **Checks.** A month with missing days, malformed rows or one huge story is flagged and not published.

The website stores each document in PostgreSQL and draws it. Pages also work without scripts, for search engines and link previews. Visitors only read: there are no accounts, cookies or analytics scripts.

## Run it

You need Docker and [Task](https://taskfile.dev); everything else runs in containers. `task --list` shows every command.

**1. Make the data of a month.**

```sh
task up                   # build and start the pipeline's container
task extract -- 2026-11   # stream the dumps and keep the extract
task stories -- 2026-11   # print the strongest stories and groups
task propose -- 2026-11   # write the documents for the website
```

A run covers English and Polish unless you choose: `--languages de,fr` on each command. `task propose -- 2026-11 --review` asks a language model and needs an API key: copy `pipeline/.env.example` to `pipeline/.env` and fill it in.

**2. Show it.**

```sh
task web:up                            # build and start the website's container and its database
task web:setup                         # once, in a fresh copy
task web:import -- 2026-11 --publish   # load the month and make it public on this copy
task web:dev                           # http://localhost:8300
```

**3. Check your changes.**

```sh
task check         # pipeline: format, linter, tests
task web:check     # website: format, linters, types, tests
task web:browser   # browser tests in Chromium, with pictures of every view on six screens
```

## Built with

| Part | Made of |
|---|---|
| Pipeline | Rust; `network_partitions` for Leiden; `genai` for the language models of several providers |
| Website | [Laravel for Rust](https://laravel.com/rust) with Inertia, React, TypeScript and Tailwind; PostgreSQL |
| Motion | [Motion](https://motion.dev) for the flying titles, particles on Canvas 2D for the clicks |
| Tests | `cargo test` and proptest; vitest; Playwright in Chromium, Firefox and WebKit |

## Documentation

| Read | For |
|---|---|
| [docs/product.md](docs/product.md) | what it is, the monthly flow, the views |
| [docs/architecture.md](docs/architecture.md) | the parts and how they connect |
| [docs/data.md](docs/data.md) | source files, exact processing rules, output format |
| [docs/design.md](docs/design.md) | what the website looks and feels like |
| [docs/frontend.md](docs/frontend.md) | how the UI is built, and the browser tests |
| [docs/rust.md](docs/rust.md) | how the Rust part is written and tested |
| [web/README.md](web/README.md) | the website's layout, commands and conventions |
| [CONTRIBUTING.md](CONTRIBUTING.md) | the rules of the project and how a change reaches `main` |
| [docs/adr/](docs/adr/README.md) | the decisions, one record each: what was chosen, what was rejected and why |

## Data and credits

The numbers come from Wikimedia's public dumps: the [clickstream](https://dumps.wikimedia.org/other/clickstream/) and [pageview complete](https://dumps.wikimedia.org/other/pageview_complete/), both released into the public domain (CC0), and for the second half of November 2011 [pagecounts-ez](https://dumps.wikimedia.org/other/pagecounts-ez/merged/). The months from December 2007 to mid-November 2011 come from files made from Wikimedia's hourly counts at the University of Trento: "[Cristian Consonni, Alberto Montresor. Wikipedia pagecounts-raw sorted by article.](https://cricca.disi.unitn.it/datasets/)", under the [Public Domain Mark 1.0](https://creativecommons.org/publicdomain/mark/1.0/). Links between articles are read from the Wikipedia API.

The icons are from [Codex](https://doc.wikimedia.org/codex/latest/icons/overview.html), the design system of Wikimedia, under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The fonts are Source Serif 4 and Inter Tight, under the SIL Open Font License; its text is beside them in `web/resources/fonts/`.

WikiRecap is an independent project. It is not affiliated with or endorsed by the Wikimedia Foundation. If you find it useful, [support Wikipedia](https://donate.wikimedia.org).

## License

Copyright (C) 2026 Mateusz Lencki. The code is under the [GNU Affero General Public License, version 3](LICENSE): you may use, change and share it. If you share a changed version or run one as a public site, you must offer its source code under the same license.

Contributions are welcome and come under the same license; [CONTRIBUTING.md](CONTRIBUTING.md) says how a change reaches `main`.
