import type { Box } from './boxes';

/** In milliseconds: a pointer that only passes over a title asks Wikipedia for nothing. */
const REST = 500;
/** Narrower than this, the component shows its version for phones, which covers the page. */
const CAN_REST = '(hover: hover) and (min-width: 769px)';

let timer: number | undefined;
/** The pointer has rested, and the preview is there or on its way. */
let isShown = false;
/** Stands where the title is. The component is made for links in a text, and ours fly and change. */
let anchor: HTMLElement | null = null;

async function start() {
    const [{ default: preview }] = await Promise.all([
        import('wikipedia-preview'),
        // By its path, because the package does not offer it by name.
        import('../../node_modules/wikipedia-preview/dist/wikipedia-preview.css'),
    ]);
    if (!anchor) {
        anchor = document.createElement('span');
        anchor.className = 'preview-anchor';
        anchor.dataset.wikipediaPreview = '';
        anchor.ariaHidden = 'true';
        document.body.append(anchor);
        preview.init({ root: document.body, selector: '.preview-anchor', prefersColorScheme: 'light' });
    }
    return anchor;
}

/**
 * Shows what Wikipedia says about an article, with the component Wikimedia makes for other websites. Called on every
 * movement of the pointer over a title, so the time of rest begins again with each.
 */
export function rest(title: string, lang: string, box: Box) {
    if (isShown || !matchMedia(CAN_REST).matches) {
        return;
    }
    clearTimeout(timer);
    timer = window.setTimeout(async () => {
        isShown = true;
        const mine = timer;
        // The page is whole without previews, so one that cannot be loaded is no error.
        const place = await start().catch(() => null);
        // The pointer may have left while the component was loading.
        if (!place || timer !== mine) {
            return;
        }
        // The component decodes the title.
        place.dataset.wpTitle = encodeURIComponent(title);
        place.dataset.wpLang = lang;
        Object.assign(place.style, {
            left: `${box.x}px`,
            top: `${box.y}px`,
            width: `${box.width}px`,
            height: `${box.height}px`,
        });
        const middle = { clientX: box.x + box.width / 2, clientY: box.y + box.height / 2 };
        place.dispatchEvent(new PointerEvent('pointerenter', middle));
    }, REST);
}

/** With `to`, the element the pointer went to: the preview stays when that is the preview itself. */
export function leave(to: EventTarget | null = null) {
    clearTimeout(timer);
    timer = undefined;
    isShown = false;
    anchor?.dispatchEvent(new MouseEvent('mouseleave', { relatedTarget: to instanceof Element ? to : document.body }));
}
