//! Port of `TalesFromADev\Twig\Extra\Tailwind\Bridge\Symfony\Bundle\DependencyInjection\Configuration`:
//! the `tales_from_a_dev_twig_extra_tailwind` tree.
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra src/Bridge/Symfony/Bundle/DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::definition::builder::TreeBuilder;
use symfony_config::{ConfigurationInterface, Error};

/// `Configuration::class`.
pub const CLASS: &str = "TalesFromADev\\Twig\\Extra\\Tailwind\\Bridge\\Symfony\\Bundle\\DependencyInjection\\Configuration";

/// `final class Configuration implements ConfigurationInterface`.
#[derive(Debug, Default, Clone, Copy)]
pub struct Configuration;

impl ConfigurationInterface for Configuration {
    /// `getConfigTreeBuilder()`.
    fn get_config_tree_builder(&self) -> Result<TreeBuilder, Error> {
        let tree_builder = TreeBuilder::new("tales_from_a_dev_twig_extra_tailwind")?;

        tree_builder
            .get_root_node()
            .children()
            .array_node("tailwind_merge", None)?
            .add_defaults_if_not_set()
            .children()
            .variable_node("additional_configuration")?
            .default_value(Value::Array(PhpArray::new()))?
            .end()
            .end()
            .end()
            .end();

        Ok(tree_builder)
    }
}
