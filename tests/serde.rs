//! The `serde` feature, through JSON.

use avs13::AvsNumber;

#[test]
fn serializes_as_dotted_string() {
    let avs: AvsNumber = "7569217076985".parse().expect("valid number");
    let json = serde_json::to_string(&avs).expect("serializable");
    assert_eq!(json, r#""756.9217.0769.85""#);
}

#[test]
fn deserializes_both_string_forms() {
    let expected: AvsNumber = "7569217076985".parse().expect("valid number");
    for json in [r#""756.9217.0769.85""#, r#""7569217076985""#] {
        let avs: AvsNumber = serde_json::from_str(json).expect(json);
        assert_eq!(avs, expected);
    }
}

#[test]
fn rejects_invalid_values_without_quoting_them() {
    let error = serde_json::from_str::<AvsNumber>(r#""756.9217.0769.84""#)
        .expect_err("wrong check digit")
        .to_string();
    assert!(error.contains("invalid check digit"), "{error}");
    assert!(!error.contains("9217"), "{error}");

    assert!(serde_json::from_str::<AvsNumber>("7569217076985").is_err());
}
