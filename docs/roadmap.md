# 11-hour build roadmap

The starter is a runnable offline slice. These bounded items bring the project to the requested reviewable application scope.

1. **Rating engine variations — 3 hours.** Add read rollover, negative corrections, tiered rates, and period boundaries.
   - Acceptance: fixture cases cover a corrected usage lower and higher than the estimate, meter rollover, and a rate tier; each result matches an independently hand-calculated amount.
2. **Oracle API adapter — 3 hours.** Add read-only adapters for Bill Segment search/summary and Usage Transaction retrieval, with tenant configuration and pagination/error handling.
   - Acceptance: recorded synthetic responses map to the lab contract; missing optional fields remain unknown; HTTP errors and duplicate records produce explicit failures; adapter tests run offline.
3. **Browser review screen — 3 hours.** Present readings, estimate status, calculation, source IDs, and next-read uncertainty for an operator.
   - Acceptance: a reviewer can trace the R140 calculation from source values, distinguish Oracle properties from illustrative values, and reach all actions by keyboard.
4. **Domain validation and release checks — 2 hours.** Expand fixture validation and testable rounding and currency rules.
   - Acceptance: invalid rates, malformed amounts, and missing corrected reads fail with actionable messages; offline locked tests cover the new cases.

Total planned build work: 11 hours. This roadmap is separate from the working CLI case.
