# 0019. Browser tests cover what a visitor does

- Status: accepted
- Date: 2026-12-21

## Context

The suite took 25 minutes. It had fixed waits and assertions of looks, and its test of smoothness failed by noise while it missed real faults.

## Decision

- In Chromium, in about five minutes: the basic paths, fitting on six screens with pictures, accessibility, previews and the pages without scripts.
- Firefox and WebKit run only the basic paths, in CI and with `task web:browser:all` before a deployment.
- Smoothness, drift and the film are measurements on request, never a gate.
- No test asserts a colour, a font or a CSS property, and none waits a fixed time.

## Options considered

- **The whole suite in three browsers, only faster:** keeps the tests that are faults in themselves.
- **Only the basic paths:** would drop fitting with real fonts and accessibility, which only a browser can check.

## Consequences

A fault that shows in one engine only is found minutes later, in CI. The rules for writing a test are in [frontend.md](../frontend.md), "Browser tests".
