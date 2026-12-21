# THP-TCP Session 0002: Domain Span

Status: generated session artifact

Source: `tests/interop/session_0002_domain_span.json`

Purpose: show that the same THP-TCP User Bridge can handle low-structure observation and high-structure time-series analysis without changing the user contract.

---

## Low-Structure Observation

Domain: informal multi-speaker local observation.

Bridge state:

- `domain_class = local_social_observation`
- `source_profile = informal_multi_speaker`
- `uncertainty_model = high_context_high_noise`
- `evidence_policy = preserve_source_strength`
- `risk_policy = no_unqualified_prediction`

LIVE traffic does not carry the raw exchange. It carries state deltas:

- classify observation strength
- request source/time separation
- preserve contradiction points
- request next evidence

---

## High-Structure Analysis

Domain: financial market analysis template.

Bridge state:

- `domain_class = financial_market_analysis`
- `source_profile = structured_time_series`
- `uncertainty_model = probabilistic_scenario`
- `evidence_policy = explicit supplied data only`
- `risk_policy = no false certainty`

LIVE traffic carries:

- initial hypothesis frame
- evidence update
- repair or hold state
- audit reference

---

## Confirmation

The user receives a confirmation view, not THP-TCP frames.

The confirmation view reports goals, assumptions, evidence, uncertainty, decisions, repair paths, final result, and audit references.
