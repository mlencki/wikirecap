# 0028. Titles rise from the row of the text behind them, the lead first, then a wave

- Status: accepted
- Date: 2026-12-28

## Context

Titles come out of the faint text behind and go back into it ([0006](0006-frontend-fills-the-screen.md)). Since a wide screen shows about twice as many titles, their entrance looked chaotic. Measured, the cause was distance and not timing: a title stood in the text once, anywhere on the screen, or not at all, so its words flew about 550 px and crossed about 900 other paths, everything was in the air for the same second, and the words of a title without a place in the text came from different points.

## Decision

- **The text behind is written to match the page.** Every title of the page stands in the row behind its place, and the running list fills the rest. A title rises from there as one line.
- **The time of a flight follows from its way:** its square root, with one second for the diagonal of the screen, without a bounce.
- **The lead first, then a wave.** The lead is lit alone, then rises; the other stories follow by their distance from it within half a second, a story together. On the way back from a story the wave starts there.
- **What leaves goes first.** It settles back into the text, while titles on both pages travel to their new places; then the new lead is lit.
- **Nothing moves before the first frame of the new page is drawn,** and the end of the movement is computed from the flights.

It was chosen from three motions shown side by side on real months.

## Options considered

- **As before:** every title from its one place in the text, started by its rank, in one second. It was the first of the three.
- **The same near places and times, but started by rank:** calm too, but all titles grow at once and nothing leads the eye. It was the second of the three.
- **Fold a long title into its lines while it is lit, and let the block rise whole:** the lines of a title would never overlap. It needs an element for the title around those of its words, so about 100 more moving elements on a wide screen. Not built.
- **Titles that fade in where they stand:** the calmest, but it gives up the idea of the site.
- **Shown titles repeated a few times in the text:** with four copies each a flight would still be about 280 px, and on a phone the copies would fill the text.

## Consequences

- The faint text shows where the titles of the page stand, until its rows have drifted.
- The text is written for the first page that shows it, and stays the same between a month and its stories. A further title of a story, or a month reached from a story opened by its address, has no line of its own there and comes up from the row behind its place.
- A title on both pages travels, and can cross others. When it is broken into lines in another way there, its words overlap for a moment.
- `Motion` stays: its spring lets a flight be turned at any moment.

## Links

[design.md](../design.md); [frontend.md](../frontend.md), "How the movement is built"; `web/resources/js/textBehind.ts`, `web/resources/js/flights.ts`.
