//! Port of `Resources/config/tailwind.php`: the cache pool, the Twig
//! extension and the Twig runtime.
//!
//! The file is embedded at [`TAILWIND_PHP`] (see
//! [`php2rs_rustfony_finder::embedded`]); [`php_files`] gives its port to the
//! `PhpFileLoader` that loads it.
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra src/Bridge/Symfony/Bundle/Resources/config/tailwind.php

use php2rs_compatibility_tools::value::{PhpArray, php_array};
use php2rs_rustfony_finder::embedded;
use symfony_dependency_injection::Result;
use symfony_dependency_injection::loader::configurator::{
    ContainerConfigurator, abstract_arg, service,
};
use symfony_dependency_injection::loader::{ConfigCallable, PhpFile};

use super::PACKAGE_DIR;
use crate::tailwind_extension::CLASS as TAILWIND_EXTENSION;
use crate::tailwind_runtime::RUNTIME_CLASS as TAILWIND_RUNTIME;

/// `Resources/config`, relative to the embedded vendor directory.
pub const CONFIG_DIR: &str =
    "tales-from-a-dev/twig-tailwind-extra/src/Bridge/Symfony/Bundle/Resources/config";

/// `Resources/config/tailwind.php`, relative to the embedded vendor
/// directory.
pub const TAILWIND_PHP: &str = "tailwind.php";

/// The service files, embedded, with their Rust ports: each file's URL
/// and its port, for `PhpFileLoader::register()`.
#[must_use]
pub fn php_files() -> Vec<(String, PhpFile)> {
    debug_assert!(CONFIG_DIR.starts_with(PACKAGE_DIR));
    vec![(
        embedded::embed(&format!("{CONFIG_DIR}/{TAILWIND_PHP}"), b""),
        PhpFile::callable(ConfigCallable::new(|arguments| {
            configure(&arguments.configurator)
        })),
    )]
}

/// `return static function (ContainerConfigurator $container) { ... }`.
fn configure(container: &ContainerConfigurator) -> Result<()> {
    let services = container.services()?;

    services
        .set(Some("cache.twig.tailwind"), None)?
        .parent("cache.system")?
        .tag("cache.pool", PhpArray::new())?;

    services
        .set(Some("twig.extension.tailwind"), Some(TAILWIND_EXTENSION))?
        .tag("twig.extension", PhpArray::new())?;

    services
        .set(Some("twig.runtime.tailwind"), Some(TAILWIND_RUNTIME))?
        .args(php_array![
            abstract_arg(
                "additional configuration, set in TalesFromADevTwigExtraTailwindExtension"
            ),
            service("cache.twig.tailwind"),
        ])?
        .tag("twig.runtime", PhpArray::new())?;

    Ok(())
}
