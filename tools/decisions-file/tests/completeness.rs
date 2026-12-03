//! Completeness sweep of acceptance criterion 2: every required path of the schema is
//! removed from the full valid file V2, and every value is replaced with null, an empty
//! string or a whitespace-only string, one at a time. The paths come from the schema as data
//! (`decisions_file::schema`), which a separate test keeps consistent with `schema-v1.md`.

use decisions_file::schema::{self, Field, Kind};
use decisions_file::{ErrorId, Node, Value, check, parse};

const V2: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/valid/v2-full.yaml"
);

#[derive(Clone, Copy)]
enum Step {
    Key(&'static str),
    Index(usize),
}

/// A place in V2 that holds a value.
struct Place {
    steps: Vec<Step>,
    /// A schema field that must be present, as opposed to a list item or a conditional field.
    required_field: bool,
    /// The value must be a non-empty string.
    text: bool,
}

fn render(steps: &[Step]) -> String {
    let mut path = String::new();
    for step in steps {
        match step {
            Step::Key(key) if path.is_empty() => path.push_str(key),
            Step::Key(key) => path = format!("{path}.{key}"),
            Step::Index(index) => path = format!("{path}[{index}]"),
        }
    }
    path
}

fn child<'a>(node: &'a Node, key: &str) -> Option<&'a Node> {
    match &node.value {
        Value::Map(entries) => entries.iter().find(|(k, _)| k.text == key).map(|(_, v)| v),
        _ => None,
    }
}

fn items(node: &Node) -> &[Node] {
    match &node.value {
        Value::Seq(items) => items,
        _ => panic!("expected a list in V2"),
    }
}

/// Walks the schema over V2 and lists every place that holds a value.
fn places(node: &Node, fields: &'static [Field], prefix: &[Step], out: &mut Vec<Place>) {
    for field in fields {
        if matches!(field.kind, Kind::Version) {
            continue; // covered by the version fixtures
        }
        let steps = [prefix, &[Step::Key(field.key)]].concat();
        let Some(value) = child(node, field.key) else {
            assert!(!field.required, "V2 lacks required {}", render(&steps));
            continue;
        };
        out.push(Place {
            steps: steps.clone(),
            required_field: field.required,
            text: matches!(field.kind, Kind::Text),
        });
        match &field.kind {
            Kind::Map(inner) => places(value, inner, &steps, out),
            Kind::MapList(inner) => {
                for (index, item) in items(value).iter().enumerate() {
                    let item_steps = [steps.as_slice(), &[Step::Index(index)]].concat();
                    places(item, inner, &item_steps, out);
                    out.push(Place {
                        steps: item_steps,
                        required_field: false,
                        text: false,
                    });
                }
            }
            Kind::TextList | Kind::EnumList(_) => {
                for index in 0..items(value).len() {
                    out.push(Place {
                        steps: [steps.as_slice(), &[Step::Index(index)]].concat(),
                        required_field: false,
                        text: matches!(field.kind, Kind::TextList),
                    });
                }
            }
            _ => {}
        }
    }
}

fn at<'a>(mut node: &'a mut Node, steps: &[Step]) -> &'a mut Node {
    for step in steps {
        node = match (step, &mut node.value) {
            (Step::Key(key), Value::Map(entries)) => {
                &mut entries.iter_mut().find(|(k, _)| k.text == *key).unwrap().1
            }
            (Step::Index(index), Value::Seq(items)) => &mut items[*index],
            _ => panic!("no value at {}", render(steps)),
        };
    }
    node
}

fn remove(root: &mut Node, steps: &[Step]) {
    let (Step::Key(key), parent) = steps.split_last().unwrap() else {
        panic!("only mapping entries can be removed");
    };
    let Value::Map(entries) = &mut at(root, parent).value else {
        panic!("parent is not a mapping");
    };
    entries.retain(|(k, _)| k.text != *key);
}

fn replace(root: &mut Node, steps: &[Step], text: &str, plain: bool) {
    at(root, steps).value = Value::Scalar {
        text: text.to_owned(),
        plain,
    };
}

fn v2() -> (Node, Vec<Place>) {
    let root = parse(&std::fs::read(V2).unwrap()).expect("V2 parses");
    assert!(
        check(&root).is_empty(),
        "V2 must be valid before it is mutated"
    );
    let mut out = Vec::new();
    places(&root, schema::ROOT, &[], &mut out);
    (root, out)
}

fn ids_and_paths(root: &Node) -> Vec<(ErrorId, String)> {
    check(root).into_iter().map(|v| (v.id, v.path)).collect()
}

/// Every required path, maps included, gives exactly missing_field at that path when removed.
#[test]
fn every_required_field_is_reported_missing() {
    let (root, places) = v2();
    let required: Vec<&Place> = places.iter().filter(|p| p.required_field).collect();
    // 36 = required paths of schema v1 present in V2, without schema_version; update with the schema.
    assert_eq!(required.len(), 36);
    for place in required {
        let mut doc = root.clone();
        remove(&mut doc, &place.steps);
        let path = render(&place.steps);
        assert_eq!(
            ids_and_paths(&doc),
            vec![(ErrorId::MissingField, path.clone())],
            "{path}"
        );
    }
}

/// null in place of any value (field, list item, mapping or list) gives exactly null_value.
#[test]
fn null_is_rejected_for_every_value() {
    let (root, places) = v2();
    // 37 fields (gap_justification included), 2 derogation entries, 6 text list items and 2
    // adopted practices.
    assert_eq!(places.len(), 47);
    for null in ["null", "~", ""] {
        for place in &places {
            let mut doc = root.clone();
            replace(&mut doc, &place.steps, null, true);
            let path = render(&place.steps);
            assert_eq!(
                ids_and_paths(&doc),
                vec![(ErrorId::NullValue, path.clone())],
                "{path} = {null:?}"
            );
        }
    }
}

/// An empty or whitespace-only string in place of any text gives exactly empty_string.
#[test]
fn empty_and_whitespace_strings_are_rejected_for_every_text() {
    let (root, places) = v2();
    let texts: Vec<&Place> = places.iter().filter(|p| p.text).collect();
    // 12 text fields and 6 text list items.
    assert_eq!(texts.len(), 18);
    for blank in ["", "   ", " \t "] {
        for place in &texts {
            let mut doc = root.clone();
            replace(&mut doc, &place.steps, blank, false);
            let path = render(&place.steps);
            assert_eq!(
                ids_and_paths(&doc),
                vec![(ErrorId::EmptyString, path.clone())],
                "{path} = {blank:?}"
            );
        }
    }
}
