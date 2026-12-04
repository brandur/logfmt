extern crate logfmt;

fn pair(key: &str, val: Option<&str>) -> logfmt::Pair {
    match val {
        Some(v) => logfmt::Pair {
            key: key.to_string(),
            val: Some(v.to_string()),
        },
        None => logfmt::Pair {
            key: key.to_string(),
            val: None,
        },
    }
}

#[test]
fn it_parses() {
    assert_eq!(
        vec![
            pair("a", Some("1")),
            pair("b", Some("bar")),
            pair("ƒ", Some("2h3s")),
            pair("r", Some("esc\t")),
            pair("d", None),
            pair("x", Some("sf"))
        ],
        logfmt::parse("a=1 b=\"bar\" ƒ=2h3s r=\"esc\t\" d x=sf")
    );

    assert_eq!(vec![pair("x", Some(""))], logfmt::parse("x= "));

    assert_eq!(vec![pair("y", Some(""))], logfmt::parse("y="));

    assert_eq!(vec![pair("y", None)], logfmt::parse("y"));

    assert_eq!(vec![pair("y", None)], logfmt::parse("y"));

    assert_eq!(vec![pair("y", Some("f"))], logfmt::parse("y=f"));

    assert_eq!(vec![pair("y", Some("f"))], logfmt::parse("y=\"f\""));

    assert_eq!(
        vec![pair("y", Some("f(\"x\")"))],
        logfmt::parse("y=\"f(\\\"x\\\")")
    );

    assert_eq!(
        vec![pair("y", Some(r#"a\\b\\c\\d"#))],
        logfmt::parse(r#"y=a\\b"\\\\c"\\d"#)
    );

    // unknown escapes just get written to value
    assert_eq!(vec![pair("y", Some("\\x"))], logfmt::parse("y=\\x"));

    // this is considered garbage and produces nothing
    let input: Vec<logfmt::Pair> = vec![];
    assert_eq!(input, logfmt::parse("=y"));
}
