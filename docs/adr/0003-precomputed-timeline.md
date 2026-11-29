# 0003: The slider never triggers computation

Status: accepted (2026-11-28)

## Context
Dragging the slider must stay at 60 fps. Likelihood and reconstruction take seconds.

## Decision
The pipeline computes everything once and produces a `Timeline`: calibrated node ages,
ancestral states with confidence, and mutation events sorted by time. `state_at(t)` and
`site_history(i)` are lookups only.

## Consequences
- Memory grows with nodes x sites; acceptable for single genes (about 50 x 1000).
- Changing model parameters means rerunning the pipeline, not adjusting the slider.
