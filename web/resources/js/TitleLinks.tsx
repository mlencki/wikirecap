import { Link } from '@inertiajs/react';
import type { PointerEvent } from 'react';
import type { Box } from './boxes';
import type { Placed } from './layout';
import { linkOf } from './links';
import { type ShownPage, isCloud } from './page';
import { leave, rest } from './preview';

interface Props {
    page: ShownPage;
    titles: Placed[];
    /** The same titles as they are on the chosen day. */
    shown: Placed[];
    moving: boolean;
    setActive: (title: string | null) => void;
}

/** A little more than the title, so that the pointer does not fall between the titles of one story. */
const areaOf = ({ x, y, width, height }: Box) => ({ left: x - 5, top: y - 4, width: width + 10, height: height + 8 });

/** The areas over the titles that are pointed at and clicked: the words themselves fly, these stand still. */
export default function TitleLinks({ page, titles, shown, moving, setActive }: Props) {
    const { lang } = page.props;
    return titles.map((title, i) => {
        const { box, isSource } = title;
        const key = title.id ?? title.title;
        const choice = isCloud(page) ? title.lead : title.title;
        const link = isSource ? null : linkOf(page, title);
        // In an article also a title that opens its own view here: the preview says what it is about.
        const hasPreview = link !== null && (link.leaves || page.component === 'Article');
        const common = {
            lang,
            // A title that cannot be seen on the chosen day cannot be pointed at either.
            style: { ...areaOf(box), visibility: shown[i]?.isHidden ? ('hidden' as const) : undefined },
            // Not "enter": titles also fly under a pointer that nobody moves.
            onPointerMove: ({ clientX: x, clientY: y, currentTarget }: PointerEvent<HTMLElement>) => {
                if (moving) {
                    return;
                }
                setActive(choice);
                if (hasPreview) {
                    // The title in the middle is almost as high as the screen: beside it there is no room.
                    const place = title.turned ? { x, y, width: 1, height: 1 } : currentTarget.getBoundingClientRect();
                    rest(title.title, lang, place);
                }
            },
            onPointerLeave: ({ relatedTarget }: PointerEvent<HTMLElement>) => {
                setActive(null);
                leave(relatedTarget);
            },
            onFocus: () => setActive(choice),
            onBlur: () => setActive(null),
        };
        if (isSource) {
            return <span key={key} {...common} className="title" aria-hidden="true" />;
        }
        if (!link) {
            return null;
        }
        if (link.leaves) {
            return (
                <a
                    key={key}
                    {...common}
                    className="title"
                    href={link.href}
                    target="_blank"
                    rel="noreferrer"
                    aria-label={link.label}
                />
            );
        }
        return (
            <Link
                key={key}
                {...common}
                className={isCloud(page) && !link.isRepeated ? 'title story' : 'title'}
                href={link.href}
                prefetch
                aria-label={link.label}
                // With the keyboard every story is visited once, at its lead.
                aria-hidden={link.isRepeated}
                tabIndex={link.isRepeated ? -1 : undefined}
            />
        );
    });
}
