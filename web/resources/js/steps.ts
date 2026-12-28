import type { Step } from './generated/Step';
import type { Span } from './layout';

/**
 * Written out, because the interface is English: the first date a browser formats costs a slowed phone about 120 ms,
 * while the page cannot answer.
 */
const MONTHS = [
    'January',
    'February',
    'March',
    'April',
    'May',
    'June',
    'July',
    'August',
    'September',
    'October',
    'November',
    'December',
];

/** "November", or "Nov"; months are counted from 0. */
export const monthWord = (month: number, short = false) => (short ? MONTHS[month].slice(0, 3) : MONTHS[month]);

/** Of a month as `2026-11` or a day as `2026-11-05`, counted from 0. */
export const monthOf = (date: string) => Number(date.slice(5, 7)) - 1;

/** "November 2026" for a month, "2026" for a year. */
export const monthName = (month: string) =>
    month.length === 4 ? month : `${monthWord(monthOf(month))} ${month.slice(0, 4)}`;

/** "November 5", or "Nov 5"; `day` is written as `2026-11-05`. */
export const dayName = (day: string, short = false) => `${monthWord(monthOf(day), short)} ${Number(day.slice(8, 10))}`;

/** The days of a month, each a step of its own. */
export function stepsOfMonth(month: string, days: number): Step[] {
    return Array.from({ length: days }, (_, day) => {
        const date = `${month}-${String(day + 1).padStart(2, '0')}`;
        return { from: date, to: date, days: 1 };
    });
}

/** A day as "March 5"; a week short, as "Mar 5–11" or "Mar 29 – Apr 4", because long names do not fit on one line. */
export function stepName({ from, to }: Step): string {
    if (from === to) {
        return dayName(from);
    }
    const first = dayName(from, true);
    if (from.slice(0, 7) === to.slice(0, 7)) {
        return `${first}–${Number(to.slice(8, 10))}`;
    }
    return `${first} – ${dayName(to, true)}`;
}

/** The month or year before and after this one in a list, if there are such. None beside one that is not in it. */
export function around(all: string[], current: string): [string | undefined, string | undefined] {
    const index = all.indexOf(current);
    return index === -1 ? [undefined, undefined] : [all[index - 1], all[index + 1]];
}

/**
 * What the months of a year cover: "The whole year", or "January to November" while the year is not whole. With a
 * month missing between them only their number is true: "10 months".
 */
export function coveredName(months: string[]): string {
    if (months.length === 12) {
        return 'The whole year';
    }
    const numbers = months.map(monthOf);
    const inRow = numbers.every((month, i) => month === numbers[0] + i);
    if (numbers.length === 0 || !inRow) {
        return `${numbers.length} months`;
    }
    const [first, last] = [numbers[0], numbers[numbers.length - 1]].map((month) => monthWord(month));
    return first === last ? first : `${first} to ${last}`;
}

/** How long the peak of a title in a year lasts: a week, out of all the days that are covered. */
export const spanOf = (steps: Step[]): Span => ({
    peakDays: 7,
    allDays: steps.reduce((sum, { days }) => sum + days, 0),
});
