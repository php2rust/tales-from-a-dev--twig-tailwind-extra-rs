//! Port of tests/FunctionalTest.php.
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra tests/FunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use twig_tailwind_extra::tailwind_runtime::TailwindRuntime;

/// `$runtime->merge($classes)`.
fn merge(runtime: &TailwindRuntime, classes: impl Into<Value>) -> String {
    runtime.merge(&classes.into()).unwrap()
}

#[test]
fn testItCanMergeStringClasses() {
    let runtime = TailwindRuntime::new(PhpArray::new(), None).unwrap();

    assert_eq!(
        "text-blue-500",
        merge(&runtime, "text-red-500 text-blue-500")
    );
    assert_eq!("inline", merge(&runtime, "block inline"));
}

#[test]
fn testItCanMergeArrayClasses() {
    let runtime = TailwindRuntime::new(PhpArray::new(), None).unwrap();

    assert_eq!(
        "text-blue-500",
        merge(&runtime, php_array!["text-red-500", "text-blue-500"])
    );
    assert_eq!("inline", merge(&runtime, php_array!["block", "inline"]));
}

#[test]
fn testItCanMergeWithAdditionalConfiguration() {
    let runtime = TailwindRuntime::new(php_array!["prefix" => "tw"], None).unwrap();

    assert_eq!(
        "tw:text-blue-500",
        merge(&runtime, php_array!["tw:text-red-500", "tw:text-blue-500"])
    );
}

#[test]
fn testItWillReturnEmptyStringIfSuppliedNull() {
    let runtime = TailwindRuntime::new(PhpArray::new(), None).unwrap();

    assert_eq!("", merge(&runtime, Value::Null));
}
