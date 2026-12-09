# Case contract

## Scope

This starter reads one synthetic Bill Segment summary and one Usage Transaction projection. It calculates the reduction in the billed usage at a single flat ZAR rate. It reports an indicated credit only; it does not create or update Oracle records.

## Input and documented fields

The fixture CSVs flatten selected properties from the official Oracle Utilities response resources:

- bill_segment.csv: billSegmentId, isEstimate, and currentAmount are documented fields used by the Bill Segment and Bill Segment Summary resources.
- usage_transaction.csv: usageTransactionId, usageType, and usedOnBill are documented Usage Transaction properties.
- The CLI requires isEstimate=true and usedOnBill=D1YS for this scenario.

## Illustrative fields

Every field beginning with illustrative is a lab-only teaching value, not a claim about an Oracle field:

- illustrativeEstimatedKwh: 200
- illustrativeUnitRateRand: 2.00
- illustrativeCorrectedKwh: 130
- illustrativeNextOpeningRead: UNKNOWN

The rates and readings form a synthetic example. currentAmount is R400.00, equal to 200 x R2.00. The CLI calculates (200 - 130) x R2.00 = R140.00. It does not infer a read for the next period.

## Offline fixture shape

These are compact, flat CSV projections, not raw Oracle JSON response bodies. Column names retain the documented API spelling where applicable. The standard-library CSV reader accepts unquoted values only. No customer data or vendor tenant data is included.

## Acceptance contract

- Running cargo run --offline --locked reads the checked-in fixtures and prints expected/output.txt.
- Running cargo test --offline --locked exercises that same fixture-loading path and asserts the exact output.
- No API, database, or browser access occurs.
- Amounts are ZAR and shown to two decimal places.

## Offline adapter contract

Read the identified bill segment with GET `/rest/apis/customer/financials/billSegments/{billSegmentId}/summary` and the correction with GET `/rest/apis/meter/usage/usageTransactions/{usageTransactionId}`. Save both JSON objects with their source IDs. Preserve the bill’s estimate indicator, period and currency. The second object supplies usage evidence for the configured service agreement and period. Require that relationship and the usage unit to match before applying the local tariff fixture.

Use the existing CSV files as the expected normalised output. Add a fixture for a usage transaction with no confirmed opening read and one from another billing period. A missing detail record or a mismatch produces an exception with the two source IDs. It cannot become a zero reading or a calculated credit.

## Official references

- Bill Segment resources and operations: https://docs.oracle.com/en/industries/utilities/framework/264/restapi/api-financial-transactions-bill-segment.html
- Bill Segment Summary response fields: https://docs.oracle.com/en/industries/utilities/framework/264/restapi/op-rest-apis-customer-financials-billsegments-billsegmentid-summary-get.html
- Usage Transaction resource and operations: https://docs.oracle.com/en/industries/utilities/framework/264/restapi/api-usage-usage-transaction.html
- Usage Transaction response properties: https://docs.oracle.com/en/industries/utilities/framework/264/restapi/op-rest-apis-meter-usage-usagetransactions-usagetransactionid-get.html
