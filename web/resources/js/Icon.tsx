/** The icons of Wikimedia are pieces of SVG. */
export default function Icon({ path }: { path: string }) {
    return <svg viewBox="0 0 20 20" aria-hidden="true" dangerouslySetInnerHTML={{ __html: path }} />;
}
