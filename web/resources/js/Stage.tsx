import { Link, usePage } from '@inertiajs/react';
import { AnimatePresence, LazyMotion, domAnimation, useReducedMotion } from 'motion/react';
import { type ReactNode, useMemo, useRef } from 'react';
import Background from './Background';
import Header from './Header';
import Numbers from './Numbers';
import Particles from './Particles';
import SpokenClicks from './SpokenClicks';
import Timeline from './Timeline';
import TitleLinks from './TitleLinks';
import Word, { type Floating } from './Word';
import { onDay, risers, totals } from './days';
import { useFlights } from './flying';
import { usePace } from './frames';
import { countOf } from './layout';
import { type Pointed, levelOf } from './levels';
import { addressOf, upFrom } from './links';
import { type ShownPage, isCloud, nameOf, periodOf } from './page';
import { usePlaying } from './playing';
import { useMeasure, useSize } from './screen';
import { around, coveredName } from './steps';
import { isTall } from './tallArticle';
import { useEscape, useTurning } from './turning';
import { useView } from './view';

/** Stays on the screen when the page changes, so the words can fly from one view to the next. */
export default function Stage({ children }: { children: ReactNode }) {
    // Inertia only knows that the name of a page is a text; here it becomes one of the four.
    const page = usePage<ShownPage['props']>() as ShownPage;
    const { lang, months, years, background } = page.props;
    const isYear = page.component === 'Year';
    const inCloud = isCloud(page);

    const area = useRef<HTMLDivElement>(null);
    const size = useSize(area, page.url);
    const { width, height } = size;
    const measure = useMeasure();
    const still = useReducedMotion() ?? false;
    const view = useView(page, size, measure);
    const { titles, ownTitles, ways, numbers, active, setActive } = view;

    const { steps, moveTime, at, playing, choose, play } = usePlaying(page, ownTitles);
    const shown = useMemo(
        () => (inCloud && at !== null ? onDay(ownTitles, at) : titles),
        [inCloud, at, titles, ownTitles],
    );
    const timeline = useMemo(
        () => totals(active === null ? ownTitles : ownTitles.filter(({ lead }) => lead === active)),
        [ownTitles, active],
    );

    const up = upFrom(page);
    const [previous, next] = around(isYear ? years : months, periodOf(page));
    useEscape(up);
    useTurning(area, lang, previous, next);

    const pointed: Pointed = {
        active,
        isCloud: inCloud,
        near: new Set(
            ways.filter((way) => way.from === active || way.to === active).flatMap(({ from, to }) => [from, to]),
        ),
        group: inCloud ? (page.props.stories.find(({ titles }) => titles[0].title === active)?.group ?? null) : null,
        rising: new Set(inCloud && at !== null ? risers(ownTitles, at) : []),
    };
    const { finder, drawn, flights, back, isWaiting, isFlying, moving } = useFlights({
        page,
        titles,
        entries: shown.map((title) => ({
            // The same title may stand in two languages. Not the language of the page, which changes before the titles.
            key: `${view.lang} ${title.id ?? title.title}`,
            title,
            level: levelOf(title, pointed),
        })),
        area: size,
        still,
    });
    const pace = usePace(!moving && !still);
    // From one page to the next the titles of the last one stay for a moment.
    const isAtRest = !moving && titles === ownTitles;
    let floating: Floating = 'paused';
    if (isFlying || (isAtRest && !inCloud)) {
        floating = 'gone';
    } else if (isAtRest && inCloud && pace.words && at === null) {
        floating = 'yes';
    }
    const noted = page.component === 'Story' && titles.find(({ title }) => title === active);
    // Streams and numbers of another story or article are new ones, also between the same titles.
    const subject = addressOf(page) + nameOf(page);

    return (
        <div className="stage">
            {children}
            <Header page={page} previous={previous} next={next} up={up} />
            <main ref={area} data-moving={moving}>
                {/* The font must be here before the text is drawn. */}
                {measure && (
                    <Background
                        list={background}
                        titles={ownTitles}
                        width={width}
                        height={height}
                        drifting={pace.rows}
                        finder={finder}
                    />
                )}
                {/* Not during the flight, which needs the whole computer. */}
                {ways.length > 0 && !moving && (
                    <Particles
                        key={subject}
                        // On a phone the streams of a story are short and thin, and need as much of it.
                        trail={page.component === 'Article' || isTall(width, height) ? 2.2 : 1}
                        ways={ways}
                        active={active}
                        width={width}
                        height={height}
                        still={still}
                    />
                )}
                {/* After the words have landed, like the streams. */}
                {!moving && <Numbers key={`numbers ${subject}`} numbers={numbers} pointed={pointed} />}
                <ul lang={lang} data-days={at !== null}>
                    {/* Only the part of Motion that is used here. */}
                    <LazyMotion features={domAnimation} strict>
                        <AnimatePresence custom={back}>
                            {drawn.map(({ key, title, level }) =>
                                title.words.map((word, i) => (
                                    <Word
                                        key={`${key} ${i}`}
                                        titleKey={key}
                                        word={word}
                                        index={i}
                                        title={title}
                                        level={level}
                                        flight={moving ? flights.get(key) : undefined}
                                        isWaiting={isWaiting}
                                        isOnDay={at !== null}
                                        moveTime={moveTime}
                                        still={still}
                                        floating={floating}
                                        measure={measure!}
                                    />
                                )),
                            )}
                        </AnimatePresence>
                    </LazyMotion>
                </ul>
                <TitleLinks page={page} titles={titles} shown={shown} moving={moving} setActive={setActive} />
                <SpokenClicks page={page} ways={ways} />
            </main>
            <footer>
                {inCloud ? (
                    <Timeline
                        steps={steps}
                        whole={isYear ? coveredName(page.props.covered) : 'The whole month'}
                        unit={isYear ? 'week' : 'day'}
                        views={timeline}
                        at={at}
                        playing={playing}
                        moveTime={moveTime}
                        choose={choose}
                        play={play}
                    />
                ) : (
                    <p className="note" aria-live="polite">
                        {noted && (
                            <>
                                <span lang={lang}>{noted.title}</span>: {countOf(noted)}
                            </>
                        )}
                    </p>
                )}
                <p>
                    Not affiliated with the Wikimedia Foundation. <Link href="/about">About this site</Link>
                </p>
            </footer>
        </div>
    );
}
