# THP-TCP Session 0001

Status: generated session artifact

Source: `tests/interop/session_0001.json`

Purpose: demonstrate a strict THP-TCP core, flexible translation AI boundary, bounded admission, LIVE compact state, and confirmation view.

---

## Session Path

| seq | token | state transition | purpose |
|---:|---|---|---|
| 1 | `READ_THIS` | `UNKNOWN -> READ_SENT` | unknown peer receives references and hashes |
| 2 | `DICT_ACK` | `READ_SENT -> BASELINE_ACKED` | peer proves baseline |
| 3 | `SYNC_DELTA` | `BASELINE_ACKED -> SYNC_REQUIRED` | stale baseline receives delta |
| 4 | `DICT_ACK` | `SYNC_REQUIRED -> SYNC_ACKED` | peer proves synced dictionary |
| 5 | `LIVE_STATE_DELTA` | `SYNC_ACKED -> LIVE` | active speakers exchange compact semantic state |
| 6 | `CONFIRMATION_VIEW` | `LIVE -> SESSION_CONFIRMED` | translation AI reports what was exchanged |

---

## LIVE Payload

The LIVE event carries only explicit state fields:

- `state_id`
- `delta_seq`
- `intent`
- `confidence`
- `urgency`
- `risk`
- `affect`
- `contradiction_pressure`
- `novelty`
- `trust_delta`

Prototype estimate: 19 bytes for the current compact `LIVE_STATE_DELTA` frame.

---

## Confirmation View

This view is not censorship. It does not modify protocol state.

It confirms:

- goal pursued
- assumptions used
- evidence referenced
- uncertainty remaining
- decision points
- repair paths
- final result
- audit trace

Audit reference: `tests/interop/session_0001.json`
