# 0022. The monthly run shows a shared token to the site

- Status: accepted
- Date: 2026-12-25

## Context

The monthly run is in GitHub Actions ([0011](0011-monthly-run-in-github-actions.md)) and hands its months to the site, which publishes them without a person ([0003](0003-months-publish-themselves.md)). The site must know that a request comes from there: whoever can send a month can publish one.

## Decision

- One random token, kept on GitHub and in the settings of the site, sent as `Authorization: Bearer` over HTTPS and compared in constant time.
- The address exists only while the site has a token of at least 32 characters. A shorter one counts as none, with a warning in the log, instead of stopping the site: the public pages do not depend on it.
- On GitHub it is a secret of the environment `production`, which also holds the secrets of the deployment ([0024](0024-deployment-by-a-webhook.md)) and is given only to runs on `main` and for releases of the program. A secret of the repository could be read by a workflow on any pushed branch, before anybody merged it.
- The job of `.github/workflows/month.yml` names that environment on `main` and none on another branch, so a run from another branch works as a trial, without the token. It asks for no deployment record (`deployment: false`): the list of deployments shows those of the site.

## Options considered

- **GitHub's own identity token (OpenID Connect):** no lasting secret on either side, and it names the repository, the workflow and the branch. The site would have to fetch GitHub's keys and check a signed token. It is the stronger way and can replace the shared token later; the shared one is a few lines.
- **Allowing only the addresses of GitHub's runners:** they are not dedicated to GitHub Actions, and GitHub advises against it.
- **Leaving the proposals encrypted in the release for the site to fetch:** needs no address on the site, but puts unpublished months into a public place for good, which [0016](0016-own-server-private-proposals.md) forbids.
- **A job of its own for sending:** only that job would name the environment. The documents would have to go from one job to the other, as an artifact or a cache, and [0016](0016-own-server-private-proposals.md) keeps unpublished months out of both.

## Consequences

- Whoever has the token can publish and replace months until it is changed in both places. It does not expire by itself.
- It opens nothing else: with it nobody can read a month that is not public.
- It must not also be a secret of the repository: there every branch could read it.
- A rule added to `production`, such as an approval by a person, would also hold the monthly run back.
- The keys of the language models stay secrets of the repository, because a trial from another branch may use them. They cannot publish anything.

## Links

[architecture.md](../architecture.md), "Access" and "Deployment"; `.github/workflows/month.yml`; [GitHub on environments without deployments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/control-deployments#using-environments-without-deployments).
