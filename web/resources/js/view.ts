import { useEffect, useState } from 'react';
import { perDay } from './days';
import { type Figure, fillArticle } from './article';
import { arrange } from './arrange';
import { type Way, allClicks, flowsBetween, wayOf } from './flows';
import type { Measure, Placed } from './layout';
import { fillMonth, fillStory } from './fill';
import { type ArticlePage, type ShownPage, type StoryPage, nameOf, periodOf } from './page';
import { leave } from './preview';
import { spanOf } from './steps';
import { fillTallArticle, isTall } from './tallArticle';
import type { useSize } from './screen';

/** A number on the screen, and the titles it belongs to. */
export interface Shown extends Omit<Figure, 'title' | 'id'> {
    key: string;
    ends: string[];
    isInTheWay: boolean;
}

/** Everything that stands on the screen, with its places. */
interface View {
    titles: Placed[];
    ways: Way[];
    numbers: Shown[];
}

/** The view on the screen. */
interface Current extends View {
    key: string;
    /** The language of its titles. The page may be in another one already, while the view before stays. */
    lang: string;
}

const NONE: Placed[] = [];

/** Views already laid out, because the same data always gives the same layout. */
const layouts = new Map<string, View>();
/** Enough to go back a long way. A window that is being resized adds one for every size. */
const MOST_LAYOUTS = 50;

/**
 * The view of a page, laid out when the page or the size of its area changes, and what is pointed at in it. The view
 * before stays until then, so that its words can fly to their new places.
 */
export function useView(page: ShownPage, size: ReturnType<typeof useSize>, measure: Measure | null) {
    const { width, height } = size;
    // Until the area is measured for this page, which happens before anything is drawn, the view before stays.
    const key =
        measure && width > 0 && height > 0 && size.page === page.url
            ? [
                  page.props.lang,
                  periodOf(page),
                  page.component === 'Article' ? page.props.lead : '',
                  nameOf(page),
                  width,
                  height,
              ].join('|')
            : null;
    const [view, setView] = useState<Current>({ key: '', lang: '', titles: [], ways: [], numbers: [] });
    const [active, setActive] = useState<string | null>(null);
    if (key !== null && key !== view.key) {
        // Coming back to a view must not lay it out again in the middle of the flight.
        if (!layouts.has(key)) {
            if (layouts.size === MOST_LAYOUTS) {
                layouts.delete(layouts.keys().next().value!);
            }
            layouts.set(key, layOut(page, width, height, measure!));
        }
        setView({ key, lang: page.props.lang, ...layouts.get(key)! });
        setActive(null);
    }
    const { lang, titles, ways, numbers } = view;

    // The titles of another view take the place of the one that was pointed at.
    useEffect(() => () => leave(), [titles]);

    return {
        lang,
        titles,
        ways,
        numbers,
        // The titles of the view before have the days or weeks of another page.
        ownTitles: key !== null ? titles : NONE,
        /** The title pointed at, or in a cloud the lead of its story. */
        active,
        setActive,
    };
}

function layOut(page: ShownPage, width: number, height: number, measure: Measure): View {
    switch (page.component) {
        case 'Month':
            return { titles: fillMonth(page.props.stories, width, height, measure), ways: [], numbers: [] };
        case 'Year': {
            const { stories, steps } = page.props;
            return {
                titles: fillMonth(perDay(stories, steps), width, height, measure, spanOf(steps)),
                ways: [],
                numbers: [],
            };
        }
        case 'Story':
            return layOutStory(page, width, height, measure);
        case 'Article':
            return layOutArticle(page, width, height, measure);
    }
}

function layOutStory({ props }: StoryPage, width: number, height: number, measure: Measure): View {
    const { clicks } = props;
    const titles = arrange(fillStory(props.titles, clicks, width, height, measure), clicks, width, height, measure);
    const flows = flowsBetween(titles, clicks, { x: 0, y: 0, width, height });
    const numbers = flows.flatMap(({ from, to, there, back, label, isInTheWay }) =>
        label
            ? [
                  {
                      key: JSON.stringify([from, to]),
                      text: allClicks({ there, back }).toLocaleString('en'),
                      box: label,
                      align: 'center' as const,
                      ends: [from, to],
                      isInTheWay,
                      leaves: false,
                  },
              ]
            : [],
    );
    return { titles, ways: flows.map(wayOf), numbers };
}

function layOutArticle({ props }: ArticlePage, width: number, height: number, measure: Measure): View {
    const { titles, ways, numbers } = (isTall(width, height) ? fillTallArticle : fillArticle)(
        props,
        width,
        height,
        measure,
    );
    return {
        titles,
        ways,
        numbers: numbers.map(({ title, id, ...number }) => ({
            ...number,
            key: id,
            ends: [title],
            isInTheWay: false,
        })),
    };
}
