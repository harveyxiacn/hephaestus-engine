use super::*;
#[test]
fn binary32_matches_reference() {
    let mut rng = DeterministicRng::stream("conformance", "binary32", 9);
    for _ in 0..20000 {
        let a = DF32::from_bits(rng.next_u32());
        let b = DF32::from_bits(rng.next_u32());
        let (x, y) = (a.to_f32(), b.to_f32());
        for (op, actual, reference) in [
            ("+", a + b, x + y),
            ("-", a - b, x - y),
            ("*", a * b, x * y),
            ("/", a / b, x / y),
            ("sqrt", a.sqrt(), x.sqrt()),
        ] {
            assert_eq!(actual.0, DF32::from(reference).0, "{x} {op} {y}");
        }
    }
}
