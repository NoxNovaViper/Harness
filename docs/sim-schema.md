# SIM schema and loop (from the owner's reference, 2026-11-27)

Source: the AlphaSignal report on the Google Cloud AI / Google DeepMind / Penn State paper "Self-Improvement Memory" (owner attached it with the loop diagram `sim-loop-diagram.png`). This is a secondary report; the paper itself has not been read in full. The report says no code or models were released.

## The loop (see diagram)
1. **Evaluator** runs the frozen policy model *M* in the current harness *H_t* on **Evolve-set** tasks and produces feedback *F_t* and a **History** *D_t* (code, logs, diffs).
2. **Proposer** reads code, history and the **SIM**, and proposes *k* candidate edits.
3. **Selector** screens candidates, verifies and selects one, reading the SIM too.
4. The selected edit and its outcome are written to the SIM. The retained harness *H_t+1* becomes the next round's start. If no edit is selected, *H_t* is kept.
5. A separate **held-out** split is never shown to the optimizer.

The task-solving agent does **not** receive the SIM. Only the Proposer and Selector do.

## What a SIM record holds
SIM is organised by **root-cause hypotheses**. Each root cause holds the accepted attempts against it:
```json
{
  "id": "P1",
  "name": "<root-cause hypothesis, e.g. 'agent declares success before verifying'>",
  "attempts": [
    {
      "round": 3,
      "accepted": true,
      "domain": "<work type, e.g. coding>",
      "change": "<the edit, in one sentence>",
      "predicted": ["<task ids the edit should fix>"],
      "fixed": ["<task ids it actually fixed>"],
      "missed": ["<predicted but not fixed>"],
      "passed": 0,
      "total": 0
    }
  ]
}
```
Also recorded per attempt: the model, the benchmark and the round (provenance).

## Rules taken from the report
- The Proposer decides whether a new failure matches an existing root cause, or creates a new one. There is **no separate similarity model**.
- Entries with identical root-cause text are merged; every attempt is kept.
- Only **accepted** edits are logged. Rejected candidates are omitted.
- Edits that missed their predicted targets stay in the record as evidence.
- On a model or benchmark change, the **full** record goes into the Proposer's and Selector's prompts, with no retrieval or truncation.
- Naming root causes alone (without predictions and outcomes) gave inconsistent results, so keep the full record.

## What the report does not tell us (open for SmartAi)
- Token use and runtime were not measured; a coding round took about four hours. Free-tier quota is far smaller (OQ-11, OQ-24).
- The reference runs used 10 rounds, 5 candidates per round and 5 executions per task.
- How much failed history can be absorbed before the prompt becomes noisy is untested.
- Most comparisons are single runs. The replicated coding study (10 pairs) gave +2.36 points on average, SIM winning 9 of 10.
- A harness evolved on one model can score below the untouched seed on another, and carrying SIM forward slightly trailed fresh tuning on one model. So adoption must be checked against the seed (BR-15).
