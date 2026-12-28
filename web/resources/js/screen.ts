import { type RefObject, useEffect, useLayoutEffect, useState } from 'react';
import type { Measure } from './layout';
import { loadFonts, measureWith } from './measure';

/**
 * The size of an element and the page it was measured for. A new page may change what stands around the element, so
 * it is measured again before the page is shown: a size of the page before would lay the view out twice.
 */
export function useSize(element: RefObject<HTMLElement | null>, page: string) {
    const [size, setSize] = useState({ page: '', width: 0, height: 0 });
    useLayoutEffect(() => {
        const measure = () => {
            const { clientWidth: width, clientHeight: height } = element.current!;
            setSize((old) =>
                old.page === page && old.width === width && old.height === height ? old : { page, width, height },
            );
        };
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(element.current!);
        return () => observer.disconnect();
    }, [element, page]);
    return size;
}

/** Measures text in the fonts of the page. Null until they are here, because other fonts have other widths. */
export function useMeasure(): Measure | null {
    const [measure, setMeasure] = useState<Measure | null>(null);
    useEffect(() => {
        void loadFonts().then(() => setMeasure(() => measureWith()));
    }, []);
    return measure;
}
