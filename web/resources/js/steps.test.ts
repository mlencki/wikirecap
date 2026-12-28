import { expect, test } from 'vite-plus/test';
import { around, coveredName, monthName, monthWord, stepName, stepsOfMonth } from './steps';

test('a month has a step for every day', () => {
    const steps = stepsOfMonth('2026-11', 30);
    expect(steps).toHaveLength(30);
    expect(steps[4]).toEqual({ from: '2026-11-05', to: '2026-11-05', days: 1 });
});

test('a step is named by its days', () => {
    expect(stepName({ from: '2026-03-05', to: '2026-03-05', days: 1 })).toBe('March 5');
    expect(stepName({ from: '2026-03-05', to: '2026-03-11', days: 7 })).toBe('Mar 5–11');
    // Weeks are short, so that the name of every one fits on one line.
    expect(stepName({ from: '2026-03-29', to: '2026-04-04', days: 7 })).toBe('Mar 29 – Apr 4');
});

test('the month or year before and after, if there is one', () => {
    const months = ['2024-12', '2025-01', '2025-02', '2026-11'];
    expect(around(['2024', '2025', '2026'], '2025')).toEqual(['2024', '2026']);
    expect(around(months, '2024-12')).toEqual([undefined, '2025-01']);
    expect(around(months, '2026-10')).toEqual([undefined, undefined]);
});

test('a year that is not whole is named by its months', () => {
    expect(coveredName(['2026-10', '2026-11'])).toBe('October to November');
    expect(coveredName(['2026-11'])).toBe('November');
    expect(coveredName(Array.from({ length: 12 }, (_, i) => `2026-${String(i + 1).padStart(2, '0')}`))).toBe(
        'The whole year',
    );
});

test('a year with a month missing between the others is named by their number', () => {
    expect(coveredName(['2026-01', '2026-02', '2026-04'])).toBe('3 months');
    expect(coveredName([])).toBe('0 months');
});

test('months are named as the browser names them in English', () => {
    for (let month = 0; month < 12; month++) {
        const date = new Date(Date.UTC(2026, month, 1));
        const browser = (month: 'long' | 'short') => date.toLocaleDateString('en', { month, timeZone: 'UTC' });
        expect(monthWord(month)).toBe(browser('long'));
        expect(monthWord(month, true)).toBe(browser('short'));
    }
    expect(monthName('2026-09')).toBe('September 2026');
    expect(monthName('2026')).toBe('2026');
});
