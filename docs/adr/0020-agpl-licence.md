# 0020. The code is under AGPL-3.0

- Status: accepted
- Date: 2026-12-28

## Context

The site is built on Wikipedia, whose text anyone may use, also commercially, and must share in the same way. The code should be open source in the same spirit, but there should be no closed copy of the site.

## Decision

[GNU Affero General Public License, version 3](../../LICENSE). Anyone may use, change and share the code, also commercially. Whoever shares a changed version, or runs one as a public site, must offer its source code under the same licence.

## Options considered

- **MIT:** the shortest and best known, but it allows a closed copy of the site.
- **GPL-3.0:** asks for the source code only when the program itself is handed over. A site is only visited, so a changed copy could stay closed.
- **A noncommercial licence, such as PolyForm Noncommercial:** not open source, and Wikimedia itself accepts none.

## Consequences

- Commercial use is allowed.
- The licence covers the code only. The counts come from the public domain, and anyone can take them from their sources.
- Some companies do not use code under this licence.
- Contributions come under the same licence by GitHub's terms of service (D.6). Changing the licence later needs the consent of everyone who contributed.
- The dependencies are under licences that may be combined with it. The icons of Codex are under CC BY 4.0, so the About page and the README credit them.

## Links

[Text of the licence](https://www.gnu.org/licenses/agpl-3.0.html), [why it exists](https://www.gnu.org/licenses/why-affero-gpl.html), [licence of Wikipedia's text](https://en.wikipedia.org/wiki/Wikipedia:Copyrights).
