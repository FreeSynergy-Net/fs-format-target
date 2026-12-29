//! The target grammar: the four forms, round trips, every refusal and every bound, one row each.

use fs_core_command::{FrontendName, Param, ParamName, Target, WorkflowName};
use fs_core_value::ObjectId;
use fs_core_value::{CheckedName, CommandWord, KindName, ModuleName, ProgramName};
use fs_format_target::{Fault, parse, render};

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";

fn fault(text: &str) -> Fault {
    parse(text).expect_err(text).fault()
}

fn param(name: &str, value: &str) -> (ParamName, Param) {
    (
        ParamName::parse(name).unwrap(),
        Param::Text(value.to_owned()),
    )
}

fn ok_roundtrip(text: &str) {
    let (target, params) = parse(text).unwrap();
    assert_eq!(render(&target, &params).unwrap(), text);
}

#[test]
fn a_word() {
    let (target, params) = parse("fs:event.create").unwrap();
    assert_eq!(
        target,
        Target::Word {
            module: ModuleName::parse("event").unwrap(),
            word: CommandWord::parse("create").unwrap()
        }
    );
    assert_eq!(params, Vec::new());
}

#[test]
fn an_object() {
    let (target, _) = parse(&format!("fs:object/Task/{ID}")).unwrap();
    assert_eq!(
        target,
        Target::Object {
            kind: KindName::parse("Task").unwrap(),
            id: ID.parse::<ObjectId>().unwrap()
        }
    );
}

#[test]
fn a_program_without_and_with_a_frontend() {
    let name = ProgramName::parse("tasks").unwrap();
    assert_eq!(
        parse("fs:program/tasks").unwrap().0,
        Target::Program {
            name: name.clone(),
            frontend: None
        }
    );
    let (target, params) = parse("fs:program/tasks?frontend=board&a=1").unwrap();
    let frontend = Some(FrontendName::parse("board").unwrap());
    assert_eq!(target, Target::Program { name, frontend });
    assert_eq!(params, vec![param("a", "1")]);
}

#[test]
fn a_workflow_with_params() {
    let (target, params) = parse("fs:workflow/weekly-review?day=mon").unwrap();
    assert_eq!(
        target,
        Target::Workflow {
            name: WorkflowName::parse("weekly-review").unwrap()
        }
    );
    assert_eq!(params, vec![param("day", "mon")]);
}

#[test]
fn the_frontend_param_of_a_word_is_an_ordinary_param() {
    assert_eq!(
        parse("fs:event.create?frontend=x").unwrap().1,
        vec![param("frontend", "x")]
    );
}

#[test]
fn text_round_trips() {
    for text in [
        "fs:event.create",
        "fs:event.create?a=1&b=2",
        "fs:program/tasks",
        "fs:program/tasks?frontend=board",
        "fs:program/tasks?frontend=board&a=%C3%A4%26%3D%20",
        "fs:workflow/weekly-review?x=",
        &format!("fs:object/Task/{ID}?v=%F0%9F%98%80"),
    ] {
        ok_roundtrip(text);
    }
}

#[test]
fn values_round_trip_through_any_text() {
    let value = "tab\t \u{e4}\u{1f600} \u{0} a&b=c?d#e%f/g+h";
    let target = parse("fs:event.create").unwrap().0;
    let text = render(&target, &[param("v", value)]).unwrap();
    assert!(text.is_ascii());
    assert_eq!(parse(&text).unwrap().1, vec![param("v", value)]);
}

#[test]
fn one_value_has_one_text() {
    assert_eq!(fault("fs:a.b?v=%c3%A4"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=%2f"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=%41"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=%7E"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=%2D"), Fault::Encoding);
    assert_eq!(parse("fs:a.b?v=%2F").unwrap().1, vec![param("v", "/")]);
}

#[test]
fn render_writes_upper_case_hexadecimal() {
    let target = parse("fs:a.b").unwrap().0;
    let text = render(&target, &[param("v", "\u{e4}/ ~-._Az9")]).unwrap();
    assert_eq!(text, "fs:a.b?v=%C3%A4%2F%20~-._Az9");
    ok_roundtrip(&text);
}

#[test]
fn other_schemes_are_refused() {
    for text in [
        "https://example.org",
        "mailto:a@b.c",
        "FS:event.create",
        "event.create",
        "",
        "fs",
    ] {
        assert_eq!(fault(text), Fault::NotCommand, "{text}");
    }
}

#[test]
fn the_forms_are_exact() {
    for text in [
        "fs:",
        "fs:nodot",
        "fs:a.b.c",
        "fs:a/b.c",
        "fs:object/Task",
        "fs:object/Task/x/y",
        "fs:program",
        "fs:program/a/b",
        "fs:workflow",
        "fs:workflow/a/b",
        "fs:a.b#frag",
        "fs:a.b/",
    ] {
        assert!(
            matches!(fault(text), Fault::Form | Fault::Module | Fault::Word),
            "{text}"
        );
    }
}

#[test]
fn every_name_is_checked() {
    assert_eq!(fault("fs:Event.create"), Fault::Module);
    assert_eq!(fault("fs:event.Mine"), Fault::Word);
    assert_eq!(fault("fs:.create"), Fault::Module);
    assert_eq!(fault("fs:event."), Fault::Word);
    assert_eq!(fault(&format!("fs:object/1x/{ID}")), Fault::Kind);
    assert_eq!(fault("fs:program/Tasks"), Fault::Program);
    assert_eq!(fault("fs:program/fs-tasks"), Fault::Program);
    assert_eq!(fault("fs:program/tasks?frontend=Board"), Fault::Frontend);
    assert_eq!(fault("fs:program/tasks?frontend="), Fault::Frontend);
    assert_eq!(fault("fs:workflow/Weekly"), Fault::Workflow);
}

#[test]
fn the_object_id_is_a_lower_case_hyphenated_uuid_v7() {
    for id in [
        "01934F5E-7B3C-7A11-8C2D-123456789ABC",
        "01934f5e7b3c7a118c2d123456789abc",
        "urn:uuid:01934f5e-7b3c-7a11-8c2d-123456789abc",
        "01934f5e-7b3c-4a11-8c2d-123456789abc",
        "00000000-0000-0000-0000-000000000000",
        "",
    ] {
        assert_eq!(
            fault(&format!("fs:object/Task/{id}")),
            Fault::ObjectId,
            "{id}"
        );
    }
}

#[test]
fn a_standard_name_is_read_as_our_word() {
    let create = parse("fs:event.create").unwrap();
    for text in [
        "fs:event.createItem",
        "fs:event.CREATEITEM",
        "fs:event.createDocument",
    ] {
        assert_eq!(parse(text).unwrap(), create, "{text}");
    }
    // A name of the catalog folds its case (WebDAV `COPY`, `MOVE`, `Create`); a module's own word is kept as written and
    // an unknown capital word is still refused.
    assert_eq!(parse("fs:event.Create").unwrap(), create);
    assert!(parse("fs:event.mine").is_ok());
    assert_eq!(fault("fs:event.Mine"), Fault::Word);
}
