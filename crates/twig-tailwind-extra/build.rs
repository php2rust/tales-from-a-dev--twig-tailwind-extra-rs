//! Compiles the test templates with `twig::compiler`, as a Twig cache
//! would hold them, into `templates.rs`: `FIXTURES`, the templates of each
//! case of the upstream fixtures (`tests/data/fixtures.json`, recorded by
//! `oracle/recorders/fixtures.php`), in the environment
//! `IntegrationTestCase` makes (`strict_variables`) with the extensions of
//! upstream's `IntegrationTest` (`TailwindExtension`, `HtmlExtension`), or
//! why they did not compile.
//!
//! Upstream: none

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::disallowed_types,
    reason = "build script; twig takes its extensions as Rc"
)]

use std::fmt::Write as _;
use std::path::Path;
use std::rc::Rc;
use std::{env, fs};

use php2rs_compatibility_tools::value::base64;
use serde_json::Value as Json;
use twig::extension::Extension;
use twig::{Environment, EnvironmentOptions, compiler};
use twig_html_extra::HtmlExtension;

#[path = "src/tailwind_extension.rs"]
mod tailwind_extension;

/// A base64 string of the recording.
fn decode(json: &Json) -> Vec<u8> {
    base64::decode(json.as_str().expect("base64").as_bytes())
}

/// A Rust byte string literal.
fn byte_lit(bytes: &[u8]) -> String {
    let mut out = String::from("b\"");
    for &b in bytes {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            0x20..=0x7e => out.push(char::from(b)),
            _ => {
                let _ = write!(out, "\\x{b:02x}");
            }
        }
    }
    out.push('"');
    out
}

/// `IntegrationTest::getExtensions()`.
fn extensions() -> Vec<Rc<dyn Extension>> {
    vec![
        Rc::new(tailwind_extension::TailwindExtension),
        Rc::new(HtmlExtension::default()),
    ]
}

/// A compiled module, or the error as "Class: message".
fn compile(env: &Environment, templates: &[(Vec<u8>, Vec<u8>)]) -> Result<String, Vec<u8>> {
    compiler::compile_set(env, templates).map_err(|e| {
        let mut text = e.class().as_bytes().to_vec();
        text.extend_from_slice(b": ");
        text.extend_from_slice(e.message());
        text
    })
}

fn main() {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/fixtures.json");
    println!("cargo:rerun-if-changed={data}");
    println!("cargo:rerun-if-changed=src/tailwind_extension.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let records: Json = serde_json::from_str(&fs::read_to_string(data).unwrap()).unwrap();
    let mut modules = String::new();
    let mut code = String::from(
        "/// The compiled templates of each fixture case, or why they did not compile.\npub static FIXTURES: &[Result<&[::twig::loader::CompiledEntry], &[u8]>] = &[\n",
    );
    for (i, record) in records["fixtures"].as_array().unwrap().iter().enumerate() {
        let options = EnvironmentOptions {
            strict_variables: true,
            ..EnvironmentOptions::default()
        };
        let env = Environment::with_options(extensions(), options).unwrap();
        let templates: Vec<(Vec<u8>, Vec<u8>)> = record["templates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| (decode(&t[0]), decode(&t[1])))
            .collect();
        match compile(&env, &templates) {
            Ok(module) => {
                let _ = writeln!(
                    modules,
                    "#[allow(warnings, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]\npub mod f{i} {{\n{module}\n}}"
                );
                let _ = writeln!(code, "    Ok(f{i}::TEMPLATES),");
            }
            Err(e) => {
                let _ = writeln!(code, "    Err({}),", byte_lit(&e));
            }
        }
    }
    code.push_str("];\n");
    code.push_str(&modules);
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("templates.rs");
    fs::write(out, code).unwrap();
}
