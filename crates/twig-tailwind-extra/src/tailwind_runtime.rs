//! `TailwindRuntime`: the runtime of the `tailwind_merge` and
//! `tailwind_classes` filters, and the Rust functions the compiled
//! templates call for them.
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra src/TailwindRuntime.php

#![expect(
    clippy::disallowed_types,
    reason = "the merger is shared with the class lists the runtime makes; the cache pool is shared with the container, as PHP shares the objects"
)]

use std::slice;
use std::sync::Arc;

use php_value::{PhpArray, PhpString, Thrown, Value};
use psr_simple_cache::CacheInterface;
use symfony_cache::AdapterInterface;
use symfony_cache::filesystem_adapter::FilesystemAdapter;
use symfony_cache::psr16_cache::Psr16Cache;
use tailwind_merge::{TailwindMerge, TailwindMergeInterface};
use twig::Error;
use twig::runtime::{Call, R};

use crate::tailwind_class_list::TailwindClassList;

/// `TailwindRuntime::class`, for the runtime loaders.
pub const RUNTIME_CLASS: &str = "TalesFromADev\\Twig\\Extra\\Tailwind\\TailwindRuntime";

/// `final class TailwindRuntime implements RuntimeExtensionInterface`.
#[derive(Debug, Clone)]
pub struct TailwindRuntime {
    merger: Arc<TailwindMerge>,
}

impl TailwindRuntime {
    /// `new TailwindRuntime($additionalConfiguration, $cache)`: the cache
    /// pool defaults to a `FilesystemAdapter` (in the system's temporary
    /// directory), behind a `Psr16Cache`.
    ///
    /// # Errors
    ///
    /// The `FilesystemAdapter`'s exception when its directory cannot be
    /// made.
    pub fn new(
        additional_configuration: PhpArray,
        cache: Option<Arc<dyn AdapterInterface>>,
    ) -> Result<Self, Thrown> {
        let cache = match cache {
            Some(cache) => cache,
            None => Arc::new(
                FilesystemAdapter::create(b"", 0, None, None).map_err(|error| {
                    Thrown::new(
                        "Symfony\\Component\\Cache\\Exception\\InvalidArgumentException",
                        error.to_string(),
                        0,
                    )
                })?,
            ),
        };
        let cache: Arc<dyn CacheInterface> = Arc::new(Psr16Cache::new(cache));
        Ok(Self {
            merger: Arc::new(TailwindMerge::new(additional_configuration, Some(cache))),
        })
    }

    /// `merge($classes)`.
    ///
    /// # Errors
    ///
    /// The merger's `TypeError` for a class that is not a string, and
    /// what the cache pool throws.
    pub fn merge(&self, classes: &Value) -> Result<String, tailwind_merge::Error> {
        self.merger.merge(slice::from_ref(classes))
    }

    /// `classes($classes)`: a [`TailwindClassList`] on this runtime's
    /// merger (`null` is no class).
    ///
    /// # Errors
    ///
    /// What iterating a `Traversable` throws.
    pub fn classes(&self, classes: &Value) -> Result<TailwindClassList, Thrown> {
        let classes = if classes.is_null() {
            Value::Array(PhpArray::new())
        } else {
            classes.clone()
        };
        TailwindClassList::new(
            Arc::clone(&self.merger) as Arc<dyn TailwindMergeInterface>,
            &classes,
        )
    }
}

/// A `TypeError` of a `TailwindRuntime` method's parameter.
fn type_error(method: &str, name: &str, types: &str, value: &Value) -> Error {
    Error::exception(
        "TypeError",
        format!(
            "{RUNTIME_CLASS}::{method}(): Argument #1 (${name}) must be of type {types}, {} given",
            value.debug_type()
        ),
    )
}

/// A `string` member of a union type, in coercive typing mode: scalars
/// and `Stringable` objects as their string.
fn coerce_to_string(value: &Value) -> Option<Value> {
    match value {
        Value::Int(_) | Value::Float(_) | Value::Bool(_) => {
            value.to_php_string().map(Value::String)
        }
        Value::Object(object) if object.is_stringable() && object.traverse().is_none() => {
            object.to_php_string().map(Value::String)
        }
        _ => None,
    }
}

/// An exception of a method, as Twig reports it.
fn from_thrown(thrown: &Thrown) -> Error {
    Error::exception(thrown.class.clone(), thrown.message.as_bytes().to_vec())
}

/// An exception of the merger, as Twig reports it.
fn from_merge_error(error: &tailwind_merge::Error) -> Error {
    match error {
        tailwind_merge::Error::Type(message) => Error::exception("TypeError", message.as_str()),
        tailwind_merge::Error::Cache(error) => {
            Error::exception("Psr\\SimpleCache\\CacheException", error.to_string())
        }
        tailwind_merge::Error::Validator(thrown) => from_thrown(thrown),
    }
}

/// `[TailwindRuntime::class, 'merge']`, the `tailwind_merge` filter
/// (`string|array|null $classes`), on the runtime the environment's
/// runtime loaders give.
pub fn merge_filter(call: &Call<'_>, arguments: Vec<Value>) -> R {
    let runtime = call.env.runtime_of::<TailwindRuntime>(RUNTIME_CLASS)?;
    let classes = arguments.into_iter().next().unwrap_or(Value::Null);
    let classes = match classes {
        Value::Null | Value::String(_) | Value::Array(_) => classes,
        other => coerce_to_string(&other)
            .ok_or_else(|| type_error("merge", "classes", "array|string|null", &other))?,
    };
    let merged = runtime
        .merge(&classes)
        .map_err(|error| from_merge_error(&error))?;
    Ok(Value::String(PhpString::from(merged)))
}

/// `[TailwindRuntime::class, 'classes']`, the `tailwind_classes` filter
/// (`string|iterable|null $classes = null`).
pub fn classes_filter(call: &Call<'_>, arguments: Vec<Value>) -> R {
    let runtime = call.env.runtime_of::<TailwindRuntime>(RUNTIME_CLASS)?;
    let classes = arguments.into_iter().next().unwrap_or(Value::Null);
    let classes = match classes {
        Value::Null | Value::String(_) | Value::Array(_) => classes,
        Value::Object(ref object) if object.traverse().is_some() => classes,
        other => coerce_to_string(&other).ok_or_else(|| {
            type_error(
                "classes",
                "classes",
                "Traversable|array|string|null",
                &other,
            )
        })?,
    };
    let list = runtime
        .classes(&classes)
        .map_err(|thrown| from_thrown(&thrown))?;
    Ok(list.into_value())
}
