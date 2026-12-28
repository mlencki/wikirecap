# 0012. Laravel Rust with Inertia and React for the website

- Status: accepted
- Date: 2026-12-20, after a trial

## Context

The website needs pages, a backend for months, a scheduler and e-mail.

## Decision

[Laravel Rust](https://laravel.com/rust) with Inertia and React. It has the conventions of Laravel, shares types with the pipeline, and has a scheduler, long-running workflows and e-mail.

## Options considered

- **Laravel in PHP, or a backend in TypeScript:** mature, but a second language beside the pipeline, without its types.
- **Vue, Svelte or Solid instead of React:** would save download size, not frames. All our JavaScript takes 3–5% of the time while views change; drawing by the browser takes most of the rest.

## Consequences

The framework is in beta, so its version is exact and updated only on purpose.

## Links

[Inertia's adapters](https://inertiajs.com/docs/v3/getting-started), [comparison of frameworks](https://github.com/krausest/js-framework-benchmark).
