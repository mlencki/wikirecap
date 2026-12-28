import type { Way } from './flows';
import type { ShownPage } from './page';

/** The streams and numbers of a story or an article in words, for screen readers. */
export default function SpokenClicks({ page, ways }: { page: ShownPage; ways: Way[] }) {
    const { lang } = page.props;
    const isArticle = page.component === 'Article';
    return (
        <>
            {isArticle && (
                <p className="sr-only">
                    <span lang={lang}>{page.props.title.title}</span>
                    {`: ${page.props.title.views.toLocaleString('en')} views`}
                </p>
            )}
            {ways.length > 0 && (
                <ul
                    className="sr-only"
                    aria-label={isArticle ? 'Where readers came from and went' : 'Clicks between the articles'}
                >
                    {ways.map(({ from, to, there, back, isFromSource }) => (
                        <li key={JSON.stringify([from, to, isFromSource])}>
                            From <span lang={isFromSource ? 'en' : lang}>{from}</span> to <span lang={lang}>{to}</span>
                            {`: ${there.toLocaleString('en')} clicks${isArticle ? '' : `, back: ${back.toLocaleString('en')}`}`}
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}
