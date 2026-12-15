//! `TailwindExtension`: the `tailwind_merge` and `tailwind_classes`
//! filters.
//!
//! Both are on [`crate::tailwind_runtime::TailwindRuntime`]. The
//! build script includes this file too, to compile the test templates
//! with the extension.
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra src/TailwindExtension.php

use twig::TwigCallable;
use twig::extension::Extension;
use twig::util::callable_arguments::Parameter;

/// `TailwindExtension::class`.
pub const CLASS: &str = "TalesFromADev\\Twig\\Extra\\Tailwind\\TailwindExtension";

/// `final class TailwindExtension extends AbstractExtension`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TailwindExtension;

impl Extension for TailwindExtension {
    fn name(&self) -> &'static str {
        CLASS
    }

    fn filters(&self) -> Vec<TwigCallable> {
        vec![
            TwigCallable::filter(
                "tailwind_merge",
                Some("[TalesFromADev\\Twig\\Extra\\Tailwind\\TailwindRuntime, merge]"),
            )
            .rust(
                "::twig_tailwind_extra::tailwind_runtime::merge_filter",
                vec![Parameter::required("classes")],
            ),
            TwigCallable::filter(
                "tailwind_classes",
                Some("[TalesFromADev\\Twig\\Extra\\Tailwind\\TailwindRuntime, classes]"),
            )
            .rust(
                "::twig_tailwind_extra::tailwind_runtime::classes_filter",
                vec![Parameter::optional_null("classes")],
            ),
        ]
    }
}
