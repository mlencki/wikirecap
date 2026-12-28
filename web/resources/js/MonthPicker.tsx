import { Link } from '@inertiajs/react';
import { cdxIconExpand } from '@wikimedia/codex-icons';
import { useRef, useState } from 'react';
import Icon from './Icon';
import { monthName, monthWord } from './steps';

/**
 * The years in one row, and below them the twelve months of one year and the year as a whole. Choosing another year
 * only shows its months, so that a long run of years never makes the list longer. Months that are not published are
 * shown, but cannot be chosen.
 */
export default function MonthPicker({
    lang,
    month,
    months,
    years,
    label,
}: {
    lang: string;
    /** The month or the year that is shown. */
    month: string;
    months: string[];
    /** The years that can be shown as a whole. */
    years: string[];
    label: string;
}) {
    const published = new Set(months);
    const button = useRef<HTMLButtonElement>(null);
    const list = useRef<HTMLDivElement>(null);
    // The page a link leads to may be of the same month, and then nothing else closes the list.
    const close = () => list.current!.hidePopover();
    // Right under the month, but never past the edge of the screen.
    const place = () => {
        const { left, bottom } = button.current!.getBoundingClientRect();
        const { style, offsetWidth } = list.current!;
        style.top = `${bottom + 6}px`;
        style.left = `${Math.max(8, Math.min(left, window.innerWidth - 8 - offsetWidth))}px`;
    };
    const yearsOfMonths = [...new Set(months.map((one) => one.slice(0, 4)))].sort();
    const [shown, setShown] = useState(month.slice(0, 4));
    return (
        <div className="month-picker">
            <button
                ref={button}
                type="button"
                popoverTarget="months"
                aria-label={`${month.length === 4 ? 'Year' : 'Month'}: ${label}`}
            >
                {label}
                <Icon path={cdxIconExpand as string} />
            </button>
            <div ref={list} id="months" popover="auto" onToggle={place}>
                <div className="years">
                    {yearsOfMonths.map((year) =>
                        // A real link, so that every year can be reached from any page, also by programs. A click only
                        // shows its months; a click with a key held, as to open a new tab, opens the year.
                        years.includes(year) ? (
                            <a
                                key={year}
                                href={`/${lang}/${year}`}
                                aria-current={year === shown ? 'true' : undefined}
                                onClick={(event) => {
                                    if (event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey) {
                                        event.preventDefault();
                                        setShown(year);
                                    }
                                }}
                            >
                                {year}
                            </a>
                        ) : (
                            <button
                                key={year}
                                type="button"
                                aria-current={year === shown ? 'true' : undefined}
                                onClick={() => setShown(year)}
                            >
                                {year}
                            </button>
                        ),
                    )}
                </div>
                {years.includes(shown) && (
                    <Link
                        className="whole"
                        href={`/${lang}/${shown}`}
                        aria-current={shown === month ? 'true' : undefined}
                        aria-label={`The whole year ${shown}`}
                        onClick={close}
                        prefetch
                    >
                        The whole year
                    </Link>
                )}
                <ul>
                    {Array.from({ length: 12 }, (_, i) => {
                        const code = `${shown}-${String(i + 1).padStart(2, '0')}`;
                        return (
                            <li key={code}>
                                {published.has(code) ? (
                                    <Link
                                        href={`/${lang}/${code}`}
                                        aria-current={code === month ? 'true' : undefined}
                                        aria-label={monthName(code)}
                                        onClick={close}
                                        prefetch
                                    >
                                        {monthWord(i, true)}
                                    </Link>
                                ) : (
                                    <span aria-hidden="true">{monthWord(i, true)}</span>
                                )}
                            </li>
                        );
                    })}
                </ul>
            </div>
        </div>
    );
}
