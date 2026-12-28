# 0026. The watcher sends an e-mail when a run has ended, through Resend

- Status: accepted
- Date: 2026-12-26

## Context

A month publishes itself ([0003](0003-months-publish-themselves.md)), so nobody has to be there when it does. Whoever runs the site wants to be told that a month is public, or that its run failed.

## Decision

- The watcher sends the e-mail, at the moment it stores the end of a run ([0023](0023-watcher-in-its-own-container.md)).
- The end is stored first and the e-mail sent after it. It may get lost, but never comes twice.
- It goes through [Resend](https://resend.com), with the transport that the framework has for it. The key is given to the watcher's container only.

## Options considered

- **The monthly run sends it:** it knows its own end at once. But the key and the private address would lie in GitHub, and a run that is cancelled could not tell. It also does not know what the site made of its documents.
- **The site sends it when a month arrives:** it gets each language separately, so it would send seven e-mails or guess which is the last, and it never hears of a run that failed before sending. The key would lie in the process that faces the internet.
- **A queued job that tries again:** a job needs a worker, one more process for one e-mail a month. A failed e-mail is reported as an error, and the end of the run stays in the database.
- **SMTP:** works with every mail service, but the framework has no transport for it, so it needs one more library and a transport of our own, and an open port for mail on the server.

## Consequences

- The e-mail comes when the watcher notices the end, up to about 6 hours after it.
- No new library, and the request is an ordinary HTTPS one. Another mail service means another transport.
- Resend learns the address of the recipient and the text of the e-mail, which holds no titles.
- The errors of the framework repeat what Resend answers, which can name an address, so only the status is kept.
- A wrong key is noticed at the end of the next run, as an error report.

## Links

[architecture.md](../architecture.md), "The watcher"; the guide "Mail" in the docs of the installed framework.
