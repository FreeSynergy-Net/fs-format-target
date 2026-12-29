//! The target grammar: the query, the encoding, the bounds and the writer, one row per refusal.

use fs_core_command::{FormatName, Param, ParamName, RefusalCode, Target};
use fs_format_target::{Fault, parse, render};

fn fault(text: &str) -> Fault {
    parse(text).expect_err(text).fault()
}

fn param(name: &str, value: &str) -> (ParamName, Param) {
    (
        ParamName::parse(name).unwrap(),
        Param::Text(value.to_owned()),
    )
}

#[test]
fn the_query_is_exact() {
    assert_eq!(fault("fs:a.b?"), Fault::EmptyQuery);
    assert_eq!(fault("fs:a.b?x"), Fault::QueryPart);
    assert_eq!(fault("fs:a.b?=1"), Fault::QueryPart);
    assert_eq!(fault("fs:a.b?x=1&"), Fault::QueryPart);
    assert_eq!(fault("fs:a.b?&x=1"), Fault::QueryPart);
    assert_eq!(fault("fs:a.b?X=1"), Fault::ParamName);
    assert_eq!(fault("fs:a.b?x=1&x=2"), Fault::DuplicateParam);
    assert_eq!(
        fault("fs:program/p?frontend=a&frontend=b"),
        Fault::DuplicateParam
    );
}

#[test]
fn the_encoding_is_exact() {
    assert_eq!(fault("fs:a.b?v=%"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=%4"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=%zz"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=a b"), Fault::RawCharacter);
    assert_eq!(fault("fs:a.b?v=\u{e4}"), Fault::RawCharacter);
    assert_eq!(fault("fs:a.b?v=a=b"), Fault::RawCharacter);
    assert_eq!(fault("fs:a.b?v=%FF"), Fault::NotText);
    assert_eq!(fault("fs:a.b?v=%C3"), Fault::NotText);
}

fn with_params(count: usize) -> String {
    let query: Vec<String> = (0..count).map(|i| format!("p{i:02}x=v")).collect();
    format!("fs:a.b?{}", query.join("&"))
}

#[test]
fn thirty_two_params_pass_and_thirty_three_are_refused() {
    assert_eq!(parse(&with_params(32)).unwrap().1.len(), 32);
    assert_eq!(fault(&with_params(33)), Fault::TooManyParams);
}

#[test]
fn a_value_of_1024_bytes_passes_and_1025_is_refused() {
    assert!(parse(&format!("fs:a.b?v={}", "a".repeat(1024))).is_ok());
    assert_eq!(
        fault(&format!("fs:a.b?v={}", "a".repeat(1025))),
        Fault::ValueTooLong
    );
}

#[test]
fn the_text_of_2048_bytes_passes_and_2049_is_refused() {
    let at = |len: usize| {
        let fixed = format!("fs:a.b?x={}&y={}&z=", "a".repeat(1000), "a".repeat(1000));
        format!("{fixed}{}", "a".repeat(len - fixed.len()))
    };
    assert_eq!(at(2048).len(), 2048);
    assert!(parse(&at(2048)).is_ok());
    assert_eq!(fault(&at(2049)), Fault::TooLong);
}

#[test]
fn render_refuses_what_it_cannot_read_back() {
    let program = parse("fs:program/tasks").unwrap().0;
    let word = parse("fs:a.b").unwrap().0;
    let refused = |target: &Target, params: &[(ParamName, Param)]| {
        render(target, params).unwrap_err().fault()
    };
    assert_eq!(
        refused(&program, &[param("frontend", "x")]),
        Fault::ReservedParam
    );
    assert_eq!(
        refused(&word, &[param("a", "1"), param("a", "2")]),
        Fault::DuplicateParam
    );
    let many: Vec<_> = (0..33).map(|i| param(&format!("p{i:02}x"), "v")).collect();
    assert_eq!(refused(&word, &many), Fault::TooManyParams);
    assert_eq!(
        refused(&word, &[param("a", &"x".repeat(1025))]),
        Fault::ValueTooLong
    );
    let big: Vec<_> = (0..3)
        .map(|i| param(&format!("p{i}"), &"%".repeat(1000)))
        .collect();
    assert_eq!(refused(&word, &big), Fault::TooLong);
}

#[test]
fn a_program_with_a_frontend_counts_it_among_the_32() {
    let target = parse("fs:program/tasks?frontend=board").unwrap().0;
    let params: Vec<_> = (0..32).map(|i| param(&format!("p{i:02}x"), "v")).collect();
    assert_eq!(
        render(&target, &params).unwrap_err().fault(),
        Fault::TooManyParams
    );
}

#[test]
fn a_refusal_is_format_syntax_with_the_place() {
    let error = parse("fs:a.b?x=1&x=2").unwrap_err();
    assert_eq!(error.param(), Some("x"));
    let refusal = error.refusal(&FormatName::parse("markdown").unwrap());
    assert_eq!(refusal.code.as_text(), "markdown-syntax");
    assert!(matches!(refusal.code, RefusalCode::FormatSyntax(_)));
    assert_eq!(
        refusal.detail.as_deref(),
        Some("parameter given twice (parameter `x`)")
    );
}

#[test]
fn a_long_parameter_name_is_cut_in_the_message() {
    let error = parse(&format!("fs:a.b?{}", "X".repeat(500))).unwrap_err();
    assert!(error.param().unwrap().len() <= 64);
}
