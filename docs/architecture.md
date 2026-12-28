# Architecture

```
GitHub Actions, one run per month, started by the watcher or by hand
  pipeline: download → extract → stories → groups → review → checks
        ├─→ GitHub Releases: the extract, reused when a month is made again
        │  HTTPS, with a token
        ▼
The site's server: two containers of one image, and PostgreSQL
  site       shows published months, and takes in new ones
  watcher    asks Wikimedia for new dumps, starts the workflow, learns how it ended
        ├─→ e-mail: a run ended, and how
        ├─→ Sentry: errors
        └─→ sign of life after every good check
```

| Part | Does | Does not |
|---|---|---|
| Pipeline (Rust) | all heavy work; one document (the **proposal**) per language and month, with the review and the checks | store state |
| Site, server | stores proposals, applies the review, decides what is public | process dumps |
| Site, pages | draw what the server sends | calculate stories |
| Watcher | finds a month that can be downloaded, starts its run, records how it ended | download dumps, publish, answer visitors |

The pipeline does not run on the server ([adr/0011](adr/0011-monthly-run-in-github-actions.md)).

```
pipeline/      Rust crate
shared-types/  small Rust crate that both use: the types of the proposal and the rules of a review
web/           website: server and pages
docker/        images of the development containers and of the site, and the trial of the site's image
docs/          this documentation
data/          local extracts and proposals (git-ignored)
```

## How a month reaches the site

**By the monthly run.** The last step of `.github/workflows/month.yml` sends every language to `POST /api/import/{month}/{lang}`, as a form with two files: `views` (`<lang>-articles.tsv.gz` of the extract) and `proposal` (`<lang>.json`). The site stores both in one transaction and publishes the month exactly when the document lists no `problems`. Sending a language again replaces it, also its published state: a month that was withdrawn by hand becomes public again when a sound document is sent.

A document is refused with a 422 and the reason when it has another `version`, an unknown language, a month that is not real, a story without members, or another month or language than the address, and so are views that cannot be read. Nothing is stored then. The answer holds counts and never a title.

**By hand.** `task web:import -- 2026-11` loads a month and makes it public only with `--publish`; without it the month is hidden, also when it was public before. `--publish` is refused for a document that lists `problems`: import it without, look at it, then publish it. `task web:hold` withdraws a month and `task web:publish` publishes one.

The code is in `web/src/http/handlers/import.rs`, `web/src/console/` and, for the storing itself, `web/src/imports.rs`.

## Stored data

A page shows a few lines of a large document, so no request reads the document. Whoever stores a month also stores what the pages need, in the same transaction and as it is after the review ([adr/0025](adr/0025-month-stored-by-story.md)):

| Where | What | Read by |
|---|---|---|
| `months.proposal` | the document as it came, with the corrections of the review apart from the stories | only when the stored months are cut again |
| `months.titles` | the titles of every story, the lead first | every page of the month (the text behind it), the pictures, the sitemap, the year page |
| `months.overview` | what the page of the month needs of its stories: the group and the articles, with their daily views | the page of the month and its picture |
| `months.kind` | `stories` or `most_read` (below) | every page |
| `stories` | one row per story with a page, found by `month_id` and `lead`: `members` with daily views, sources and transitions, and `clicks` between them | the pages of the story and its articles, the picture of the story |
| `article_views` | the views of every day of every article of the extract ([data.md](data.md), "Views in the website's database") | the year page |
| `month_runs` | one row per month whose run the site started: when it was found, started and ended, GitHub's number of the run and its `conclusion` | the watcher |
| `month_checks` | one row: when the last good check ended, and until when Wikimedia asked for a pause | the watcher |

- The model `Month` leaves out `overview` and `proposal`, because a query of a model reads every field. The last three tables have no model and are read and written with plain SQL.
- `conclusion` is GitHub's word, such as `success`; `not found` when GitHub does not know the run, `unknown` when it gave no number. A row without `started_at` is a month whose start failed.
- **Changing what is stored** needs a migration that cuts the months again from their documents (`cut_stored_months`). Old documents are read with today's types then, so a new field of a proposal needs `#[serde(default)]`, or a new `VERSION` and every month imported again. Most read months cannot simply be made again. `web/tests/fixtures/stored-month-v1.json` is a stored document that guards this; never change it.

**Caches.** Year pages and sitemaps are kept in the framework's cache (`CACHE_STORE=database`, so that commands and the server share it), under names that hold the months they count. Importing, publishing, holding and cutting again each forget the year page. Of the preview pictures only the one drawn last is kept, in memory ([adr/0029](adr/0029-only-the-last-picture-is-kept.md)); they are drawn one at a time, outside the threads that answer requests. Browsers may keep a picture for an hour, so the picture of a held month can live that long. Pages must be asked for again each time (an ETag answers "not changed"); built files have a hash in their names and are kept for a year.

### Kinds of months

A month is of the kind `stories`, or `most_read` when it is from before the clickstream ([data.md](data.md), "Months before the clickstream"). `web/src/stories.rs` is the one place on the server that says what follows from it:

| | `stories` | `most_read` |
|---|---|---|
| A story has a page, a picture and a row in the table `stories` | always | when it has several titles; the address of any other answers 404 |
| A title of the month opens | its story | its story when that has a page, else the article on Wikipedia |
| Clicks on the page of a story | between its articles | none |
| A title of a story opens | its article view | the article on Wikipedia; the addresses of article views answer 404 |
| In the sitemap | the month and its stories | the month and its stories with a page |
| A title of the year that was read most in that month leads to | its article or story there, or the month when it is in no story | its story there, or the month when that has no page or does not show the title (it shows 16) |
| Description of the month | "The stories of …" | "The most read articles of …" |
| Words about a story in its title, description and picture | read together | related |

The pages never learn the kind. The server tells them what a title opens: `opens` is `month`, `story`, `article` or `wikipedia`.

## Languages

`web/src/languages.rs` is the website's one list of languages, with code and English name. The pipeline has its own in `pipeline/src/wiki.rs`; a test checks that every language of the website is on it. A language stays invisible until it has a published month, and the language picker shows only the languages in which the month or year is published.

To add a language to the site:

1. Add its code and English name to `web/src/languages.rs`.
2. Check that its letters are in the fonts. `web/resources/js/measure.ts` waits for the Latin and Latin Extended files; Vietnamese, Greek or Cyrillic would need more.
3. Run `task web:import -- <month> --publish`. It loads every proposal the pipeline wrote for that month, and the views.

## Access

| Who | How | May |
|---|---|---|
| Visitor | nothing | read published months |
| Monthly run | `IMPORT_TOKEN`, sent as `Authorization: Bearer` | store one language and month; published if the checks passed |
| Watcher | `WATCH_GITHUB_TOKEN`, a fine-grained token for this one repository with "Actions: write", in its own container only | start the workflow and read how its runs are |
| Whoever runs the site | commands on the server | withdraw or publish a month |

A month that is not published never appears at a public address, also not in the JSON that the pages load. Its content never appears in the logs or artifacts of GitHub Actions: the workflow prints only the language, the status of each answer and the exit code of `curl`.

**The token of the monthly run** is one secret in two places: `IMPORT_TOKEN` of the site and `WIKIRECAP_IMPORT_TOKEN` in the environment `production` on GitHub ([adr/0022](adr/0022-shared-token-for-the-monthly-run.md)). That environment is given only to runs on `main` and for releases of the program. While the site has no token, or one of fewer than 32 characters, the address answers 404. A wrong token gets a 401 before the files are read. The workflow sends nothing while the secret or the variable `WIKIRECAP_SITE` is missing, from another branch than `main`, or when it was started without the review.

**The token of the watcher** allows more than the watcher does: "Actions: write" covers every workflow of the repository. Whoever has it can start any workflow with any inputs, cancel runs, and delete runs and logs. A run of `Month` can replace a release and make a withdrawn month public again. The token cannot change code or read secrets. If it leaks: revoke it on GitHub, look at the runs, and withdraw again the months that were withdrawn.

## The watcher

A second container of the same image runs `wikirecap-web months:watch` instead of the server ([adr/0023](adr/0023-watcher-in-its-own-container.md)). It needs the site's `DATABASE_URL`, `CACHE_STORE=database` and `SENTRY_DSN`, and no port. The code is in `web/src/watch/`.

**When.** It wakes at the start and every 15 minutes, and does nothing unless the last good check is 6 hours old. That time is in the database, so restarts change nothing. A check that failed is reported and tried again after 15 minutes. A check is given up after 8 minutes, and a lock in the shared cache keeps two from overlapping.

**What a check does,** in this order:

1. If a run that the site started has not ended, it asks GitHub how it is. While it runs, nothing else happens. Its end is recorded, and an e-mail tells about it. Any conclusion but `success` is reported as an error. So is a run that succeeded while the site has no document of its month: the workflow also succeeds when it has nowhere to send to. Such a month is not started again by itself; run it again on GitHub.
2. If an earlier start failed, it tries that month again.
3. Otherwise it asks Wikimedia about every month of the last 12 that the site neither has nor started, oldest first: one `HEAD` for each file the pipeline would download, at most one a second. It leaves a month at the first file that is missing or was changed less than an hour ago, since that one may still be being written. After a 429 or 503 the check stops, and Wikimedia is left alone for as long as `Retry-After` says, but for a day at most.
4. The first month that is ready is recorded and its run started: the workflow `Month` on `main`, with the month and the site's languages. The rest wait until that run has ended.

**Settings,** read by these commands only:

| Variable | Holds | Without it |
|---|---|---|
| `WATCH_GITHUB_TOKEN` | the token | `months:watch` ends at once with status 1 and says so |
| `WATCH_REPOSITORY` | the repository, as `owner/name` | the same |
| `WATCH_SIGN_OF_LIFE` | an address that gets a `GET` after every good check | none is sent |
| `WATCH_MAIL_TO` | the address that gets the e-mails | none is sent |
| `WATCH_MAIL_FROM` | the address they come from, at a domain verified at Resend | none is sent |
| `RESEND_API_KEY` | the key of Resend that may send e-mail | none is sent |
| `WIKIRECAP_CONTACT` | how Wikimedia can reach whoever runs this | a general text |

None of the first six is written to a log or an error message.

**E-mail** ([adr/0026](adr/0026-watcher-sends-the-mail.md)). It names the month, whether the run succeeded, the languages that are public, those that are stored but not public, and the run on GitHub. The end of a run is stored before the e-mail is sent, so it is never sent twice; one that cannot be sent is reported as an error and not tried again. A run that GitHub started without telling its number gets no e-mail.

**When it stops working.** The server must restart the container when its process ends. When the container is told to stop, a check in progress may finish first, so Docker has to wait longer than its usual 10 seconds (`stop_grace_period`). A watcher that is down reports no errors; that is what the sign of life is for. A service elsewhere expects it and raises an alarm when it stops coming. It comes about every 6 hours and not after a check that failed or was cut short, so the alarm should wait at least 12.

**By hand.** `months:check` does one check now. `months:check --dry-run` (`task web:months` in development) says what a check would do and writes nothing; it needs no settings and does not ask GitHub. A site whose database is new lacks every month: load the older ones first, or the watcher starts a run for each of the last 12.

## Deployment

`compose.prod.yml` is the stack of the server: `site` serves, `watcher` watches. A release of the program (`v1.2.3`) makes `.github/workflows/image.yml` build the image, try it and push it, and its job `deploy` asks the server to pull it ([adr/0021](adr/0021-site-as-a-container-image.md), [adr/0024](adr/0024-deployment-by-a-webhook.md)). The job is green when the server took the request; whether the new version started is seen on the server. `site` brings the database up to date when it starts; `watcher` starts when `site` is healthy. The trial of the image is `docker/try-site.sh` (`task web:image`).

What the server provides:

- A proxy that ends HTTPS and passes requests to `site` on port 8000. Nothing else may be reachable from outside.
- PostgreSQL, reachable from both containers as `DATABASE_URL`, and its backups.
- The settings. `SITE_IMAGE`, `APP_KEY`, `APP_URL` and `DATABASE_URL` are required. `IMPORT_TOKEN` and those of the watcher are for the monthly cycle, `SENTRY_DSN` and `SENTRY_BROWSER_DSN` for error reports, `SITE_LOG_DAYS` for the time the About page says logs are kept, `LOG_LEVEL` for the logs. `web/.env.example` says what each is, and `compose.prod.yml` the form of `SITE_IMAGE`.
- A login to the registry of GitHub while the image is private.

What GitHub holds: the secrets `DEPLOY_WEBHOOK`, `DEPLOY_TOKEN` and `WIKIRECAP_IMPORT_TOKEN` in the environment `production`, and the variable `WIKIRECAP_SITE` (the address of the site).

### The version of the site

The tag of the release is the only source. `image.yml` gives it to the image as `SITE_VERSION`, and `web/src/config/version.rs` reads it for the About page, the error reports and the User-Agent of the watcher. Any other build has no version, and none of them names one. `web/Cargo.toml` has no version either.

## Behind the proxy

`web/src/app.rs` trusts the headers of whoever calls the site (`trust_proxies`). That is right only because nothing but the proxy can reach it. The framework answers to the host name in `APP_URL` and its subdomains, and to any other with a 400 (not in development and tests). `web/src/http/middleware/www.rs` sends a request for `www.` to the same page at `APP_URL`, with a 301.

## Security headers

The framework sends `X-Frame-Options` and `X-Content-Type-Options`. `web/src/http/middleware/security.rs` adds:

- `Content-Security-Policy`: everything comes from our own address, except what the previews load from Wikipedia and Wikimedia, and the address that errors of the browser are sent to. Scripts are our files and the one line in `app.html`, allowed by its hash; a test fails when the line changes and the hash does not. Inline styles are allowed, because the preview and the loading bar write them. The policy would block Vite's own development server, so `task web:dev` builds the files instead.
- `Referrer-Policy: strict-origin-when-cross-origin`: other sites learn only the address of the site, not the page.

## Errors

Errors of the live site, from the server and from the browser, go to Sentry, which stores them in Germany ([adr/0017](adr/0017-errors-to-sentry.md)). Two settings switch it on; without them nothing is loaded or sent. One that is not a valid address counts as not set, with a warning in the log:

| Variable | Used by |
|---|---|
| `SENTRY_DSN` | the server and the watcher (`web/src/error_reports.rs`) |
| `SENTRY_BROWSER_DSN` | the pages, as `<meta name="sentry-dsn">` in `web/resources/views/app.html` |

**Server.** The framework passes every failure (a 5xx answer, a panic in a handler, a failed command) to `error_reports::report`. Expected answers such as a 404 never get there, nor does a panic outside a request or command. An event holds the type of the error, its messages (the first line of each, with quoted text replaced by `…`, 300 characters together, because a database error may quote a value from a proposal), the stack, the method and the page address without its query, the environment and the release. Never sent: IP address, cookies, headers, body, query, server name. `before_send` makes every event anew from the fields that may go out.

**Browser.** `web/resources/js/reporting.ts` loads `sentry.ts` as a separate file when the browser is idle; errors before that are not reported. Only uncaught errors and rejected promises are sent, without sessions, breadcrumbs, tracing or replay, and with the page address without query or fragment. `beforeSend` and `dataCollection` keep back the rest.

**The version.** Both name the release that failed, such as `wikirecap-web@1.2.3` (see "The version of the site").

The pipeline's runs are not reported here.
