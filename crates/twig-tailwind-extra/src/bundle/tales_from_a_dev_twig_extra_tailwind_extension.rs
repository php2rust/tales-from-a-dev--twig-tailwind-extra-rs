//! Port of `TalesFromADev\Twig\Extra\Tailwind\Bridge\Symfony\Bundle\DependencyInjection\TalesFromADevTwigExtraTailwindExtension`.
//!
//! http-kernel's `ConfigurableExtension` is its `load()`:
//! `loadInternal()` with the configuration that
//! [`Configuration`](super::configuration::Configuration) processes.
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra src/Bridge/Symfony/Bundle/DependencyInjection/TalesFromADevTwigExtraTailwindExtension.php

#![expect(
    clippy::disallowed_types,
    reason = "file locators are shared (Arc), as the loader stores them"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use symfony_config::loader::LoaderInterface;
use symfony_config::{ConfigurationInterface, FileLocator};
use symfony_dependency_injection::extension::extension_trait::with_shared;
use symfony_dependency_injection::extension::{Extension, ExtensionInterface};
use symfony_dependency_injection::loader::{
    PhpFileLoader, SharedContainer, from_config_error, lock,
};
use symfony_dependency_injection::{ContainerBuilder, Result};

use super::configuration::{CLASS as CONFIGURATION, Configuration};
use super::tailwind_config::{CONFIG_DIR, TAILWIND_PHP, php_files};

/// `TalesFromADevTwigExtraTailwindExtension::class`.
pub const CLASS: &str = "TalesFromADev\\Twig\\Extra\\Tailwind\\Bridge\\Symfony\\Bundle\\DependencyInjection\\TalesFromADevTwigExtraTailwindExtension";

/// `final class TalesFromADevTwigExtraTailwindExtension extends
/// ConfigurableExtension`.
#[derive(Debug)]
pub struct TalesFromADevTwigExtraTailwindExtension {
    base: Extension,
}

impl Default for TalesFromADevTwigExtraTailwindExtension {
    fn default() -> Self {
        Self::new()
    }
}

impl TalesFromADevTwigExtraTailwindExtension {
    /// `new TalesFromADevTwigExtraTailwindExtension()`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            base: Extension::new(CLASS),
        }
    }

    /// `ConfigurableExtension::load()` on the shared container.
    fn load_shared(&self, configs: &[PhpArray], shared: &SharedContainer) -> Result<()> {
        let merged_config = self.base.process_configuration(&Configuration, configs)?;
        load_internal(&merged_config, shared)
    }
}

/// `$array[$key]`, `null` when it is not set.
fn get(array: &Value, key: &str) -> Value {
    array
        .as_array()
        .and_then(|array| array.get(&Key::from(key)))
        .cloned()
        .unwrap_or(Value::Null)
}

/// `loadInternal($mergedConfig, $container)`.
fn load_internal(merged_config: &PhpArray, shared: &SharedContainer) -> Result<()> {
    let dir = format!("vendor://{CONFIG_DIR}");
    let loader = PhpFileLoader::new(
        shared.clone(),
        Arc::new(FileLocator::new([dir.as_bytes()])),
        None,
        false,
    );
    for (path, php) in php_files() {
        loader.register(&path, php);
    }
    loader
        .load(&Value::from(TAILWIND_PHP), None)
        .map_err(|e| from_config_error(&e))?;

    let additional_configuration = get(
        &get(&Value::Array(merged_config.clone()), "tailwind_merge"),
        "additional_configuration",
    );
    lock(shared)
        .get_definition("twig.runtime.tailwind")?
        .set_argument(0, additional_configuration);

    Ok(())
}

impl ExtensionInterface for TalesFromADevTwigExtraTailwindExtension {
    fn class(&self) -> &str {
        CLASS
    }

    /// `load($configs, $container)`.
    fn load(&self, configs: &[PhpArray], container: &mut ContainerBuilder) -> Result<()> {
        with_shared(container, |shared| self.load_shared(configs, shared))
    }

    /// `getAlias()`: `tales_from_a_dev_twig_extra_tailwind`, by the
    /// naming convention.
    fn get_alias(&self) -> String {
        "tales_from_a_dev_twig_extra_tailwind".to_owned()
    }

    fn is_extension(&self) -> bool {
        true
    }

    fn get_processed_configs(&self) -> Option<Vec<PhpArray>> {
        Some(self.base.get_processed_configs())
    }

    /// `getConfiguration()` finds `Configuration` in the extension's
    /// namespace.
    fn get_configuration_class(
        &self,
        _config: &[PhpArray],
        _container: &mut ContainerBuilder,
    ) -> Option<String> {
        Some(CONFIGURATION.to_owned())
    }

    fn get_configuration(
        &self,
        _config: &[PhpArray],
        _container: &ContainerBuilder,
    ) -> Option<Box<dyn ConfigurationInterface>> {
        Some(Box::new(Configuration))
    }
}
