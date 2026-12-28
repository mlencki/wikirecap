import { expect, test } from 'vite-plus/test';
import type { Placed } from './layout';
import { type Pointed, levelOf, levelOfNumber } from './levels';

const title = (name: string, lead: string, group: number | null): Placed => ({
    title: name,
    views: 100,
    peak: 10,
    daily: [100],
    lead,
    group,
    size: 20,
    weight: 400,
    box: { x: 0, y: 0, width: 80, height: 20 },
    words: [{ text: name, x: 0, y: 0 }],
});
const cat = title('Cat', 'Cat', 1);
const kitten = title('Kitten', 'Cat', 1);
const cafe = title('Café', 'Café', 1);
const dog = title('Dog', 'Dog', null);
const nothing: Pointed = { active: null, isCloud: true, near: new Set(), group: null, rising: new Set() };

test('on a month a story lights up, its group a little less, and the others fade', () => {
    const pointed = { ...nothing, active: 'Cat', group: 1 };
    expect([cat, kitten, cafe, dog].map((one) => levelOf(one, pointed))).toEqual([
        'chosen',
        'chosen',
        'related',
        'quiet',
    ]);
});

test('in a story a title lights up, and those its readers came from or went to a little less', () => {
    const pointed = { ...nothing, isCloud: false, active: 'Kitten', near: new Set(['Kitten', 'Dog']) };
    expect([cat, kitten, dog].map((one) => levelOf(one, pointed))).toEqual(['quiet', 'chosen', 'related']);
});

test('stories without a group do not belong together', () => {
    const emu = title('Emu', 'Emu', null);
    expect(levelOf(emu, { ...nothing, active: 'Dog', group: null })).toBe('quiet');
});

test('in a story the lead lights up alone', () => {
    expect(levelOf(kitten, { ...nothing, isCloud: false, active: 'Cat' })).toBe('quiet');
});

test('a number lights up with its titles', () => {
    const stream = { ends: ['Cat', 'Dog'], isInTheWay: false };
    const pointed = { ...nothing, isCloud: false, near: new Set(['Cat', 'Dog', 'Emu']) };
    expect(levelOfNumber(stream, { ...pointed, active: 'Dog' })).toBe('chosen');
    // Both ends have a stream to Emu, but this number is of the stream between them.
    expect(levelOfNumber(stream, { ...pointed, active: 'Emu' })).toBe('quiet');
    // In an article a number belongs to one title.
    expect(levelOfNumber({ ends: ['Cat'], isInTheWay: false }, { ...pointed, active: 'Dog' })).toBe('related');
});

test('the number of a stream that runs over a title is shown only when one of its ends is chosen', () => {
    const stream = { ends: ['Cat', 'Dog'], isInTheWay: true };
    expect(levelOfNumber(stream, nothing)).toBe('quiet');
    expect(levelOfNumber({ ...stream, isInTheWay: false }, nothing)).toBe('plain');
    expect(levelOfNumber(stream, { ...nothing, active: 'Cat' })).toBe('chosen');
});

test('while nothing is pointed at, only the titles that rose on the chosen day are lit', () => {
    expect(levelOf(cat, nothing)).toBe('plain');
    expect(levelOf(cat, { ...nothing, rising: new Set(['Cat']) })).toBe('chosen');
});
