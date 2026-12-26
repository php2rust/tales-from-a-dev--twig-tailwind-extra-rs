//! Port of tests/IntegrationTest.php (`Twig\Test\IntegrationTestCase`
//! over tests/Fixtures): every case, compiled by build.rs with
//! `TailwindExtension` and `HtmlExtension`, rendered with the recorded
//! `--DATA--` and a runtime loader that makes `new TailwindRuntime()`,
//! and compared with what PHP rendered (`data/fixtures.json`, whose
//! recorder also checks PHP's output against `--EXPECT--`).
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra tests/IntegrationTest.php

#![expect(
    clippy::disallowed_types,
    reason = "twig shares its extensions, loaders and runtimes (Rc)"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Value, base64};
use serde_json::Value as Json;
use twig::loader::{CompiledArrayLoader, CompiledEntry};
use twig::runtime_loader::{FactoryRuntimeLoader, Runtime};
use twig::{Environment, EnvironmentOptions};
use twig_html_extra::HtmlExtension;
use twig_tailwind_extra::tailwind_extension::TailwindExtension;
use twig_tailwind_extra::tailwind_runtime::{RUNTIME_CLASS, TailwindRuntime};

use crate::generated::FIXTURES;

/// A base64 string of the recording.
fn bytes(json: &Json) -> Vec<u8> {
    base64::decode(json.as_str().expect("base64").as_bytes())
}

/// The recorder's `typed()` tree as a value.
fn value(json: &Json) -> Value {
    match json[0].as_str().unwrap() {
        "n" => Value::Null,
        "b" => Value::Bool(json[1].as_bool().unwrap()),
        "i" => Value::Int(json[1].as_i64().unwrap()),
        "f" => Value::Float(json[1].as_str().unwrap().parse().unwrap()),
        "s" => Value::String(PhpString::from(bytes(&json[1]))),
        "a" => {
            let mut array = PhpArray::new();
            for pair in json[1].as_array().unwrap() {
                let key = match &pair[0] {
                    Json::Number(n) => Key::Int(n.as_i64().unwrap()),
                    other => Key::Str(PhpString::from(bytes(&other[1]))),
                };
                array.insert(key, value(&pair[1]));
            }
            Value::Array(array)
        }
        tag => panic!("no value for {tag}"),
    }
}

/// `IntegrationTestCase`'s environment for one case.
fn environment(templates: &'static [CompiledEntry]) -> Environment {
    let options = EnvironmentOptions {
        strict_variables: true,
        ..EnvironmentOptions::default()
    };
    let env = Environment::with_options(
        vec![
            Rc::new(TailwindExtension),
            Rc::new(HtmlExtension::default()),
        ],
        options,
    )
    .unwrap();
    env.set_loader(Rc::new(CompiledArrayLoader { templates }));
    env.add_runtime_loader(Rc::new(FactoryRuntimeLoader::default().with(
        RUNTIME_CLASS,
        || {
            let runtime = TailwindRuntime::new(PhpArray::new(), None).map_err(|e| {
                twig::Error::exception(e.class.clone(), e.message.as_bytes().to_vec())
            })?;
            Ok(Rc::new(runtime) as Runtime)
        },
    )));
    env.add_global("global", Value::from("global")).unwrap();
    env
}

#[test]
fn testIntegration() {
    let data: Json = serde_json::from_str(include_str!("data/fixtures.json")).unwrap();
    let cases = data["fixtures"].as_array().unwrap();
    assert_eq!(cases.len(), FIXTURES.len());
    let mut failures = Vec::new();
    for (case, compiled) in cases.iter().zip(FIXTURES) {
        let id = format!("{} #{}", case["file"].as_str().unwrap(), case["case"]);
        let expected = case.get("output").map_or_else(
            || String::from_utf8_lossy(&bytes(&case["error"])).into_owned(),
            |o| String::from_utf8_lossy(&bytes(o)).into_owned(),
        );
        let got = match compiled {
            Err(e) => String::from_utf8_lossy(e).into_owned(),
            Ok(templates) => {
                let context = match value(&case["data"]) {
                    Value::Array(array) => array,
                    _ => PhpArray::new(),
                };
                match environment(templates).render(b"index.twig", context) {
                    Ok(out) => String::from_utf8_lossy(&out)
                        .trim_matches(|c| c == '\n' || c == ' ')
                        .to_owned(),
                    Err(e) => format!("{}: {}", e.class(), String::from_utf8_lossy(e.message())),
                }
            }
        };
        if got != expected {
            failures.push(format!(
                "{id}\n  expected: {expected:?}\n  got:      {got:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
