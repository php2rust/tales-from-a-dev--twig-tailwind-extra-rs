//! Port of `TalesFromADev\Twig\Extra\Tailwind\Bridge\Symfony\Bundle\TalesFromADevTwigExtraTailwindBundle`.
//!
//! Upstream extends `AbstractBundle` but overrides
//! `getContainerExtension()` with its own extension, so it is a
//! [`Bundle`] here: one whose extension is
//! [`TalesFromADevTwigExtraTailwindExtension`]. Its path is
//! `AbstractBundle::getPath()`, `\dirname(__FILE__, 2)`, in the embedded
//! vendor directory (see [`php2rs_rustfony_finder::embedded`]).
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra src/Bridge/Symfony/Bundle/TalesFromADevTwigExtraTailwindBundle.php

#![expect(
    clippy::disallowed_types,
    reason = "the bundle's extension is shared (Arc), as the kernel and container hold it"
)]

pub mod configuration;
pub mod service_objects;
pub mod tailwind_config;
pub mod tales_from_a_dev_twig_extra_tailwind_extension;

use std::sync::Arc;

use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::extension::ExtensionInterface;
use symfony_http_kernel::bundle::{Bundle, BundleSubclass};

use self::tales_from_a_dev_twig_extra_tailwind_extension::TalesFromADevTwigExtraTailwindExtension;

/// The package's directory, relative to the embedded vendor directory.
pub const PACKAGE_DIR: &str = "tales-from-a-dev/twig-tailwind-extra";

/// `final class TalesFromADevTwigExtraTailwindBundle extends
/// AbstractBundle`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TalesFromADevTwigExtraTailwindBundle;

impl TalesFromADevTwigExtraTailwindBundle {
    /// `TalesFromADevTwigExtraTailwindBundle::class`.
    pub const CLASS: &'static str = "TalesFromADev\\Twig\\Extra\\Tailwind\\Bridge\\Symfony\\Bundle\\TalesFromADevTwigExtraTailwindBundle";

    /// `new TalesFromADevTwigExtraTailwindBundle()`.
    #[must_use]
    pub fn new() -> Bundle<Self> {
        Bundle::new(Self::CLASS, Self)
            .with_path(format!("vendor://{PACKAGE_DIR}/src/Bridge/Symfony"))
    }
}

impl BundleSubclass for TalesFromADevTwigExtraTailwindBundle {
    fn file_name(&self) -> String {
        format!(
            "vendor://{PACKAGE_DIR}/src/Bridge/Symfony/Bundle/TalesFromADevTwigExtraTailwindBundle.php"
        )
    }

    /// `getContainerExtension()`.
    fn create_container_extension(
        _bundle: &Bundle<Self>,
    ) -> Result<Option<Arc<dyn ExtensionInterface>>> {
        Ok(Some(Arc::new(
            TalesFromADevTwigExtraTailwindExtension::new(),
        )))
    }
}
