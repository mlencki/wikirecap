# 0024. GitHub Actions asks the server to deploy, and the server pulls

- Status: accepted
- Date: 2026-12-25

## Context

The image of the site is built and kept in the registry of GitHub ([0021](0021-site-as-a-container-image.md)), and the site needs two containers of it ([0023](0023-watcher-in-its-own-container.md)). Something has to put a new image on the server without giving GitHub the keys of the server. When that happens should be a decision of its own: several changes can be merged, looked at together and then go live.

## Decision

- The stack of the server is one file in the repository, `compose.prod.yml`: the site and the watcher, both from the image named by `SITE_IMAGE`. PostgreSQL is not in it; the server keeps the database apart, with backups of its own.
- A merge to `main` deploys nothing. Publishing a release of the program (`v1.2.3`) does: its image is built, tried and put in the registry.
- After the image is in the registry, the job `deploy` of `.github/workflows/image.yml` sends one POST to an address of the server (`DEPLOY_WEBHOOK`) with a token that can only start a deployment (`DEPLOY_TOKEN`). The server then pulls the image and replaces the containers. Without the address the job does nothing.
- The job runs in the environment `production` of GitHub, which holds the two secrets, shows the deployments and is given only to runs on `main` and for tags `v*`.
- Every setting of the server lives on the server. The repository names no address, provider or account.

## Options considered

- **GitHub Actions logs in to the server over SSH:** GitHub would hold a key that can do anything on the server. The webhook's token can do one thing.
- **The server watches the registry or the repository by itself:** it would also deploy an image whose checks failed, or need a second place that knows whether they passed.
- **Deploying every merge:** nothing waits for a person, but each merge is live at once, also one of a series that belongs together.
- **Deploying by hand on the server:** the version that runs would be written down nowhere.

## Consequences

- A deployment replaces both containers. The site is away for the seconds between the old container stopping and the new one answering; a check of the watcher in progress is finished first.
- The server always takes the tag `latest`. Going back is setting `SITE_IMAGE` to the image of an earlier version and deploying again; migrations are forward-only, so going back over one needs a backup of the database.
- The job is green when the server took the request. It does not learn whether the new version started, so the environment shows what the server was asked to deploy.
- Only the newest release is deployed, so running an old run again cannot move the tag `latest` back.
- Releases of data are published in the same place and deploy nothing. They are never marked as the latest.
- The registry is private while the repository is, so the server needs a token that can read packages.

## Links

[architecture.md](../architecture.md), "Deployment"; `compose.prod.yml`; `.github/workflows/image.yml`.
