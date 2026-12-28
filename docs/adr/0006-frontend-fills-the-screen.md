# 0006. The frontend: no scrolling, titles fill the screen

- Status: accepted
- Date: 2026-12-20

## Context

The page of a month has to show many titles at once, on any screen, and make clear which belong together.

## Decision

No scrolling anywhere, titles fill the screen, simple typography with rich animation, smooth in every browser. Titles are HTML moved by transforms with Motion.

How the parts came to be:

- **The text behind** is two pictures, odd and even rows, drifting in opposite directions. One picture seemed to jump: small text sliding by parts of a pixel is sharp and soft by turns, over the whole screen at once. Two slightly softened pictures half a pixel apart keep the sharpness steady (lowest divided by highest 0.86 instead of 0.47). They turn by 0.01 degrees, because Firefox otherwise moves pictures by whole pixels.
- **Words come out of the text behind:** a title first lights up where it stands there, then flies. Starting faint and leaving a white gap was tried first, but the connection was not seen and the gaps looked like faults. Between days a title fades in place, because flights every 0.8 s crossed half the screen.
- **Clicks between two titles** are one band for both directions, with a number. Short streams, one for each direction, looked like cocoons.
- **The article view** is a small Sankey layout of our own. The width of a stream is measured up and down, so streams of one side cannot cover each other.
- **Previews of articles** are drawn by Wikimedia's own component, Wikipedia Preview (MIT), loaded when a pointer first rests on an article.

The style: black type, real titles as a faint texture behind, words that fly from the month to the story. White, and the blue of links.

## Options considered

- **View Transitions, WebGL (PixiJS, Three.js), text on a canvas, changing the font size:** too slow without a graphics card. HTML with transforms kept 33–57 frames a second in every browser; PixiJS fell to 1–3.
- **d3-sankey for the article:** places titles by their value, so small ones get no room for a title of two lines.
- **A list of every year with its twelve months:** over a hundred links at once.
- **GSAP:** excellent and free, but its licence is not open. It is the second choice if complicated sequences are needed.
- **Other styles that were tried or considered:** paper or newspaper looks, orange, regular blocks of titles, retro, spheres and orbitals, outlines around groups, landscapes, counters, dark space effects, glass, a river as the main view, instructions on the page.

## Consequences

A small screen shows fewer stories, not smaller text. How it looks is in [design.md](../design.md), how it is built in [frontend.md](../frontend.md).

## Links

[Wikipedia Preview](https://www.mediawiki.org/wiki/Wikipedia_Preview), [GSAP's licence](https://gsap.com/community/standard-license/), [d3-sankey](https://github.com/d3/d3-sankey).
