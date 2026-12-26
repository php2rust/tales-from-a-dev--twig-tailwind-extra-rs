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

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, PhpString, Thrown, Value};
use php2rs_tales_from_a_dev_tailwind_merge_php::{Error, TailwindMergeInterface};
use twig_html_extra::html_attr::{ATTRIBUTE_VALUE_INTERFACE, MERGEABLE_INTERFACE};

/// `TailwindClassList::class`.
pub const CLASS: &str = "TalesFromADev\\Twig\\Extra\\Tailwind\\TailwindClassList";

/// `final class TailwindClassList implements \Stringable,
/// AttributeValueInterface, MergeableInterface`.
#[derive(Clone)]
pub struct TailwindClassList {
    merger: Arc<dyn TailwindMergeInterface>,
    /// The class lists with the keys that they were unpacked with.
    classes: PhpArray,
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
            classes: unpack(PhpArray::new(), &to_classes(classes)?)?,
        })
    }

    /// `getValue()`: the merged classes, `null` (`None`) when empty.
    ///
    /// # Errors
    ///
    /// The merger's `TypeError` for a class that is not a string, and PHP's
    /// `Error` for an integer key after a string key, because
    /// `merge(...$this->classes)` unpacks the string keys as named arguments.
    pub fn get_value(&self) -> Result<Option<String>, Thrown> {
        let mut keys = self.classes.keys();
        if keys.any(|key| matches!(key, Key::Str(_))) && keys.any(|key| matches!(key, Key::Int(_)))
        {
            return Err(Thrown::new(
                "Error",
                "Cannot use positional argument after named argument during unpacking",
                0,
            ));
        }
        let classes: Vec<Value> = self.classes.values().cloned().collect();
        let merged = self.merger.merge(&classes).map_err(thrown)?;
        Ok(if merged.is_empty() {
            None
        } else {
            Some(merged)
        })
    }

    /// `mergeInto($previous)`: `$previous`'s classes, then these, which
    /// win conflicts. A string key replaces the same key of the other list.
    ///
    /// # Errors
    ///
    /// What iterating a `Traversable` throws.
    pub fn merge_into(&self, previous: &Value) -> Result<Self, Thrown> {
        let classes = unpack(PhpArray::new(), &to_classes(previous)?)?;
        Ok(Self {
            merger: Arc::clone(&self.merger),
            classes: unpack(classes, &self.classes)?,
        })
    }

    /// `appendFrom($newValue)`: these classes, then the new ones, which
    /// win conflicts. A string key replaces the same key of the other list.
    ///
    /// # Errors
    ///
    /// What iterating a `Traversable` throws.
    pub fn append_from(&self, new_value: &Value) -> Result<Self, Thrown> {
        let classes = unpack(PhpArray::new(), &self.classes)?;
        Ok(Self {
            merger: Arc::clone(&self.merger),
            classes: unpack(classes, &to_classes(new_value)?)?,
        })
    }

    /// The class list as a PHP object.
    #[must_use]
    pub fn into_value(self) -> Value {
        Value::new_object(self)
    }
}

/// `[...$classes, ...$more]`: integer keys are numbered again, a string key
/// replaces the same key.
fn unpack(mut classes: PhpArray, more: &PhpArray) -> Result<PhpArray, Thrown> {
    for (key, class) in more.iter() {
        match key {
            Key::Int(_) => {
                classes.push(class.clone()).map_err(|_| {
                    Thrown::new(
                        "Error",
                        "Cannot add element to the array as the next element is already occupied",
                        0,
                    )
                })?;
            }
            Key::Str(_) => {
                classes.insert(key.clone(), class.clone());
            }
        }
    }
    Ok(classes)
}

/// `toClasses($value)`: a class list's classes, an iterable's values with
/// their string keys, or the value itself.
fn to_classes(value: &Value) -> Result<PhpArray, Thrown> {
    match value {
        Value::Array(array) => return Ok(array.clone()),
        Value::Object(object) => {
            if let Some(list) = object.downcast_ref::<TailwindClassList>() {
                return Ok(list.classes.clone());
            }
            if let Some(entries) = object.traverse() {
                let mut classes = PhpArray::new();
                for (key, class) in entries? {
                    let mut entry = PhpArray::new();
                    match key {
                        Value::Int(_) => entry.insert(0, class),
                        Value::String(key) => entry.insert(key, class),
                        _ => {
                            return Err(Thrown::new(
                                "Error",
                                "Keys must be of type int|string during array unpacking",
                                0,
                            ));
                        }
                    };
                    classes = unpack(classes, &entry)?;
                }
                return Ok(classes);
            }
        }
        _ => {}
    }
    let mut classes = PhpArray::new();
    classes.insert(0, value.clone());
    Ok(classes)
}

/// An exception of the merger, as PHP code catches it.
pub(crate) fn thrown(error: Error) -> Thrown {
    match error {
        Error::Type(message) => Thrown::new("TypeError", message, 0),
        Error::Cache(error) => {
            Thrown::new("Psr\\SimpleCache\\CacheException", error.to_string(), 0)
        }
        Error::Validator(thrown) => thrown,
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
                .map(|value| value.map_or(Value::Null, Value::from)),
            "__tostring" => Ok(Value::String(self.to_php_string().unwrap_or_default())),
            "mergeinto" => self.merge_into(&argument()).map(Self::into_value),
            "appendfrom" => self.append_from(&argument()).map(Self::into_value),
            _ => return None,
        })
    }
}
