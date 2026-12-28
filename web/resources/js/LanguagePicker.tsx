import { Link } from '@inertiajs/react';
import { cdxIconExpand, cdxIconLanguage } from '@wikimedia/codex-icons';
import { useRef } from 'react';
import Icon from './Icon';

const names = new Map<string, string>();

/** Every language under its own name, as on Wikipedia. */
function nameOf(code: string) {
    // Kept, because the header is drawn again whenever a title is pointed at.
    if (!names.has(code)) {
        const name = new Intl.DisplayNames([code], { type: 'language' }).of(code) ?? code;
        names.set(code, name.charAt(0).toLocaleUpperCase(code) + name.slice(1));
    }
    return names.get(code)!;
}

/** Chooses a Wikipedia, not the language of this website. Works like the list of languages of an article there. */
export default function LanguagePicker({
    lang,
    languages,
    month,
}: {
    lang: string;
    languages: string[];
    month: string;
}) {
    const list = useRef<HTMLUListElement>(null);
    return (
        <div className="languages">
            <button type="button" popoverTarget="languages" aria-label={`Wikipedia in: ${nameOf(lang)}`}>
                <Icon path={cdxIconLanguage as string} />
                <span lang={lang}>{nameOf(lang)}</span>
                <Icon path={cdxIconExpand as string} />
            </button>
            <ul ref={list} id="languages" popover="auto">
                {languages.map((code) => (
                    <li key={code}>
                        <Link
                            href={`/${code}/${month}`}
                            lang={code}
                            hrefLang={code}
                            aria-current={code === lang ? 'true' : undefined}
                            // The page it leads to may have the same language, and then nothing else closes the list.
                            onClick={() => list.current!.hidePopover()}
                            prefetch
                        >
                            {nameOf(code)}
                        </Link>
                    </li>
                ))}
            </ul>
        </div>
    );
}
