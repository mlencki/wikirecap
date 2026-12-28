import { Link } from '@inertiajs/react';
import Name from '../Name';
import type { AboutPage } from '../generated/AboutPage';

export default function About({ home, logDays, version }: AboutPage) {
    return (
        <div className="stage about">
            <header>
                <p className="name">
                    {home ? (
                        <Link href={home}>
                            <Name />
                        </Link>
                    ) : (
                        <Name />
                    )}
                </p>
                <h1>About this site</h1>
                {home && (
                    <Link className="back" href={home}>
                        Back to the stories
                    </Link>
                )}
            </header>
            <main>
                <p>WikiRecap shows what people read on Wikipedia each month, and which articles they read together.</p>
                <section>
                    <p>
                        <strong>WikiRecap is not part of Wikipedia.</strong> It is a private, non-commercial project. It
                        is not endorsed by or affiliated with the Wikimedia Foundation, which owns the Wikipedia
                        trademark.
                    </p>
                    <p>
                        Wikipedia is written by volunteers and kept running by a non-profit. If you enjoy this site,
                        please support Wikipedia.
                    </p>
                    <p>
                        <strong>
                            <a href="https://donate.wikimedia.org/">Donate on Wikimedia's site</a>
                        </strong>
                    </p>
                </section>
                <p>
                    The numbers come from Wikimedia, which shares them with everyone:{' '}
                    <a href="https://dumps.wikimedia.org/other/pageview_complete/">page views</a> and{' '}
                    <a href="https://dumps.wikimedia.org/other/clickstream/">clicks between articles</a>. For older
                    months there are only page views, so you see the most read articles.
                </p>
                <details>
                    <summary>More about the data</summary>
                    <p>
                        Before May 2015 only visits to the desktop site were counted, bots included, and some days are
                        missing. The counts from December 2007 to mid-November 2011 come from “
                        <a href="https://cricca.disi.unitn.it/datasets/">
                            Cristian Consonni, Alberto Montresor. Wikipedia pagecounts-raw sorted by article.
                        </a>
                        ”
                    </p>
                    <p>
                        In months without clicks, a language model helped to group the articles, so some groups may be
                        wrong.
                    </p>
                    <p>
                        The data is in the <a href="https://dumps.wikimedia.org/legal.html">public domain</a>.{' '}
                        <a href="https://github.com/mlencki/wikirecap/blob/main/docs/data.md">
                            Read how it is processed
                        </a>
                        .
                    </p>
                </details>
                <p>
                    The icons come from <a href="https://doc.wikimedia.org/codex/latest/icons/overview.html">Codex</a>,
                    under <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>.
                </p>
                <h2>Author</h2>
                <p>WikiRecap is made by Mateusz Lencki.</p>
                <p>
                    Contact: <a href="mailto:mateusz@wikirecap.com">mateusz@wikirecap.com</a>
                </p>
                <p>
                    <a href="https://github.com/mlencki/wikirecap">Source code</a>
                    {version && (
                        <>
                            {', '}
                            <a href={`https://github.com/mlencki/wikirecap/releases/tag/v${version}`}>
                                Version {version}
                            </a>
                        </>
                    )}
                </p>
                <h2>Privacy</h2>
                <p>
                    This site sets no cookies and does not track you. The server keeps ordinary logs for {logDays} days
                    to keep the site working. If something breaks, an error report goes to an outside service. It holds
                    no personal data, and your IP address is not stored. Previews of articles come from Wikipedia, under{' '}
                    <a href="https://foundation.wikimedia.org/wiki/Policy:Privacy_policy">its own privacy policy</a>.
                </p>
            </main>
            <footer />
        </div>
    );
}
