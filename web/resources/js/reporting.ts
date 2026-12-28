/** The address of the Sentry project, which the server puts in the page only when errors of the site are reported. */
export function sentryAddress(page: Pick<Document, 'querySelector'>): string | null {
    return page.querySelector<HTMLMetaElement>('meta[name="sentry-dsn"]')?.content || null;
}

/** The release that runs, which the server names beside the address. A development build has none. */
function sentryRelease(page: Pick<Document, 'querySelector'>): string | undefined {
    return page.querySelector<HTMLMetaElement>('meta[name="sentry-release"]')?.content;
}

/**
 * Loads the reporter of errors once the browser is idle, so that it adds nothing to the first work of a page, which
 * on a slow phone already takes a second or two. Without an address nothing is requested at all. Done when errors are
 * reported from now on, or when it is certain that they will not be.
 */
export function reportErrors(
    page: Pick<Document, 'querySelector'> = document,
    whenIdle: (start: () => void) => void = idle,
    load: () => Promise<{ start: (dsn: string, release?: string) => void }> = () => import('./sentry'),
): Promise<void> {
    const dsn = sentryAddress(page);
    if (!dsn) {
        return Promise.resolve();
    }
    return new Promise((done) => {
        whenIdle(() => {
            // Without the reporter there is nobody to tell that it is missing.
            load()
                .then(({ start }) => start(dsn, sentryRelease(page)))
                .catch(() => {})
                .finally(done);
        });
    });
}

function idle(start: () => void) {
    // Safari has no requestIdleCallback.
    if ('requestIdleCallback' in window) {
        requestIdleCallback(start, { timeout: 5000 });
    } else {
        setTimeout(start, 2000);
    }
}
