//! The constructors of the bundle's services.
//!
//! A booted container calls them: `twig.extension.tailwind`
//! (`TailwindExtension`) and `twig.runtime.tailwind` (`TailwindRuntime`).
//! Both are twig-bridge
//! services, so that each thread's environment makes its own extension
//! and runtime; the runtimes share one merger and its cache pool, as
//! PHP's one runtime object does.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "twig shares its extensions and runtimes (Rc); services are shared (Arc)"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use symfony_cache::dependency_injection::pool_of;
use symfony_dependency_injection::Result as DiResult;
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_dependency_injection::exception::{Error as DiError, ErrorKind};
use symfony_twig_bridge::service::{ExtensionObject, RuntimeObject};
use twig::extension::Extension;
use twig::runtime_loader::Runtime;

use crate::tailwind_extension::{CLASS as TAILWIND_EXTENSION, TailwindExtension};
use crate::tailwind_runtime::{RUNTIME_CLASS, TailwindRuntime};

/// `Symfony\Contracts\Cache\CacheInterface`.
const CACHE_INTERFACE: &str = "Symfony\\Contracts\\Cache\\CacheInterface";

/// A `TypeError` of the runtime constructor's argument `#position`.
fn type_error(position: i64, name: &str, types: &str, value: &Value) -> DiError {
    DiError::new(
        ErrorKind::Other("TypeError".to_owned()),
        format!(
            "{RUNTIME_CLASS}::__construct(): Argument #{position} (${name}) must be of type {types}, {} given",
            value.debug_type()
        ),
    )
}

/// `new TailwindRuntime($additionalConfiguration, $cache)`.
fn new_tailwind_runtime(arguments: &PhpArray) -> DiResult<Value> {
    let argument = |i: i64| arguments.get(&Key::Int(i)).cloned().unwrap_or_default();
    let additional_configuration = match argument(0) {
        Value::Null => PhpArray::new(),
        Value::Array(array) => array,
        other => return Err(type_error(1, "additionalConfiguration", "array", &other)),
    };
    let cache = match argument(1) {
        Value::Null => None,
        value => Some(
            pool_of(&value)
                .ok_or_else(|| type_error(2, "cache", &format!("?{CACHE_INTERFACE}"), &value))?,
        ),
    };
    let runtime = TailwindRuntime::new(additional_configuration, cache).map_err(|thrown| {
        DiError::new(
            ErrorKind::Other(thrown.class.clone()),
            thrown.message.to_string(),
        )
    })?;
    Ok(RuntimeObject::value(RUNTIME_CLASS, move || {
        let runtime: Runtime = Rc::new(runtime.clone());
        Ok(runtime)
    }))
}

/// `new TailwindExtension()`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a class constructor, as the registry calls it"
)]
fn new_tailwind_extension(_arguments: &PhpArray) -> DiResult<Value> {
    Ok(ExtensionObject::value(TAILWIND_EXTENSION, || {
        let extension: Rc<dyn Extension> = Rc::new(TailwindExtension);
        Ok(extension)
    }))
}

/// A class constructor.
type Constructor = fn(&PhpArray) -> DiResult<Value>;

/// Declares to `registry` the constructors of the bundle's services.
pub fn register_classes(registry: &mut ClassRegistry) {
    let constructors: [(&str, Constructor); 2] = [
        (RUNTIME_CLASS, new_tailwind_runtime),
        (TAILWIND_EXTENSION, new_tailwind_extension),
    ];
    for (class, constructor) in constructors {
        let metadata = registry
            .class(class)
            .map_or_else(|| ClassMetadata::class(class), |c| (*c).clone())
            .with_constructor(constructor);
        registry.add_class(metadata);
    }
}
