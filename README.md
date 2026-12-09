# Meter Billing Lab

A small offline Rust CLI that reconciles one estimated municipal bill segment with a corrected usage transaction. It demonstrates a R140.00 credit and preserves an unknown next opening read.

## Run

From this directory:

    cargo run --offline --locked
    cargo test --offline --locked

The CLI reads the checked-in files under fixtures/. It makes no network calls and uses only the Rust standard library. The fixture reader intentionally supports a small unquoted CSV subset.

## Case and contract

- Contract and field boundaries: docs/contract.md
- Build roadmap: docs/roadmap.md
- Fixtures: fixtures/bill_segment.csv and fixtures/usage_transaction.csv
- Exact output: expected/output.txt

The synthetic example has a 200 kWh estimate at R2.00/kWh, corrected to 130 kWh, for a R140.00 credit. The future opening read stays UNKNOWN.

## Official API references

- [Oracle Utilities Bill Segment REST endpoints](https://docs.oracle.com/en/industries/utilities/framework/264/restapi/api-financial-transactions-bill-segment.html)
- [Oracle Utilities Bill Segment Summary](https://docs.oracle.com/en/industries/utilities/framework/264/restapi/op-rest-apis-customer-financials-billsegments-billsegmentid-summary-get.html)
- [Oracle Utilities Usage Transaction REST endpoints](https://docs.oracle.com/en/industries/utilities/framework/264/restapi/api-usage-usage-transaction.html)
- [Oracle Utilities Get Usage Transaction](https://docs.oracle.com/en/industries/utilities/framework/264/restapi/op-rest-apis-meter-usage-usagetransactions-usagetransactionid-get.html)
