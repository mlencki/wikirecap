# Design

What the website should look and feel like. Read it before changing anything visible, and judge the pictures against it.

## Idea

Everything on the screen is article titles. Behind every view run many of them in tiny faint text. Some words **rise out of that text**, grow and become the stories of the month; when they are no longer needed, they **go back into it**. This shows how much there is on Wikipedia, so every new animation should use it instead of adding another idea.

## The look

- White, black type, one accent: the blue of links on Wikipedia, `#3366cc`, only for what can be clicked, is chosen or moves.
- Titles of articles are in the serif Source Serif 4, as on Wikipedia. Everything else is in Inter Tight: the interface, the numbers, the text behind, and sources that are not articles, such as search engines.
- Titles weigh 380–600 and never more: heavier serif looks like a tabloid. Titles under 20 px weigh at least 450, or long small ones could not be read. The font is used without optical sizes: every word is drawn at 48 px and scaled, and would otherwise get the hairlines of a headline when small.
- A bigger title was read more than a smaller one. The smallest ones share one size, because they have to be readable. A heavier title was read mostly on one day, or in a year in one week.
- The text behind is barely visible. Its odd and even rows drift slowly in opposite directions.
- Links inside sentences are underlined lightly, not only blue: a colour alone does not show a link to everyone. Links that stand alone, such as titles, are not underlined.
- Words of the interface are few and plain, and never explain how to use the page. The interface is English; titles carry the language of their Wikipedia (`lang`), also in sentences for screen readers, so that they are read with the right voice.

## What a page shows

One rule holds for a month, a year and a story. It is computed from the room of the screen before anything is placed.

- **The views of titles never scroll,** on any screen. A small screen shows fewer titles, not smaller text; a bigger one shows more titles first and then bigger ones. The About page is text to read and scrolls when it is longer than the screen.
- **Sizes** follow the square root of the views, so that the area follows the views. No title is under 13 px. The most read title of a story has 20 px or more, so that it is read at a glance.
- **How many:** as many stories (on the page of a story, titles) as can be read at those sizes, in order. Together with their gaps they fill the screen. A month shows at most 15 stories, or more while all their titles together are at most 50. A year shows at most 40 titles, a story at most 16.
- **Left out:** a title of a story in a month, after the third, when it would need more than twice the area its views ask for.
- **Lines:** a title is broken into the fewest lines that leave room for one like it beside it. A word is cut only where the title would otherwise be under 20 px.
- **Gaps** are counted in the word spaces of the titles they separate, so bigger titles stand farther apart. Each title keeps one word space free around itself, two towards other stories (when it belongs to a story of several titles) and towards a stream, and half of one above and below the titles of its own story.
- **When a title or a story is as wide or as high as the screen** and others are left out although the page is not full, the sizes differ less than the views, only as much less as fills the page. The most read title stays the biggest. A title that fills a small screen at its true size can stand there alone.

## The views

### Month

A loose, floating cloud. It must not look like a grid or a newspaper page.

- The titles of a story stand around its most read one, in the proportions of the screen. Related stories (a group) stand next to each other.
- Stories take turns left and right of the middle line, so that a narrow screen is no single column. The most read one stands beside that line too. Only a related story takes no turn: it stands as near as it can to the first of its group.
- **Choosing:** the story under the pointer turns blue, the other stories of its group stay half dark, the rest almost disappear.
- In a month of the most read articles a story can have a single title, which opens Wikipedia. Everything else looks and behaves as in any month.

### Days

- Below the month runs a thin smooth grey line of the views on every day, with the first and last day, a play button and the chosen day in big type. Pointing at a story shows its own line.
- While days play, each is reached with an easing and held for a moment, 0.8 s in all, and the line turns blue up to the day. The titles that rose most since the day before turn blue: at most four, by at least half, and not small ones. At the end the whole month comes back.

### Months

- Arrows lead to the month before and after, and so do the arrow keys (except on the day slider) and a swipe: to the left for the next month, as a page.
- The month opens a list: the years in one row, the chosen one underlined in blue as a tab, and below them "The whole year" and the twelve months. Only published months can be chosen.
- A year in that list is a real link, so that programs can follow it, but a plain click only shows its months. A click that opens a new tab opens the year.

### Year

It looks and behaves as a month, with single titles and no groups.

- A step is seven days counted from 1 January, shown for 0.6 s; the last one takes the one or two days left over. Titles are compared by views a day, so the longer step is no rise.
- Steps are named with short months ("Sep 10–16", "Jan 29 – Feb 4"), so that the name stays on one line: a taller footer would lay the whole cloud out again.
- The label reads "The whole year" or the months covered ("January to November"); with a month missing between them it says how many there are ("10 months").

### Story

- The most read title stands near the middle, or away from it where that keeps the streams short and clear of titles. The others spread to the edges.
- Streams of particles show the clicks between them. One stream stands for both directions, with its number: more clicks, more particles and a wider stream. Streams are grey, and blue only at the chosen title.
- A story of a month without clicks has no streams and numbers, so its titles stand closer together and are bigger. They open Wikipedia.

### Article

- The article stands upright in the middle, as big as it fits. At the left are the titles readers came from, at the right those they went to, sized by their clicks, each with its number. Sources that are not articles are grey italics and cannot be clicked.
- Streams are as wide as their clicks on one scale, measured up and down as in a Sankey diagram, so the streams of one side never cover each other.
- An article of the story opens its own view. Any other, and the one in the middle, opens Wikipedia; the sign of an external link beside its number says so before the click.
- **Preview:** where a title opens Wikipedia, and for every article in this view, half a second of rest with the pointer opens the preview of the article. Wikimedia's own component draws it, and its look is not changed. There is none on touch screens and narrow windows.

Every title that opens Wikipedia, in any view, opens it in a new tab.

### On a phone held upright

- **Top:** three rows, all beginning under the name and equally high on every view: the name and the language; what the site is; the month, heavier, with both arrows after it and the way back at the right. A missing arrow keeps its place.
- **Bottom:** the chosen day stands above the line of days, which is as wide as the screen beside the play button. The sentence about Wikimedia stands apart, in a lighter grey.
- The text behind is fainter than on wide screens and the streams of a story are stronger, or they could not be told from it. The list of months is as wide as the screen.
- **Article:** the diagram is turned, read from top to bottom. The article is written flat across the middle in one to three lines, with its views below. Above it are the places readers came from, below it the articles they went to, one under another, at most seven in each half, the strongest first. Streams run at the right edge into the article and at the left edge out of it; they never cross and never run over a title.
- Each half of that diagram has a scale of its own, because readers who came can be many times as many as those who went on, and no stream is thinner than 3 px. The numbers tell the rest.

A phone on its side looks as a small computer.

## Movement

- **How titles come.** Every title of the page is written in the text behind, in the row behind its place. The lead is lit there first, alone, for 0.3 s, and then rises. The other stories follow as one wave, the nearer to the lead the sooner and all within half a second; the titles of a story rise together. Where all titles are of one story, they follow each other. A title is one line until it leaves the text, never single words from different places.
- **How long.** A flight lasts by the square root of its way, one second from corner to corner of the screen, and ends without a bounce.
- **How titles go.** First everything that leaves settles back into the text, all at once in 0.35 s, dimming on the way. A title that is on both pages travels from its old place to its new one. Then the new lead is lit and the wave follows. On the way back from a story or an article the wave starts at the story, because the eye is there.
- Nothing moves before the first frame of the new page is drawn. Between days a title fades where it is.
- A title without a place in the text near it, such as a further title of a story, comes up from the row behind its place. The text stays the same between a month and its stories, and keeps the title that rises out of it: a gap would look like a fault.
- A flight can be interrupted at any moment and goes on from where the words are. No word jumps.
- The words of a month float at rest, by at most 6 px. They stop when a day is chosen or the page changes.

### Smoothness

Titles change only their position, scale, opacity and, on the way to an article, rotation; their colour changes softly. The font size and weight never move. The background stands still during a flight. On a slow computer the words stop floating and only every second row moves; if that is still too much, nothing moves at rest. How it is built: [frontend.md](frontend.md).

## Name, icon and pictures

- **Name:** "Wiki" in Source Serif 4 and "Recap" in Inter Tight, both semibold, black. Not all serif and no small capitals: that would come too close to the Wikipedia wordmark.
- **Icon:** "W" in Source Serif 4 and "r" in Inter Tight, semibold, white on the blue of links, square with corners rounded by 18% (`apple-touch-icon.png` is square: phones round it). Not a black serif "W" on white: that is Wikipedia's icon. The files are in `web/public/`.
- **Pictures for link previews:** 1200 × 630, drawn on the server (`web/src/pictures.rs`): the leads of a month or the titles of a story, at most eight, sized by the square root of their views, over faint rows of all titles; the name top left, the month top right, one plain sentence at the bottom. The fonts are TrueType copies of the web fonts in `web/resources/fonts/`.

## Languages

They choose a Wikipedia, not the language of the page. They work as on a Wikipedia article: one button with a list, every language under its own name.

## Without scripts

The server also sends a plain page of what the view shows (`web/resources/views/plain/`), for search engines and other programs that run no scripts: the sentence at the top as `<h1>`, the titles as ordinary links with their numbers, and the links to other months, the year and back. It is never a different page for them: the same things, from the same data. Readers with scripts never see it. It is plain text that scrolls and is not designed further.

## Errors

One page for every status: the number big in the serif of titles, a plain sentence of what happened and what to do, no apology, a link to the newest month, and "Try again" when trying later may help. The texts are in `web/resources/js/errors.ts`. Answers that never reach the pages, such as a wrong method or a request that is too large, get plain HTML views in `web/resources/views/errors/`. Search engines are asked not to index error pages.

## Checking a change

1. Run `task web:check`, then `task web:browser`. Both must pass. Before a deployment `task web:browser:all` runs the basic paths in Firefox and WebKit too.
2. Look at the pictures in `web/storage/browser/`: `chromium/` has the month, story, article and year in every size, `errors/` the page of errors, `plain/` the pages without scripts, and `preview/` the preview of an article.
3. After a change of motion or the background, run `task web:browser:motion`. Look at `film/`, every transition in steps of 100 ms, and compare the numbers it prints for smoothness and drift with those from before the change.
4. After a bigger change, ask somebody who was not told what was changed, to judge those pictures against this file: is it one coherent whole, is it its own and not a template, is it carefully made, can it be understood.
5. Try the feel on a computer and a phone. No test replaces that.
