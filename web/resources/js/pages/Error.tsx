import Name from '../Name';
import { explain } from '../errors';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

/** Every error a page can end with. Plain links, so that they work even when the scripts of the site do not. */
export default function ErrorPage({ error }: Props) {
    const { title, text, again } = explain(error.status);
    return (
        <div className="stage error">
            <header>
                <p className="name">
                    <a href="/">
                        <Name />
                    </a>
                </p>
            </header>
            <main>
                <p className="status">{error.status}</p>
                <h1>{title}</h1>
                <p>{text}</p>
                <p className="ways">
                    {again && <a href="">Try again</a>}
                    <a href="/">Go to the newest month</a>
                </p>
            </main>
            <footer />
        </div>
    );
}
