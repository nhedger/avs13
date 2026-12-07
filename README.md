# avs13

Parse, validate and format Swiss AVS numbers (AHV in German, also NAVS13 or AHVN13).

```rust
use avs13::{AvsNumber, ParseAvsError};

fn main() -> Result<(), ParseAvsError> {
    // Dotted and compact forms are both accepted.
    let avs: AvsNumber = "7569217076985".parse()?;

    assert_eq!(avs.to_string(), "756.9217.0769.85");
    assert_eq!(avs.compact().to_string(), "7569217076985");
    assert_eq!(u64::from(avs), 7569217076985);

    // Debug output is masked, to keep numbers out of logs.
    assert_eq!(format!("{avs:?}"), "AvsNumber(756.****.****.85)");

    // Errors say what is wrong.
    let typo = "756.9217.0769.84".parse::<AvsNumber>();
    assert_eq!(typo, Err(ParseAvsError::InvalidChecksum));
    Ok(())
}
```

- An `AvsNumber` is always well-formed, and takes four bytes.
- The crate is `no_std`, never allocates, and has no required dependencies.
- The `serde` feature reads either string form and writes the dotted one.

## Limits

- A well-formed number was not necessarily issued. Only an official register can confirm that.
- The 11-digit format replaced in 2008 is not supported. Input laid out like `123.45.678.901`
  returns `ParseAvsError::LegacyFormat`, so you can ask for the current number.
- Parsing is strict. Trim whitespace from user input first.

## License

Licensed under either the [Apache License 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT),
at your option.
