# Sources

Read at **abstract or summary level only** on 2026-11-27. Read the full papers before relying on details (OQ-22).

## Self-Improvement Memory (the owner's "SIM")
- Self-Improvement Memory Enables Continual Recursive Self-Improvement (Google Cloud AI, Google DeepMind, Google Cloud AI Research, Penn State). arXiv 2611.18856.
  - https://huggingface.co/papers/2611.18856
  - https://www.alphaxiv.org/abs/2611.18856

## Related harness-RSI work (background, not adopted)
- RRSI: Regularized Recursive Self-Improvement of Agent Harnesses, arXiv 2609.24972 (idea used: constrain proposals so edits generalise, motivating the Held-out Set).
- Recursive Harness Self-Improvement (RHI), arXiv 2607.15524.
- Auto Harness (Google DeepMind), ICLR 2026 RSI workshop submission: https://openreview.net/pdf?id=g9rEYVNn5T

## Why SIMA 2 and Genie are excluded
- SIMA 2 (Google DeepMind, 2025-11-13): an embodied agent for 3D virtual worlds, limited research preview: https://deepmind.google/blog/sima-2-an-agent-that-plays-reasons-and-learns-with-you-in-virtual-3d-worlds/
- Project Genie: rolling out to Google AI Ultra subscribers; not an API a harness can plug in with a key.

## Read in round 6 (2026-11-27)
- alphaXiv overview page for arXiv 2611.18856, read as a detailed summary. It describes the Evaluator / Proposer / Selector loop, Evolve-only feedback to the optimizer, SIM record contents (modification, rationale, predicted and observed outcomes, provenance), the four experimental domains, and the reported gains (about +2.4 points on average in a ten-run coding study; single runs elsewhere; a transferred harness can start below the seed on another model). The full PDF has not been read: https://www.alphaxiv.org/abs/2611.18856

## Harness-engineering practice (secondary sources, for the shortlist)
Curated lists, blog posts and gists on long-running agent runtimes, context engineering, sandboxes and checkpoints, retrieved 2026-11-27. See `docs/shortlist.md`. These are practice reports, not controlled studies.

## Read in round 9 (2026-11-27)
- Owner-supplied AlphaSignal report (13 Nov 2026) on the Google Cloud AI / Google DeepMind / Penn State SIM paper, plus the loop diagram (`docs/sim-loop-diagram.png`) and a search-engine summary. Primary source for `docs/sim-schema.md`. Notes: no code or models released; most comparisons are single runs; the replicated coding study shows +2.36 points on average (9 of 10 pairs); a round took about four hours. The paper itself is still unread.
