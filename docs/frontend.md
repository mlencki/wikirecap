# Frontend

How the UI is built and tested. How it should look: [design.md](design.md). Why it is built this way: [adr/0006](adr/0006-frontend-fills-the-screen.md), [adr/0012](adr/0012-laravel-rust-inertia-react.md) and [adr/0028](adr/0028-titles-rise-from-the-row-behind.md).

## Stack

- React, TypeScript, Inertia and Tailwind.
- [Motion](https://motion.dev/docs/react-layout-animations) moves the titles: a title gets a new position and flies there, also when interrupted.
- Particles on Canvas 2D for the clicks between titles. `d3-shape` draws only the line of days.
- Own code for the places of titles: word cloud libraries do not keep stories and groups together.
- Two variable fonts, Source Serif 4 and Inter Tight, in Latin and Latin Extended, served by us, so that widths are the same everywhere.

## Files of the stage

The month, story, article and year are one component, `Stage.tsx`, which stays on the screen when the page changes, so that words can fly from one view to the next. It only puts the parts together. All are in `web/resources/js/`:

| File | What it does |
|---|---|
| `generated/` | the types of what the server sends to the pages, made from the Rust structs; never edited here |
| `page.ts` | which of the four pages is shown: always asked by the name the server gives (`page.component`), never guessed from the data |
| `plan.ts` | how many stories or titles are shown and how big, from the room of the screen, without placing anything ([design.md](design.md), "What a page shows") |
| `layout.ts` | places them: titles around their lead, stories by turns at the nearest free place, a related story near the first of its group. Where the edges of the screen are is decided last. `linesOf` breaks titles into lines, for the plan and the placement alike |
| `fill.ts` | joins the two for a month, a year and a story: when a title finds no place, the page is planned again for a tenth less room |
| `arrange.ts` | moves the titles of a story so that streams are short and keep clear of other titles |
| `nearestPlace.ts`, `boxes.ts` | the search for the free place of a block nearest to its target, and the plain geometry of boxes |
| `measure.ts` | the widths of texts in the fonts of the page |
| `view.ts` | lays the page out, remembers layouts, and knows which title is pointed at |
| `article.ts`, `tallArticle.ts` | the places of titles, numbers and streams of an article: on a wide screen, and on a phone held upright |
| `playing.ts` | the days of a month or weeks of a year: the chosen one, and playing them |
| `turning.ts` | Escape, arrow keys and swipes |
| `textBehind.ts` | what is written in the text behind, and the line of it from which a title rises and to which it goes back |
| `flights.ts` | when every title of a new page flies and how long, and when all are still |
| `flying.ts` | takes the titles from one page to the next by that plan |
| `frames.ts` | whether the computer is too slow, and what then stops moving at rest |
| `streams.ts`, `Particles.tsx` | how many particles every stream has and where each one is; drawing them |
| `links.ts` | where every title leads, as the server says (`opens`), and the way back |
| `Header.tsx`, `TitleLinks.tsx`, `Numbers.tsx`, `SpokenClicks.tsx` | the top of the page; the areas over titles that are pointed at and clicked, with the preview; the numbers; the clicks in words for screen readers |

- After a change of how titles are placed, run `task web:capacity`. It measures the two numbers of the plan that depend on it, `CAPACITY` and `PACKING`.
- `isNarrow` in `layout.ts` asks the area of the titles whether the screen is a phone held upright; the variant `phone` in `app.css` asks the window. Both end at nearly the same width: change them together.

## How the movement is built

- HTML and transforms, no WebGL. The text stays sharp and readable for screen readers.
- Titles are split into words, never into letters. Each word is one element with a fixed font size, moved by one `transform` and `opacity` (`Word.tsx`). The font size and weight are never animated.
- The words of a month float by an animation of `translate`, which is added to the `transform`. `Word.tsx` starts it with the Web Animations API and not in the stylesheet: an animation of the stylesheet begins again when a word gets another place in the document, and the word would jump.
- The background is two pictures, odd and even rows, which slide in opposite directions. They are drawn again only when the list of titles, the width or the height changes, so not between a story and its articles.
- The rows are the list of titles in its order, with the titles of the page put between them (`reserve` and `writeRow` in `textBehind.ts`): each gets a free piece of a row as near behind its place as there is one, and all gaps are the same.
- A change of the page is planned before it begins (`planFlights`): when each title is lit, when it leaves and how long it flies. The end of the last flight is computed from the plan; the streams, the numbers and the drift wait for it.
- The change has three phases (`flying.ts`): `waiting`, until the first frame of the new page is drawn, because that frame can be long and what moved during it would not be seen; `flying`; and `landed`.
- What moves from a standstill eases in and out. What rises or is caught in the air moves by a spring without a bounce, which goes on with the speed the word has.
- When frames stay slow at rest, `usePace` (`frames.ts`) takes away movement in steps: everything moves; the words stand still and only one of the two pictures moves; nothing moves. It does not go back up while the stage stays on the screen.
- With reduced motion the words stand in their places at once.
- The first title waits for four font files, each font in Latin and Latin Extended (`measure.ts`). All four are named in the head with `preload` (`web/src/fonts.rs`), so they load together with the scripts and not after them.

## Browser tests

A browser test is the most expensive kind of test, so it is kept for what only a browser can show ([adr/0019](adr/0019-scope-of-browser-tests.md)).

| Run | What runs |
|---|---|
| `task web:browser`, after a change of the website | in Chromium: the basic paths; fitting on six screens with a picture of each view; accessibility (axe); previews; the pages without scripts; the error pages; days and weeks; the error reporter |
| `task web:browser:all`, before a deployment | the basic paths (tagged `@basic`) in Chromium, Firefox and WebKit |
| `task web:browser:motion`, after a change of motion or the background | alone, one test at a time (tagged `@motion`): smoothness, drift, the film. Prints its numbers and is never a gate |

The CI runs the first, with the basic paths in Firefox and WebKit, for every pull request and on `main`.

The basic paths are what a visitor does: open a month, a story, an article, a year and About, also straight from an address; move between them; Back and Forward; another language; keys, a swipe; play the days. A few of them run with motion on (`ways.spec.ts`, "with motion"); all other tests run with reduced motion, so nobody waits for a flight.

The rules for all tests are in [rust.md](rust.md), "Tests". For the browser also:

- **Only what needs a browser:** a click, a key, a touch, Back, real fonts on a real screen, the plain page turning into the drawn one. What the server answers is a Rust test; a rule about sizes, order or which title is lit is a vitest test of a pure function. After moving a rule down, delete the browser copy.
- **Assert what a visitor can see or do:** an address, a text, a role, a place on the screen. Not colours, fonts, CSS properties, transforms, DOM nodes, or the insides of a component we did not write. A `data-` attribute may be used to wait (`settled()` waits for `data-moving`), never as the thing proved.
- **No fixed waits.** To show that something does not happen, wait for what would have come after it, or move the clock (`page.clock`). The same for what passes quickly, such as a day while the days play (`playUntil`).
- **An address is not a page.** It changes a moment before the new page is drawn. Before the next key or click wait for something of the new page, as `openStory` does.
- **Take `test` from `e2e/page.ts`:** it fails on any error in the page and lets nothing ask Wikipedia. Only `reporting.spec.ts`, which makes errors on purpose, takes Playwright's own.
- **One loop over the six screens per view.** Other tests use one size.
- **Keep the default run short.** A test that needs long goes to the motion run. After a failure, `task web:browser -- --last-failed` runs only what failed.
- **Looks and motion are judged by a person,** from the pictures and the film ([design.md](design.md), "Checking a change").
