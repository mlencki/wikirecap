import { expect, test } from 'vite-plus/test';
import { reportErrors, sentryAddress } from './reporting';
import { options, withoutReader } from './sentry';

const DSN = 'https://public@sentry.invalid/1';

function pageWith(dsn: string | null) {
    return { querySelector: () => (dsn === null ? null : { content: dsn }) } as unknown as Document;
}

test('without an address the reporter is never loaded', () => {
    let loaded = 0;
    for (const page of [pageWith(null), pageWith('')]) {
        void reportErrors(
            page,
            (start) => start(),
            async () => {
                loaded++;
                return { start: () => {} };
            },
        );
    }
    expect(loaded).toBe(0);
    expect(sentryAddress(pageWith(''))).toBeNull();
});

test('with an address the reporter is loaded when the browser is idle, not before', async () => {
    const waiting: (() => void)[] = [];
    const started: string[] = [];
    void reportErrors(
        pageWith(DSN),
        (start) => waiting.push(start),
        async () => ({ start: (dsn) => started.push(dsn) }),
    );
    expect(started).toEqual([]);
    waiting.forEach((start) => start());
    await new Promise((resolve) => setTimeout(resolve));
    expect(started).toEqual([DSN]);
});

test('a reporter that cannot be loaded makes no error of its own', async () => {
    await expect(
        reportErrors(
            pageWith(DSN),
            (start) => start(),
            () => Promise.reject(new Error('no network')),
        ),
    ).resolves.toBeUndefined();
});

test('only errors are reported, with nothing about the reader', () => {
    const chosen = options(DSN);
    expect(chosen.dsn).toBe(DSN);
    expect(chosen.integrations.map(({ name }) => name).toSorted()).toEqual([
        'Dedupe',
        'GlobalHandlers',
        'LinkedErrors',
    ]);
    expect(chosen).not.toHaveProperty('tracesSampleRate');
    expect(chosen).not.toHaveProperty('tracesSampler');
    expect(chosen.dataCollection).toMatchObject({ userInfo: false, cookies: false, httpHeaders: false });
    expect(chosen.dataCollection?.urlQueryParams).toBe(false);
    expect(chosen.maxBreadcrumbs).toBe(0);
});

test('an event keeps the page without its query and loses the reader', () => {
    const event = withoutReader(
        {
            type: undefined,
            user: { ip_address: '{{auto}}' },
            breadcrumbs: [{ message: 'Café' }],
            request: {
                url: 'https://example.com/en/2026-11/Cat?token=secret#top',
                headers: { 'User-Agent': 'Browser' },
                query_string: 'token=secret',
            },
        },
        { origin: 'https://example.com', pathname: '/en/2026-11/Cat' },
    );
    expect(event.request).toEqual({ url: 'https://example.com/en/2026-11/Cat' });
    expect(event.user).toBeUndefined();
    expect(event.breadcrumbs).toBeUndefined();
    expect(JSON.stringify(event)).not.toMatch(/secret|Browser|auto/);
});
