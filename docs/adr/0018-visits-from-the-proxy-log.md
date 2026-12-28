# 0018. Visits are counted from the proxy's log, without a script or cookies

- Status: accepted
- Date: 2026-12-21

## Context

Basic numbers about readers are useful, but not at the price of tracking people. A public site is not a purely personal activity, so the GDPR applies to it. In Poland anything stored or read on the reader's device needs consent, unless the service cannot work without it (art. 399 of the act on electronic communications).

## Decision

Visits are counted from the log of the proxy in front of the site, with client addresses anonymized. There is no script on the site. No page sets a cookie either: visitors only read, so sessions and the protection of forms are switched off.

## Options considered

- **Google Analytics:** needs a cookie banner (its cookies last 2 years), sends data to the US and weighs 159 KB.
- **GoatCounter on the own server, fed from the log:** the second choice, if the first numbers turn out unusable.
- **Umami, Plausible and similar tools:** need a script on the page. No Polish regulator was found to exempt such scripts from consent, so they are in a grey zone. Plausible also needs about 2 GB of memory.

## Consequences

- Nothing is stored or read on the reader's device, so no consent is needed.
- Requests are counted, not views of pages, so built files have to be left out when reading the numbers, and bots shown apart.
- The About page has a privacy section: the addresses in the server's logs are personal data, so it says what is kept and for how long. There are no terms, because nobody registers or sends anything.
- Pictures in the previews of articles come from Wikimedia's servers, which set cookies: 5 in Chromium and 9 in Firefox for one preview. The header `Cross-Origin-Embedder-Policy: credentialless` brings that to none; Safari was not measured.

## Links

[Google Analytics' cookies](https://support.google.com/analytics/answer/11397207), [GoatCounter](https://github.com/arp242/goatcounter), [Umami](https://docs.umami.is/docs/install), [Plausible](https://github.com/plausible/community-edition), [CNIL on measuring audiences](https://www.cnil.fr/fr/cookies-et-autres-traceurs/regles/cookies-solutions-pour-les-outils-de-mesure-daudience), [EDPB guidelines 2/2023](https://edpb.europa.eu/system/files/2024-10/edpb_guidelines_202302_technical_scope_art_53_eprivacydirective_v2_en_0.pdf). Read on 2026-12-21; not legal advice.
