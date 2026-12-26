//! Port of tales-from-a-dev/twig-tailwind-extra v1.5.0: the
//! `tailwind_merge` and `tailwind_classes` Twig filters, on
//! [`php2rs_tales_from_a_dev_tailwind_merge_php`], and their Symfony bundle.
//!
//! - [`tailwind_extension::TailwindExtension`]: the filters.
//! - [`tailwind_runtime::TailwindRuntime`]: their runtime.
//! - [`tailwind_class_list::TailwindClassList`]: what `tailwind_classes`
//!   gives, a lazy list that `html_attr` merges.
//! - [`bundle`]: `TalesFromADevTwigExtraTailwindBundle`, its extension,
//!   configuration and services.
//!
//! Upstream: none

pub mod bundle;
pub mod tailwind_class_list;
pub mod tailwind_extension;
pub mod tailwind_runtime;
