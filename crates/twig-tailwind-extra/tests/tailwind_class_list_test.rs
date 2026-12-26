//! Port of tests/TailwindClassListTest.php.
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra tests/TailwindClassListTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the class list takes its merger as Arc, as PHP shares the object"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value, php_array};
use php2rs_tales_from_a_dev_tailwind_merge_php::{TailwindMerge, TailwindMergeInterface};
use twig_tailwind_extra::tailwind_class_list::{CLASS, TailwindClassList};
use twig_tailwind_extra::tailwind_runtime::TailwindRuntime;

/// `classList($classes)`: a class list on `new TailwindMerge()`.
fn class_list(classes: impl Into<Value>) -> TailwindClassList {
    let merger: Arc<dyn TailwindMergeInterface> =
        Arc::new(TailwindMerge::new(PhpArray::new(), None));
    TailwindClassList::new(merger, &classes.into()).unwrap()
}

/// `getValue()`.
fn value(list: &TailwindClassList) -> Option<String> {
    list.get_value().unwrap()
}

#[test]
fn testGetValueMergesAndDeduplicates() {
    assert_eq!(
        Some("py-2 bg-blue-500".to_owned()),
        value(&class_list("py-2 bg-red-500 bg-blue-500"))
    );
    assert_eq!(
        Some("py-2 bg-blue-500".to_owned()),
        value(&class_list(php_array!["py-2", "bg-red-500", "bg-blue-500"]))
    );
}

#[test]
fn testGetValueReturnsNullWhenEmpty() {
    assert_eq!(None, value(&class_list(PhpArray::new())));
    assert_eq!(None, value(&class_list(Value::Null)));
}

#[test]
fn testToStringRendersTheMergedValue() {
    assert_eq!(
        Some("py-2 bg-blue-500".into()),
        class_list("py-2 bg-red-500 bg-blue-500").to_php_string()
    );
    assert_eq!(Some("".into()), class_list(PhpArray::new()).to_php_string());
}

#[test]
fn testAppendFromLetsTheNewValueWinConflicts() {
    let default = class_list("px-4 py-2 bg-blue-500");

    assert_eq!(
        Some("px-4 py-2 bg-red-500".to_owned()),
        value(&default.append_from(&Value::from("bg-red-500")).unwrap())
    );
    assert_eq!(
        Some("px-4 py-2 bg-red-500".to_owned()),
        value(
            &default
                .append_from(&Value::Array(php_array!["bg-red-500"]))
                .unwrap()
        )
    );
}

#[test]
fn testMergeIntoLetsTheReceiverWinConflicts() {
    // $this is on the right-hand side of $previous, so it wins conflicts.
    let r#override = class_list("bg-red-500");

    assert_eq!(
        Some("px-4 py-2 bg-red-500".to_owned()),
        value(
            &r#override
                .merge_into(&Value::from("px-4 py-2 bg-blue-500"))
                .unwrap()
        )
    );
    assert_eq!(
        Some("px-4 py-2 bg-red-500".to_owned()),
        value(
            &r#override
                .merge_into(&class_list("px-4 py-2 bg-blue-500").into_value())
                .unwrap()
        )
    );
}

#[test]
fn testMergeIsImmutable() {
    let default = class_list("px-4 bg-blue-500");

    let _ = default.append_from(&Value::from("bg-red-500")).unwrap();
    let _ = default.merge_into(&Value::from("bg-green-500")).unwrap();

    assert_eq!(Some("px-4 bg-blue-500".to_owned()), value(&default));
}

#[test]
fn testRuntimeClassesFactory() {
    let runtime = TailwindRuntime::new(PhpArray::new(), None).unwrap();

    let list = runtime
        .classes(&Value::from("px-4 py-2"))
        .unwrap()
        .into_value();
    assert!(list.as_object().unwrap().instance_of(CLASS));
    assert_eq!(
        Some("px-4 py-2 bg-red-500".to_owned()),
        value(
            &runtime
                .classes(&Value::from("px-4 py-2 bg-blue-500"))
                .unwrap()
                .append_from(&Value::from("bg-red-500"))
                .unwrap()
        )
    );
    assert_eq!(None, value(&runtime.classes(&Value::Null).unwrap()));
}

/// PHP unpacks the lists with their string keys: `[...$previous,
/// ...$this->classes]` replaces the same key, and `merge(...$classes)`
/// refuses an integer key after a string key.
#[test]
fn string_keys_replace_the_same_key() {
    let previous = Value::Array(php_array!["a" => "p-1", "b" => "p-2 m-1"]);
    let merged = class_list(php_array!["a" => "p-3"])
        .merge_into(&previous)
        .unwrap();
    assert_eq!(Some("p-2 m-1".to_owned()), value(&merged));

    let appended = class_list(previous)
        .append_from(&Value::Array(php_array!["a" => "m-3", "c" => "x"]))
        .unwrap();
    assert_eq!(Some("p-2 m-1 x".to_owned()), value(&appended));

    let thrown = appended
        .append_from(&Value::Null)
        .unwrap()
        .get_value()
        .unwrap_err();
    assert_eq!("Error", thrown.class);
    assert_eq!(
        "Cannot use positional argument after named argument during unpacking",
        thrown.message.to_string()
    );
}

/// `getValue()` throws; `__toString()` cannot (`docs/differences.md`).
#[test]
fn a_class_that_is_not_a_string_is_a_type_error() {
    let list = class_list(php_array![
        class_list("a").into_value(),
        Value::Array(php_array!["b"])
    ]);
    assert_eq!(Some("a b".to_owned()), value(&list));

    let list = class_list(Value::new_object(StdClass::default()));
    assert_eq!("TypeError", list.get_value().unwrap_err().class);
    assert_eq!(Some("".into()), list.to_php_string());
}
