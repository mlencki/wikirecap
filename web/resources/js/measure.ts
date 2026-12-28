import type { Measure } from './layout';

/**
 * Every word has this font size and only its scale changes: browsers move and scale text smoothly,
 * but changing the font size makes them lay it out again.
 */
export const FONT_SIZE = 48;

/** The spaces of this font are too narrow for small heavy text. Relative to the font size. */
const WIDER_SPACE = 0.05;
/** The font of the titles, as in app.css. */
const FONT = '"Source Serif 4 Variable", serif';
/** The font of everything else. */
const PLAIN_FONT = '"Inter Tight Variable", sans-serif';

/** Ends when the fonts of the page are here, or cannot be had: then the browser takes others instead. */
export function loadFonts(): Promise<unknown> {
    // One letter from each file: Latin (also ß, é, ñ, ç, ã) and Latin Extended (ą). Vietnamese letters would need a third.
    const fonts = [FONT, PLAIN_FONT].map((font) => document.fonts.load(`400 ${FONT_SIZE}px ${font}`, 'aą'));
    return Promise.allSettled(fonts);
}

/** Measures text in the fonts of the page, which have to be loaded: other fonts have other widths. */
export function measureWith(): Measure {
    const pen = document.createElement('canvas').getContext('2d')!;
    const known = new Map<string, number>();
    return (text, weight, plain = false) => {
        const key = `${plain} ${weight} ${text}`;
        if (!known.has(key)) {
            pen.font = `${weight} ${FONT_SIZE}px ${plain ? PLAIN_FONT : FONT}`;
            known.set(key, pen.measureText(text).width / FONT_SIZE + (text.split(' ').length - 1) * WIDER_SPACE);
        }
        return known.get(key)!;
    };
}
