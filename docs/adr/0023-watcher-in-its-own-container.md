# 0023. The site looks for new dumps in a container of its own, with a long-running command

- Status: accepted; deployed as [0024](0024-deployment-by-a-webhook.md) says
- Date: 2026-12-25

## Context

The site starts the monthly run when Wikimedia has published a month ([0011](0011-monthly-run-in-github-actions.md)). The check is light: at most a few dozen `HEAD` requests a few times a day, some rows in the database and one call to GitHub. Something must repeat it, and it needs a token that can start workflows.

## Decision

- The check runs in a second container of the site's image, with the command `wikirecap-web months:watch`: a long-running command of the framework that runs a tick until it is stopped.
- The tick comes every 15 minutes and at the start, but the time of the last good check in the database decides whether anything is done.
- The server does not run this tick. The token of GitHub is given to the second container only.
- Without its settings the command ends with an error, so that a container that cannot do its job is seen to fail.

## Options considered

- **A tick inside the web server:** no second container, and nothing in so light a job asks for a process of its own. But the token would lie in the process that faces the internet, every copy of the server would run the tick, and the framework's guide sends "work that should run once across your entire fleet" to something other than a server tick.
- **The framework's scheduler, `schedule:work` in a second container:** the usual way in Laravel. It starts the whole application every minute, 1,440 times a day, for a check that is due four times, and a run is lost when the container is down in its minute.
- **A third program beside `pipeline` and `web`:** the same separation, at the price of a third image, a second owner of the database's tables, and settings and error reports written again.
- **A scheduled workflow on GitHub:** nothing on the server at all, but in a public repository GitHub switches it off after 60 days without activity, and it would have to learn from the site which months it lacks.

## Consequences

- No cron, and one start of the application instead of one a minute. The check uses the same types, list of languages, database and error reports as the site.
- One more container must be running, with its own settings and restart policy. That it stopped is noticed only through its sign of life ([architecture.md](../architecture.md), "The watcher").
- `months:check` calls the same function once, so moving it to another trigger later is a small change.
- Starting is not exactly once: if GitHub starts a run but its answer is lost on the way, the next check starts the month again. The second run waits for the first, takes the extract from the release and replaces the month with the same, at the cost of one more review.

## Links

[architecture.md](../architecture.md), "The watcher".
