/** The package has no types of its own. */
declare module 'wikipedia-preview' {
    const preview: {
        init(options: { root?: Element; selector?: string; prefersColorScheme?: 'light' | 'dark' | 'detect' }): void;
    };
    export default preview;
}
