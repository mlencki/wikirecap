import type { ArticlePage } from './generated/ArticlePage';
import type { Opens } from './generated/Opens';
import { type Placed, countOf, withCount } from './layout';
import { type ShownPage, nameOf, periodOf } from './page';
import { monthName } from './steps';

/** In an address a title looks as on Wikipedia. */
const inAddress = (title: string) => encodeURIComponent(title.replaceAll(' ', '_'));

/** Of the month or the year that is shown, or that the story or the article belongs to. */
export const addressOf = (page: ShownPage) => `/${page.props.lang}/${periodOf(page)}`;

const storyAddress = (page: ShownPage, lead: string) => `${addressOf(page)}/${inAddress(lead)}`;

/** Where Escape and the link back lead: from an article to its story, from a story to its month. */
export function upFrom(page: ShownPage): string | null {
    if (page.component === 'Article') {
        return storyAddress(page, page.props.lead);
    }
    return page.component === 'Story' ? addressOf(page) : null;
}

export interface TitleLink {
    href: string;
    /** For screen readers. */
    label: string;
    /** It opens Wikipedia. */
    leaves?: boolean;
    /** The same link as that of the lead of the story. */
    isRepeated?: boolean;
}

const onWikipedia = (lang: string, name: string): TitleLink => ({
    href: `https://${lang}.wikipedia.org/wiki/${inAddress(name)}`,
    label: `${name} on Wikipedia`,
    leaves: true,
});

/** Whether a title of an article has a view of its own here. Any other opens Wikipedia. */
export const staysHere = ({ title, story }: Pick<ArticlePage, 'title' | 'story'>, name: string) =>
    name !== title.title && story.includes(name);

/** Where a title of the story with this lead leads, by what it opens. The server writes the same addresses. */
function linkTo(opens: Opens, lang: string, month: string, lead: string, title: Placed): TitleLink {
    const name = title.title;
    const monthAddress = `/${lang}/${month}`;
    const story = `${monthAddress}/${inAddress(lead)}`;
    const links: Record<Opens, TitleLink> = {
        month: { href: monthAddress, label: withCount(title) },
        story: { href: story, label: `Story: ${lead}, ${countOf(title)}`, isRepeated: name !== lead },
        article: { href: `${story}/${inAddress(name)}`, label: withCount(title) },
        wikipedia: { ...onWikipedia(lang, name), label: `${name} on Wikipedia, ${countOf(title)}` },
    };
    return links[opens];
}

/** Where a title leads. A title that is not on this page, but on the one before, leads nowhere. */
export function linkOf(page: ShownPage, title: Placed): TitleLink | null {
    const { lang } = page.props;
    const name = title.title;
    if (page.component === 'Year') {
        const inYear = page.props.stories.find(({ titles: [one] }) => one.title === name)?.titles[0];
        if (!inYear) {
            return null;
        }
        // Its own link, also where others of the same story lead there too.
        const { href } = linkTo(inYear.opens, lang, inYear.month, inYear.lead, title);
        return { href, label: `${withCount(title)}, most in ${monthName(inYear.month)}` };
    }
    if (page.component === 'Month') {
        const story = page.props.stories.find(({ titles: [lead] }) => lead.title === title.lead);
        return story ? linkTo(story.opens, lang, page.props.month, title.lead, title) : null;
    }
    if (page.component === 'Story') {
        return linkTo(page.props.opens, lang, page.props.month, nameOf(page), title);
    }
    if (staysHere(page.props, name)) {
        return linkTo('article', lang, page.props.month, page.props.lead, title);
    }
    // Without its number, which the title in the middle of an article has beside it.
    return onWikipedia(lang, name);
}
