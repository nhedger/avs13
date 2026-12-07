//! Parsing, conversion and formatting through the public API.

use avs13::{AvsNumber, ParseAvsError};

/// Compact and dotted forms, including zero-padded groups and a zero check digit.
const VALID: [(&str, &str); 4] = [
    ("7569217076985", "756.9217.0769.85"),
    ("7561234567897", "756.1234.5678.97"),
    ("7560000000019", "756.0000.0000.19"),
    ("7560000000040", "756.0000.0000.40"),
];

fn parse(s: &str) -> Result<AvsNumber, ParseAvsError> {
    s.parse()
}

#[test]
fn round_trips_every_representation() {
    for (compact, dotted) in VALID {
        let avs = parse(compact).expect(compact);
        assert_eq!(parse(dotted), Ok(avs), "input {dotted}");
        assert_eq!(AvsNumber::try_from(dotted), Ok(avs), "input {dotted}");
        assert_eq!(avs.to_string(), dotted);
        assert_eq!(avs.compact().to_string(), compact);

        let integer: u64 = compact.parse().expect(compact);
        assert_eq!(AvsNumber::try_from(integer), Ok(avs), "input {integer}");
        assert_eq!(u64::from(avs), integer);
    }
}

#[test]
fn rejects_malformed_strings() {
    use ParseAvsError::*;

    let cases = [
        ("", InvalidLength),
        ("...", InvalidLength),
        ("756921707698", InvalidLength),
        ("75692170769855", InvalidLength),
        ("99999999999999999999999999999999", InvalidLength),
        ("756 9217 0769 85", InvalidCharacter),
        (" 7569217076985", InvalidCharacter),
        ("756.9217.0769.8x", InvalidCharacter),
        ("756921707698５", InvalidCharacter),
        ("75.69217.0769.85", InvalidGrouping),
        ("756.921707.6985", InvalidGrouping),
        ("756.9217.0769.85.", InvalidGrouping),
        ("7579217076985", InvalidPrefix),
        ("0569217076985", InvalidPrefix),
        ("756.9217.0769.84", InvalidChecksum),
        ("123.45.678.901", LegacyFormat),
        ("12345678901", InvalidLength),
    ];
    for (input, error) in cases {
        assert_eq!(parse(input), Err(error), "input {input:?}");
    }
}

#[test]
fn rejects_malformed_integers() {
    use ParseAvsError::*;

    let cases = [
        (0, InvalidLength),
        (999_999_999_999, InvalidLength),
        (10_000_000_000_000, InvalidLength),
        (u64::MAX, InvalidLength),
        (7579217076985, InvalidPrefix),
        (7569217076984, InvalidChecksum),
    ];
    for (input, error) in cases {
        assert_eq!(AvsNumber::try_from(input), Err(error), "input {input}");
    }
}

#[test]
fn detects_every_single_digit_typo() {
    for (compact, _) in VALID {
        for position in 0..compact.len() {
            for digit in '0'..='9' {
                let mut typo = compact.to_owned();
                typo.replace_range(position..=position, &digit.to_string());
                assert_eq!(parse(&typo).is_ok(), typo == compact, "input {typo}");
            }
        }
    }
}

#[test]
fn debug_masks_the_number() {
    let avs = parse("7569217076985").expect("valid number");
    assert_eq!(format!("{avs:?}"), "AvsNumber(756.****.****.85)");
    assert_eq!(
        format!("{:?}", avs.compact()),
        "Compact(AvsNumber(756.****.****.85))"
    );
}

#[test]
fn orders_numerically() {
    let mut numbers = VALID.map(|(compact, _)| parse(compact).expect(compact));
    numbers.sort();
    assert!(numbers.map(u64::from).is_sorted());
}
