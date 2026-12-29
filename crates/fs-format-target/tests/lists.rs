//! The list syntax of the target text: `name.item=value` once per item, in order; one empty marker is the empty list.
//!
//! Pattern: Conformance rows (the surfaces-list rows of the format side).

use fs_core_command::{LIMITS, Param, ParamList, ParamName};
use fs_format_target::{Fault, parse, render};

fn list(items: &[&str]) -> Param {
    Param::List(ParamList::new(items.iter().map(|i| (*i).to_owned()).collect()).unwrap())
}

fn name(text: &str) -> ParamName {
    ParamName::parse(text).unwrap()
}

fn fault(text: &str) -> Fault {
    parse(text).expect_err(text).fault()
}

#[test]
fn a_list_is_read_in_the_order_written_and_written_back_the_same() {
    let text = "fs:tasks.sync?programs.item=a&programs.item=b&since=3";
    let (_, params) = parse(text).unwrap();
    assert_eq!(
        params,
        vec![
            (name("programs"), list(&["a", "b"])),
            (name("since"), Param::Text("3".to_owned())),
        ]
    );
    let (target, params) = parse(text).unwrap();
    assert_eq!(render(&target, &params).unwrap(), text);
}

#[test]
fn the_same_items_in_two_orders_are_two_values() {
    let (_, one) = parse("fs:tasks.sync?p.item=a&p.item=b").unwrap();
    let (_, two) = parse("fs:tasks.sync?p.item=b&p.item=a").unwrap();
    assert_ne!(one, two);
}

#[test]
fn one_empty_marker_is_the_empty_list_and_differs_from_no_parameter() {
    let (target, params) = parse("fs:tasks.sync?programs.item=").unwrap();
    assert_eq!(params, vec![(name("programs"), list(&[]))]);
    assert_eq!(
        render(&target, &params).unwrap(),
        "fs:tasks.sync?programs.item="
    );
    assert_ne!(params, parse("fs:tasks.sync").unwrap().1);
}

#[test]
fn an_empty_item_is_refused_next_to_items_and_never_a_one_item_list() {
    assert_eq!(
        fault("fs:tasks.sync?p.item=a&p.item="),
        Fault::ListItemEmpty
    );
    assert_eq!(
        fault("fs:tasks.sync?p.item=&p.item=a"),
        Fault::ListItemEmpty
    );
    assert_eq!(fault("fs:tasks.sync?p.item=&p.item="), Fault::ListItemEmpty);
}

#[test]
fn a_name_given_as_a_text_and_as_a_list_is_refused_either_way_round() {
    assert_eq!(fault("fs:tasks.sync?p=1&p.item=a"), Fault::ParamKindMixed);
    assert_eq!(fault("fs:tasks.sync?p.item=a&p=1"), Fault::ParamKindMixed);
}

#[test]
fn a_plain_name_twice_is_still_a_duplicate_and_a_bad_base_is_a_bad_name() {
    assert_eq!(fault("fs:tasks.sync?p=1&p=2"), Fault::DuplicateParam);
    assert_eq!(fault("fs:tasks.sync?P.item=a"), Fault::ParamName);
    assert_eq!(fault("fs:tasks.sync?.item=a"), Fault::ParamName);
}

#[test]
fn an_item_is_percent_encoded_like_a_text() {
    let (target, params) = parse("fs:tasks.sync?p.item=a%26b&p.item=%20c").unwrap();
    assert_eq!(params, vec![(name("p"), list(&["a&b", " c"]))]);
    assert_eq!(
        render(&target, &params).unwrap(),
        "fs:tasks.sync?p.item=a%26b&p.item=%20c"
    );
}

#[test]
fn a_list_over_a_limit_is_refused_and_never_cut() {
    // The text bound (2 KiB) is reached before the count or total bound of the command: that is the named code of the text.
    let many = (0..=LIMITS.list_items)
        .map(|n| format!("p.item={}", n % 10))
        .collect::<Vec<_>>()
        .join("&");
    assert_eq!(fault(&format!("fs:tasks.sync?{many}")), Fault::TooLong);
    // One item over its own bound fits the text and is refused with the command's word.
    let long = "x".repeat(LIMITS.item_bytes + 1);
    assert_eq!(
        fault(&format!("fs:tasks.sync?p.item={long}")),
        Fault::ListItemTooLong
    );
    let fits = "x".repeat(LIMITS.item_bytes);
    assert!(parse(&format!("fs:tasks.sync?p.item={fits}")).is_ok());
}

#[test]
fn a_list_that_fits_the_command_but_not_the_text_is_refused_when_written() {
    let items: Vec<String> = (0..40).map(|_| "y".repeat(LIMITS.item_bytes)).collect();
    let params = vec![(name("p"), Param::List(ParamList::new(items).unwrap()))];
    let (target, _) = parse("fs:tasks.sync").unwrap();
    assert_eq!(
        render(&target, &params).unwrap_err().fault(),
        Fault::TooLong
    );
}
