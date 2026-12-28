import { Link } from '@inertiajs/react';
import { cdxIconNext, cdxIconPrevious } from '@wikimedia/codex-icons';
import Icon from './Icon';
import LanguagePicker from './LanguagePicker';
import MonthPicker from './MonthPicker';
import Name from './Name';
import { addressOf } from './links';
import { type ShownPage, nameOf, periodOf } from './page';
import { monthName } from './steps';

interface Props {
    page: ShownPage;
    /** The months or years before and after. */
    previous: string | undefined;
    next: string | undefined;
    /** Where the link back leads, if there is one. */
    up: string | null;
}

/** The name of the site, the month with its list and arrows, the way back and the languages. */
export default function Header({ page, previous, next, up }: Props) {
    const { lang, languages, months, years } = page.props;
    const period = periodOf(page);
    const name = nameOf(page);
    return (
        <header>
            <p className="name">
                <Link href={addressOf(page)}>
                    <Name />
                </Link>
            </p>
            <div className="heading">
                <h1>
                    What people read on Wikipedia
                    {/* On a phone the month stands on a line of its own. */}
                    <span className="phone:sr-only">,</span>{' '}
                    <span className="sr-only">
                        {monthName(period)}
                        {name && (
                            <>
                                : <span lang={lang}>{name}</span>
                            </>
                        )}
                    </span>
                </h1>
                <div className="months">
                    <MonthLink lang={lang} month={previous} icon={cdxIconPrevious.ltr as string} />
                    <MonthPicker
                        key={`${lang} ${period}`}
                        lang={lang}
                        month={period}
                        months={months}
                        years={years}
                        label={monthName(period)}
                    />
                    <MonthLink lang={lang} month={next} icon={cdxIconNext.ltr as string} />
                </div>
            </div>
            {up && (
                <Link className="back" href={up}>
                    {page.component === 'Article' ? 'Back to the story' : 'All stories'}
                </Link>
            )}
            <LanguagePicker key={lang} lang={lang} languages={languages} month={period} />
        </header>
    );
}

/** An arrow to the month before or after, or an empty place of the same size. */
function MonthLink({ lang, month, icon }: { lang: string; month: string | undefined; icon: string }) {
    if (!month) {
        return <span className="month" />;
    }
    return (
        <Link className="month" href={`/${lang}/${month}`} prefetch aria-label={monthName(month)}>
            <Icon path={icon} />
        </Link>
    );
}
