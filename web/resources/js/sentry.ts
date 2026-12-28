// Loaded only by reporting.ts, after the page has started. A client of its own rather than `init`, so that only the
// parts listed below are built in: no sessions, breadcrumbs, console messages, tracing or replay.
import {
    BrowserClient,
    type ErrorEvent,
    dedupeIntegration,
    defaultStackParser,
    getCurrentScope,
    globalHandlersIntegration,
    linkedErrorsIntegration,
    makeFetchTransport,
} from '@sentry/browser';

export function start(dsn: string, release?: string): void {
    const client = new BrowserClient(options(dsn, release));
    getCurrentScope().setClient(client);
    client.init();
}

export function options(dsn: string, release?: string): ConstructorParameters<typeof BrowserClient>[0] {
    return {
        dsn,
        release,
        environment: import.meta.env.MODE,
        transport: makeFetchTransport,
        stackParser: defaultStackParser,
        // Uncaught errors and rejected promises, the causes of an error, and the same error once.
        integrations: [globalHandlersIntegration(), linkedErrorsIntegration(), dedupeIntegration()],
        // Nothing the SDK could find out about the reader: no IP address, user agent, headers, cookies or query.
        dataCollection: {
            userInfo: false,
            cookies: false,
            httpHeaders: false,
            httpBodies: [],
            urlQueryParams: false,
            stackFrameVariables: false,
        },
        maxBreadcrumbs: 0,
        sendClientReports: false,
        beforeSend: (event) => withoutReader(event, window.location),
    };
}

/** The last word on every event: of the request only the page without its query, no user and no breadcrumbs. */
export function withoutReader(event: ErrorEvent, page: Pick<Location, 'origin' | 'pathname'>): ErrorEvent {
    return { ...event, user: undefined, breadcrumbs: undefined, request: { url: page.origin + page.pathname } };
}
