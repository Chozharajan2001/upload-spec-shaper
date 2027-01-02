use proptest::prelude::*;
use upload_spec_shaper::parse::parse;

fn fragment() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("jpeg "),
        Just("100kb "),
        Just("200x230 "),
        Just("minimum "),
        Just("at least "),
        Just("300 dpi "),
        Just("xyz "),
        Just("999999999999 "),
        Just(":"),
        Just("x"),
        Just("width 200px "),
        Just("1.5mb "),
    ]
}

proptest! {
    #[test]
    fn parse_never_panics(parts in prop::collection::vec(fragment(), 0..24)) {
        let text = parts.concat();
        let _ = parse(&text);
    }

    #[test]
    fn ok_implies_valid(parts in prop::collection::vec(fragment(), 0..24)) {
        let text = parts.concat();
        if let Ok(spec) = parse(&text) {
            prop_assert!(spec.validate().is_ok());
        }
    }
}
