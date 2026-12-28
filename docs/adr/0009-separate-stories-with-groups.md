# 0009. Separate stories, with groups above them

- Status: accepted
- Date: 2026-12-19

## Context

Several stories can be about one topic.

## Decision

Stories stay separate. Related ones are joined in a group above them, when timing, clicks and text links all agree.

## Options considered

- **Merging stories through a shared article:** transitive chains join unrelated topics. It produced one story of 967 articles.
- **Wikipedia categories as a signal of the topic:** weak for events.

## Consequences

The website can show related stories next to each other without mixing them. The rules and thresholds are in [data.md](../data.md), step 3.

A check stops a month whose largest story has more than 250 articles, because that means stories glued together by a fault. The limit was 150 until five real events in 107 months were larger.
