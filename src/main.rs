use std::collections::HashMap;
use std::fs;
use std::path::Path;

type Row = HashMap<String, String>;

fn parse_csv(input: &str) -> Result<Vec<Row>, String> {
    let mut lines = input.lines().filter(|line| !line.trim().is_empty());
    let headers: Vec<&str> = lines
        .next()
        .ok_or_else(|| "fixture has no header".to_string())?
        .split(',')
        .collect();
    if headers.iter().any(|header| header.trim().is_empty()) {
        return Err("fixture has an empty column name".to_string());
    }

    let mut rows = Vec::new();
    for (line_number, line) in lines.enumerate() {
        let values: Vec<&str> = line.split(',').collect();
        if values.len() != headers.len() {
            return Err(format!(
                "fixture row {} has {} values; expected {}",
                line_number + 2,
                values.len(),
                headers.len()
            ));
        }
        let row = headers
            .iter()
            .zip(values.iter())
            .map(|(header, value)| (header.trim().to_string(), value.trim().to_string()))
            .collect();
        rows.push(row);
    }
    if rows.is_empty() {
        return Err("fixture has no data rows".to_string());
    }
    Ok(rows)
}

fn load_fixture(name: &str) -> Result<Vec<Row>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    parse_csv(&contents)
}

fn one_row<'a>(name: &str, rows: &'a [Row]) -> Result<&'a Row, String> {
    if rows.len() != 1 {
        return Err(format!("{name} must contain exactly one data row"));
    }
    Ok(&rows[0])
}

fn field<'a>(row: &'a Row, name: &str) -> Result<&'a str, String> {
    row.get(name)
        .map(String::as_str)
        .ok_or_else(|| format!("missing fixture field {name}"))
}

fn integer(row: &Row, name: &str) -> Result<i64, String> {
    field(row, name)?
        .parse::<i64>()
        .map_err(|error| format!("invalid integer in {name}: {error}"))
}

fn money_cents(row: &Row, name: &str) -> Result<i64, String> {
    let raw = field(row, name)?;
    let (whole, fraction) = raw
        .split_once('.')
        .ok_or_else(|| format!("{name} must have two decimal places"))?;
    if fraction.len() != 2 {
        return Err(format!("{name} must have two decimal places"));
    }
    let whole = whole
        .parse::<i64>()
        .map_err(|error| format!("invalid amount in {name}: {error}"))?;
    let fraction = fraction
        .parse::<i64>()
        .map_err(|error| format!("invalid cents in {name}: {error}"))?;
    whole
        .checked_mul(100)
        .and_then(|value| value.checked_add(fraction))
        .ok_or_else(|| format!("amount out of range in {name}"))
}

fn format_rand(cents: i64) -> String {
    if cents < 0 {
        let positive = cents.abs();
        format!("-R{}.{:02}", positive / 100, positive % 100)
    } else {
        format!("R{}.{:02}", cents / 100, cents % 100)
    }
}

fn run() -> Result<String, String> {
    let bill = load_fixture("bill_segment.csv")?;
    let usage = load_fixture("usage_transaction.csv")?;
    let bill = one_row("bill_segment.csv", &bill)?;
    let usage = one_row("usage_transaction.csv", &usage)?;

    if field(bill, "isEstimate")? != "true" {
        return Err("the starter case expects an estimated bill segment".to_string());
    }
    if field(usage, "usedOnBill")? != "D1YS" {
        return Err("the corrected usage transaction must be marked used on the bill".to_string());
    }

    let estimated_kwh = integer(bill, "illustrativeEstimatedKwh")?;
    let corrected_kwh = integer(usage, "illustrativeCorrectedKwh")?;
    let rate_cents = money_cents(bill, "illustrativeUnitRateRand")?;
    let amount_cents = money_cents(bill, "currentAmount")?;
    let expected_amount = estimated_kwh
        .checked_mul(rate_cents)
        .ok_or_else(|| "estimated charge is out of range".to_string())?;
    if expected_amount != amount_cents {
        return Err("currentAmount does not match the fixture estimate and rate".to_string());
    }
    let credited_kwh = estimated_kwh
        .checked_sub(corrected_kwh)
        .filter(|value| *value >= 0)
        .ok_or_else(|| "starter case expects corrected use not above estimated use".to_string())?;
    let credit_cents = credited_kwh
        .checked_mul(rate_cents)
        .ok_or_else(|| "credit is out of range".to_string())?;

    Ok(format!(
        "BillSegment {} (estimated): {} kWh x {} = {}\n\
         UsageTransaction {} is marked used on bill ({}); corrected use is {} kWh.\n\
         Credit indicated: {} ({} kWh x {}).\n\
         Next period opening read: {} (not inferred).\n",
        field(bill, "billSegmentId")?,
        estimated_kwh,
        format_rand(rate_cents),
        format_rand(amount_cents),
        field(usage, "usageTransactionId")?,
        field(usage, "usedOnBill")?,
        corrected_kwh,
        format_rand(credit_cents),
        credited_kwh,
        format_rand(rate_cents),
        field(usage, "illustrativeNextOpeningRead")?,
    ))
}

fn main() {
    match run() {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_case_matches_expected_output() {
        assert_eq!(run().unwrap(), include_str!("../expected/output.txt"));
    }
}
