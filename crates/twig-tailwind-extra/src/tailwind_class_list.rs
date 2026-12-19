//! `TailwindClassList`: a lazy, mergeable list of Tailwind classes.
//!
//! The actual `tailwind_merge` is deferred to `getValue()` so that classes
//! coming from several merge steps (e.g. a component default merged with
//! caller-provided classes) are deduplicated in a single pass, with the
//! right-most value winning conflicts.
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra src/TailwindClassList.php

#![expect(
    clippy::disallowed_types,
    reason = "the merger is shared by the runtime and every class list it makes, as PHP shares the object"
)]

use std::fmt;
use std::sync::Arc;

use php_value::{PhpArray, PhpObject, PhpString, Thrown, Value};
use tailwind_merge::{Error, TailwindMergeInterface};
use twig_html_extra::html_attr::{ATTRIBUTE_VALUE_INTERFACE, MERGEABLE_INTERFACE};

/// `TailwindClassList::class`.
pub const CLASS: &str = "TalesFromADev\\Twig\\Extra\\Tailwind\\TailwindClassList";

/// `final class TailwindClassList implements \Stringable,
/// AttributeValueInterface, MergeableInterface`.
#[derive(Clone)]
pub struct TailwindClassList {
    merger: Arc<dyn TailwindMergeInterface>,
    classes: Vec<Value>,
}

impl fmt::Debug for TailwindClassList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TailwindClassList")
            .field("classes", &self.classes)
            .finish_non_exhaustive()
    }
}

impl TailwindClassList {
    /// `new TailwindClassList($merger, $classes)`.
    ///
    /// # Errors
    ///
    /// What iterating a `Traversable` throws.
    pub fn new(merger: Arc<dyn TailwindMergeInterface>, classes: &Value) -> Result<Self, Thrown> {
        Ok(Self {
            merger,
            classes: to_classes(classes)?,
        })
    }

    /// `getValue()`: the merged classes, `null` (`None`) when empty.
    ///
    /// # Errors
    ///
    /// The merger's `TypeError` for a class that is not a string, and what a
    /// validator closure of its configuration throws.
    pub fn get_value(&self) -> Result<Option<String>, Error> {
        let merged = self.merger.merge(&self.classes)?;
        Ok(if merged.is_empty() {
            None
        } else {
            Some(merged)
        })
    }

    /// `mergeInto($previous)`: `$previous`'s classes, then these, which
    /// win conflicts.
    ///
    /// # Errors
    ///
    /// What iterating a `Traversable` throws.
    pub fn merge_into(&self, previous: &Value) -> Result<Self, Thrown> {
        let mut classes = to_classes(previous)?;
        classes.extend(self.classes.iter().cloned());
        Ok(Self {
            merger: Arc::clone(&self.merger),
            classes,
        })
    }

    /// `appendFrom($newValue)`: these classes, then the new ones, which
    /// win conflicts.
    ///
    /// # Errors
    ///
    /// What iterating a `Traversable` throws.
    pub fn append_from(&self, new_value: &Value) -> Result<Self, Thrown> {
        let mut classes = self.classes.clone();
        classes.extend(to_classes(new_value)?);
        Ok(Self {
            merger: Arc::clone(&self.merger),
            classes,
        })
    }

    /// The class list as a PHP object.
    #[must_use]
    pub fn into_value(self) -> Value {
        Value::new_object(self)
    }
}

/// `toClasses($value)`: a class list's classes, an iterable's values, or
/// the value itself.
fn to_classes(value: &Value) -> Result<Vec<Value>, Thrown> {
    match value {
        Value::Array(array) => Ok(array.values().cloned().collect()),
        Value::Object(object) => {
            if let Some(list) = object.downcast_ref::<TailwindClassList>() {
                return Ok(list.classes.clone());
            }
            match object.traverse() {
                Some(entries) => Ok(entries?.into_iter().map(|(_, value)| value).collect()),
                None => Ok(vec![value.clone()]),
            }
        }
        _ => Ok(vec![value.clone()]),
    }
}

/// An exception of the merger, as PHP code catches it.
fn thrown(error: &Error) -> Thrown {
    match error {
        Error::Type(message) => Thrown::new("TypeError", message.as_str(), 0),
        Error::Cache(error) => {
            Thrown::new("Psr\\SimpleCache\\CacheException", error.to_string(), 0)
        }
        Error::Validator(thrown) => thrown.clone(),
    }
}

impl PhpObject for TailwindClassList {
    fn class(&self) -> &'static str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    /// `__toString()`: `getValue() ?? ''`.
    fn to_php_string(&self) -> Option<PhpString> {
        // A PHP `__toString()` that throws: the error has no string to
        // give, so the object prints as empty here.
        Some(PhpString::from(
            self.get_value().ok().flatten().unwrap_or_default(),
        ))
    }

    fn instance_of(&self, class: &str) -> bool {
        [
            CLASS,
            "Stringable",
            ATTRIBUTE_VALUE_INTERFACE,
            MERGEABLE_INTERFACE,
        ]
        .iter()
        .any(|name| name.eq_ignore_ascii_case(class))
    }

    fn methods(&self) -> Vec<String> {
        [
            "__construct",
            "__toString",
            "getValue",
            "mergeInto",
            "appendFrom",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let argument = || arguments.first().cloned().unwrap_or(Value::Null);
        Some(match name.to_ascii_lowercase().as_str() {
            "getvalue" => self
                .get_value()
                .map(|value| value.map_or(Value::Null, Value::from))
                .map_err(|error| thrown(&error)),
            "__tostring" => Ok(Value::String(self.to_php_string().unwrap_or_default())),
            "mergeinto" => self.merge_into(&argument()).map(Self::into_value),
            "appendfrom" => self.append_from(&argument()).map(Self::into_value),
            _ => return None,
        })
    }
}
