import { defineConfig, devices } from '@playwright/test';

// The runs (docs/frontend.md, "Browser tests"):
// - `task web:browser`: the project chromium, everything but @motion;
// - `task web:browser:all`: tests tagged @basic in chromium, firefox and webkit;
// - CI: the project chromium, and @basic in firefox and webkit, in one run;
// - `task web:browser:motion`: the project motion, measurements that print and fail nothing.
export default defineConfig({
    testDir: 'e2e',
    outputDir: 'storage/browser/results',
    reporter: [['list'], ['html', { outputFolder: 'storage/browser/report', open: 'never' }]],
    // The container has two cores; a third browser would only wait for them.
    workers: 2,
    fullyParallel: true,
    retries: 0,
    forbidOnly: !!process.env.CI,
    // Speaks when a file grows slow, so that the run stays near five minutes.
    reportSlowTests: { max: 5, threshold: 60_000 },
    use: {
        baseURL: process.env.SITE ?? 'http://localhost:8001',
        screenshot: 'only-on-failure',
        // Tests that are not about motion do not wait for flights; the few that are turn it on again.
        reducedMotion: 'reduce',
    },
    projects: [
        { name: 'chromium', use: devices['Desktop Chrome'], grepInvert: /@motion/ },
        { name: 'firefox', use: devices['Desktop Firefox'], grep: /@basic/ },
        { name: 'webkit', use: devices['Desktop Safari'], grep: /@basic/ },
        {
            name: 'motion',
            use: { ...devices['Desktop Chrome'], reducedMotion: 'no-preference' },
            grep: /@motion/,
            // Alone, because frames measured beside another browser measure the other browser.
            workers: 1,
            fullyParallel: false,
        },
    ],
});
