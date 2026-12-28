# Contributing

Open work is in the GitHub issues. Read `docs/adr/` (index in its `README.md`) before proposing a change of direction.

## How a change reaches `main`

1. Make a short branch from `main`: `feature/...`, `fix/...` or `docs/...`.
2. Run `task check` (pipeline) and `task web:check` (website) before you push.
3. Open a pull request. Its title becomes the commit on `main`, so name it as a commit (see below).
4. Both jobs of the CI must pass and every review comment must be resolved.
5. The pull request is merged by squash, one commit for one pull request, and its branch is removed.

Nobody pushes to `main` directly, and its history is never rewritten.

## Names of commits and pull requests

[Conventional Commits](https://www.conventionalcommits.org/): a type, an optional scope, and what the change does, in the imperative and in lower case.

```
feat(web): add the year view
fix(pipeline): count a redirect once
docs: add a contributing guide
```

Types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`. Scopes: `pipeline`, `web`, `shared-types`.

## Releases

- `v1.2.3`: a release of the program, tagged on `main`.
- `data-2026-11`: the extract of a month, made by the workflow `Month` (months before 2018 were made once, by hand). It is data, not a version of the program.

## Working rules

- The repository (code, docs, commits) is in English, and so is everything the program writes, including AI answers. Other languages appear only in the data of their Wikipedias.
- Documents say how the project is now, in plain words and without measurements that go out of date. A decision about the product, the architecture or a technology is a new record in `docs/adr/`; its history, the alternatives and the numbers that decided belong there and nowhere else.
- Test first. Run `task check` (pipeline) and `task web:check` (website) before every commit.
- Rust runs in Docker (`task up` for the pipeline, `task web:up` for the website), not on the host. Conventions and reasons: `docs/rust.md`.
- Prefer plain code that a newcomer to Rust can read. Comments only say why, or state what the code cannot show; never repeat the code. See "Style" in `docs/rust.md`.
- Use well-known libraries instead of writing what they already do.
- Code, tests and docs use neutral English examples (`Cat`, `Café`), never real titles from the data. Real titles stay in `data/`.
- Every number shown in the UI comes from the data. Clicks are monthly totals, so never suggest live or per-day movement between articles.
- The name is WikiRecap (`wikirecap` in paths and packages). No other invented names, themes or extra concepts. Refine the chosen direction.
- Free components and libraries only.
- Before changing anything visible, read `docs/design.md`; afterwards run `task web:browser` and look at its pictures. After a change of motion or the background, run `task web:browser:motion` and look at its pictures and numbers.

## Safety

- **Download only what is needed.** Check a file format with an HTTP Range request. Dumps are streamed, not stored. Never download whole-Wikipedia content dumps.
- **One heavy job at a time**, with a hard memory limit and no swap. An unlimited run can freeze the computer.
- Never point tests at a real database, and never run destructive commands against one.
- Wikipedia API: at most 1 request per second, honour `Retry-After`, identify with a generic User-Agent. Never send personal details to outside services.
- Proposals for unpublished months are private. Never print them in GitHub Actions logs or store them as artifacts: both are public in a public repository.
- No secrets, server addresses or private e-mail addresses in the repository. The one address in it is the public contact of the site, on the About page.

## Data

`data/` is git-ignored: dumps are streamed, and extracts and proposals are written there. See `docs/data.md`.
