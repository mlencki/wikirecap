import { router } from '@inertiajs/react';
import { type RefObject, useEffect } from 'react';

/** In pixels: a shorter movement of a finger is a tap. */
const SWIPE = 60;

/** Only the lists are `auto`: the bar that shows the progress of a slow page is a popover too, and takes no keys. */
const isListOpen = () => document.querySelector('[popover=auto]:popover-open') !== null;

/** Escape leads up: from an article to its story, from a story to its month. */
export function useEscape(up: string | null) {
    useEffect(() => {
        if (!up) {
            return;
        }
        const goUp = (event: KeyboardEvent) => {
            // Escape closes the list of languages first.
            if (event.key === 'Escape' && !isListOpen()) {
                router.visit(up);
            }
        };
        window.addEventListener('keydown', goUp);
        return () => window.removeEventListener('keydown', goUp);
    }, [up]);
}

/** Arrow keys and swipes over `area` lead to the month or year before and after. */
export function useTurning(
    area: RefObject<HTMLElement | null>,
    lang: string,
    previous: string | undefined,
    next: string | undefined,
) {
    useEffect(() => {
        const goTo = (other: string | undefined) => other && router.visit(`/${lang}/${other}`);
        const turn = (event: KeyboardEvent) => {
            const isTyping = event.target instanceof HTMLInputElement || event.target instanceof HTMLSelectElement;
            const hasModifier = event.altKey || event.ctrlKey || event.metaKey || event.shiftKey;
            // A key that is held would ask for the same page many times a second until it comes.
            if (event.repeat || isTyping || hasModifier || isListOpen()) {
                return;
            }
            if (event.key === 'ArrowLeft') {
                goTo(previous);
            } else if (event.key === 'ArrowRight') {
                goTo(next);
            }
        };
        // Swiping to the left turns to the next month, as the page of a book.
        let touched: Touch | null = null;
        const touch = (event: TouchEvent) => {
            touched = event.touches.length === 1 ? event.touches[0] : null;
        };
        const swipe = (event: TouchEvent) => {
            const [start, end] = [touched, event.changedTouches[0]];
            touched = null;
            if (!start || !end) {
                return;
            }
            const [x, y] = [end.clientX - start.clientX, end.clientY - start.clientY];
            if (Math.abs(x) > SWIPE && Math.abs(x) > 2 * Math.abs(y)) {
                goTo(x < 0 ? next : previous);
            }
        };
        const main = area.current!;
        window.addEventListener('keydown', turn);
        main.addEventListener('touchstart', touch, { passive: true });
        main.addEventListener('touchend', swipe);
        return () => {
            window.removeEventListener('keydown', turn);
            main.removeEventListener('touchstart', touch);
            main.removeEventListener('touchend', swipe);
        };
    }, [area, lang, previous, next]);
}
