# 0004. Stories stay monthly; titles grow by day, and a year adds them up

- Status: accepted
- Date: 2026-12-21

## Context

Day-by-day growth and a yearly recap must be possible. Views exist for every day, but the clickstream, from which stories are made, is published per month only.

## Decision

- Stories stay monthly. The month view shows the growth of titles day by day.
- The yearly recap shows single articles, not stories. It adds up **titles**, not pages, because that is simple.
- A title with at least 90% of its yearly visits without a source is left out of a year: that is traffic of programs.
- A year page is kept in the cache under the months it counts.

## Options considered

- **Weeks instead of days for a month:** they flatten the spikes that make a month interesting. On 2026-11 the strongest day of the median title was 2.3 times the average day of its strongest week, and 105 of 232 English titles had more than a fifth of their views on one day.
- **Moving at a constant speed from day to day:** looked cheap, because the eye never saw a day land. Every day is now reached with an easing and held, and its biggest risers turn blue. No overshoot and no smoothing, which would show numbers that never happened.

## Consequences

- A yearly number is a lower bound: a renamed article splits in two, and a month counts only when the article was in its extract (about 5,400 per language).
- The 90% rule removed one title per language in 2026 (97% and 99%); nothing else in the top 40 was above 60%.
- The first request of a year reads up to twelve whole months to link titles to their stories: 0.4–0.8 s in a release build, 3–4 ms afterwards. Commands that change a month or its views make the site forget the page ([architecture.md](../architecture.md), "Stored data").

## Links

[product.md](../product.md), "Growth over time". On animated data: [Heer and Robertson 2007](https://homes.cs.washington.edu/~jheer/files/2007-AnimatedTrans-InfoVis.pdf), [Dragicevic et al. 2011](https://cs.au.dk/~elm/pdf/timedistort.pdf) (slow in and out is followed better than constant speed), [Bostock on bar chart races](https://observablehq.com/@d3/bar-chart-race-explained).
