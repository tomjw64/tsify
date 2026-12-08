#![cfg(feature = "json-compatible")]
#![allow(dead_code)]

use std::collections::HashMap;

use indoc::indoc;
use pretty_assertions::assert_eq;
use serde::Serialize;
use tsify::Tsify;
use wasm_bindgen_test::wasm_bindgen_test;

#[derive(Serialize, Tsify)]
struct Inner {
    map: HashMap<String, u32>,
}

#[derive(Serialize, Tsify)]
struct Outer {
    optional: Option<u32>,
    inner: Inner,
}

#[derive(Tsify)]
#[tsify(missing_as_null, hashmap_as_object)]
struct Annotated {
    optional: Option<u32>,
    map: HashMap<String, u32>,
}

#[test]
fn test_declarations_describe_json() {
    assert_eq!(
        [Outer::DECL, Inner::DECL, Annotated::DECL],
        [
            indoc! {"
                export interface Outer {
                    optional: number | null;
                    inner: Inner;
                }"
            },
            indoc! {"
                export interface Inner {
                    map: Record<string, number>;
                }"
            },
            indoc! {"
                export interface Annotated {
                    optional: number | null;
                    map: Record<string, number>;
                }"
            },
        ]
    );
}

#[wasm_bindgen_test]
fn test_serializes_json_shapes() {
    let value = Outer {
        optional: None,
        inner: Inner {
            map: HashMap::from([("key".to_string(), 1)]),
        },
    };

    let json = js_sys::JSON::stringify(&value.into_js().unwrap()).unwrap();

    assert_eq!(
        json.as_string().unwrap(),
        r#"{"optional":null,"inner":{"map":{"key":1}}}"#
    );
}
