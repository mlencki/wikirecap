import { cdxIconLinkExternal } from '@wikimedia/codex-icons';
import Icon from './Icon';
import { type Pointed, levelOfNumber } from './levels';
import type { Shown } from './view';

/** Clicks on the streams of a story, or below the titles of an article. */
export default function Numbers({ numbers, pointed }: { numbers: Shown[]; pointed: Pointed }) {
    const sign = <Icon path={cdxIconLinkExternal.ltr as string} />;
    return numbers.map(({ key, text, box, align, leaves, ...number }) => (
        <span
            key={key}
            className="clicks"
            aria-hidden="true"
            data-level={levelOfNumber(number, pointed)}
            style={{ left: box.x, top: box.y, width: box.width, textAlign: align }}
        >
            {/* At the outer side, so that the digits of all numbers begin or end at the same place. */}
            {leaves && align === 'right' && sign}
            {text}
            {leaves && align !== 'right' && sign}
        </span>
    ));
}
