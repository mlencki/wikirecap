export interface Explained {
    title: string;
    text: string;
    /** The same request may work a little later. */
    again: boolean;
}

const KNOWN: Record<number, Omit<Explained, 'again'>> = {
    404: {
        title: 'This page is not here',
        text: 'The month, story or article may not be published yet, or the address may be mistyped.',
    },
    405: { title: 'This page can only be read', text: 'The site has nothing to send or change, only pages to read.' },
    408: { title: 'The request took too long', text: 'The connection was too slow to finish it. Try again.' },
    413: { title: 'The request is too large', text: 'The site takes no files or long forms, only addresses of pages.' },
    429: { title: 'Too many requests at once', text: 'Wait a minute, then try again.' },
    502: { title: 'The site cannot be reached', text: 'It may be starting or being updated. Try again in a minute.' },
    503: { title: 'The site is busy', text: 'The page took too long to make. Try again in a minute.' },
    504: { title: 'The site cannot be reached', text: 'It may be starting or being updated. Try again in a minute.' },
};

const CLIENT = {
    title: 'This request cannot be answered',
    text: 'The address or the request is not one this site knows.',
};
const SERVER = {
    title: 'The page could not be made',
    text: 'Something failed on the server. Try again in a minute.',
};

/** What a visitor is told about an error, by its HTTP status. */
export function explain(status: number): Explained {
    const known = KNOWN[status] ?? (status >= 500 ? SERVER : CLIENT);
    return { ...known, again: status >= 500 || status === 408 || status === 429 };
}
