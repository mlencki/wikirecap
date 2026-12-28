# 0001. Scope: the month's most popular stories, nothing more

- Status: accepted
- Date: 2026-12-19

## Context

Wikimedia publishes what was read and where readers moved. Almost anything could be built from it.

## Decision

The site shows the month's most popular stories and the movement of readers between their articles, nothing more. Its depth is limited: popular articles only, not a graph of all Wikipedia. There are no statistics panels.

## Options considered

- **A page of records since 2018** (read most in all, in a month, in a day): built and tried, but it went against "no statistics panels".

## Consequences

- The pipeline keeps the 5,000 most read articles of a language and the clicks that touch them.
- Searching for any article, or a path from one article to another, is outside the first version ([product.md](../product.md)).
- The site is run by one person and is not commercial. "Wikipedia" is written only in text that describes it, never in the name or the domain, and no Wikimedia logo is used. That needs no permission, and neither does a text link to Wikimedia's donation page; raising money with the marks would.
- The footer says that the site is not affiliated with the Wikimedia Foundation. The data is published under CC0; its source is named anyway.

## Links

[Trademark policy](https://foundation.wikimedia.org/wiki/Policy:Wikimedia_Foundation_Trademark_Policy) (2.1, 2.2, 3.2, 3.6, 4.2), [list of the marks](https://foundation.wikimedia.org/wiki/Legal:Wikimedia_trademarks), [licence of the data](https://dumps.wikimedia.org/legal.html). Read on 2026-12-21; not legal advice.
