import type { ArticlePage as ArticleProps } from './generated/ArticlePage';
import type { MonthPage as MonthProps } from './generated/MonthPage';
import type { StoryPage as StoryProps } from './generated/StoryPage';
import type { YearPage as YearProps } from './generated/YearPage';

/** The pages drawn by the stage. The server says which one it is: `component` is the file in `pages/`. */
export type MonthPage = { component: 'Month'; url: string; props: MonthProps };
export type StoryPage = { component: 'Story'; url: string; props: StoryProps };
export type ArticlePage = { component: 'Article'; url: string; props: ArticleProps };
export type YearPage = { component: 'Year'; url: string; props: YearProps };
export type ShownPage = MonthPage | StoryPage | ArticlePage | YearPage;

/** A month and a year are both a cloud of titles over a line of days or weeks. */
export const isCloud = (page: ShownPage): page is MonthPage | YearPage =>
    page.component === 'Month' || page.component === 'Year';

/** The month as `2026-11`, or the year as `2026`: it stands in the same places. */
export const periodOf = (page: ShownPage) => (page.component === 'Year' ? page.props.year : page.props.month);

/** The title that a story or an article is about; a month and a year have none. */
export function nameOf(page: ShownPage): string {
    if (page.component === 'Article') {
        return page.props.title.title;
    }
    return page.component === 'Story' ? page.props.titles[0].title : '';
}

/** The lead of the story that a page belongs to; a month and a year have none. */
export const storyOf = (page: ShownPage) => (page.component === 'Article' ? page.props.lead : nameOf(page));
