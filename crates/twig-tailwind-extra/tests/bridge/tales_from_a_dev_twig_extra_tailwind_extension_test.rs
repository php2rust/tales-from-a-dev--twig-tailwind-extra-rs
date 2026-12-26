//! Port of tests/Bridge/Symfony/Bundle/DependencyInjection/TalesFromADevTwigExtraTailwindExtensionTest.php.
//!
//! The `yml` fixture is a copy of upstream's (`data/Fixtures/yml`); the
//! `php` fixture runs PHP code, so its Rust port is registered with the
//! `PhpFileLoader` at its path, embedded (see
//! [`php2rs_rustfony_finder::embedded`]).
//!
//! Upstream: tales-from-a-dev/twig-tailwind-extra tests/Bridge/Symfony/Bundle/DependencyInjection/TalesFromADevTwigExtraTailwindExtensionTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the container takes its extensions and file locators as Arc"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_rustfony_finder::embedded;
use rstest::{fixture, rstest};
use symfony_config::FileLocator;
use symfony_config::loader::LoaderInterface;
use symfony_dependency_injection::loader::{
    PhpFile, PhpFileLoader, Returned, YamlFileLoader, from_config_error, lock, shared,
};
use symfony_dependency_injection::{ContainerBuilder, ParameterBag};
use twig_tailwind_extra::bundle::tales_from_a_dev_twig_extra_tailwind_extension::TalesFromADevTwigExtraTailwindExtension;
use twig_tailwind_extra::tailwind_extension::CLASS as TAILWIND_EXTENSION;
use twig_tailwind_extra::tailwind_runtime::RUNTIME_CLASS as TAILWIND_RUNTIME;

/// `__DIR__`.
const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");

/// `__DIR__.'/Fixtures/php'`, embedded.
const PHP_FIXTURES: &str = "tales-from-a-dev/twig-tailwind-extra/tests/Bridge/Symfony/Bundle/DependencyInjection/Fixtures/php";

/// `createContainer()`.
#[fixture]
fn container() -> ContainerBuilder {
    let parameters = php_array![
        "kernel.cache_dir" => DIR,
        "kernel.build_dir" => DIR,
        "kernel.project_dir" => DIR,
        "kernel.charset" => "UTF-8",
        "kernel.debug" => false,
    ];
    let mut container =
        ContainerBuilder::with_parameter_bag(ParameterBag::new(&parameters).unwrap());
    container.register_extension(Arc::new(TalesFromADevTwigExtraTailwindExtension::new()));
    container
}

/// `compileContainer($container)`.
fn compile_container(container: &mut ContainerBuilder) {
    let config = container.get_compiler_pass_config();
    config.set_optimization_passes(Vec::new());
    config.set_removing_passes(Vec::new());
    config.set_after_removing_passes(Vec::new());
    container.compile(false).unwrap();
}

/// Fixtures/php/additional-configuration.php.
fn additional_configuration_php() -> PhpFile {
    PhpFile::new(|scope| {
        lock(scope.container).load_from_extension(
            "tales_from_a_dev_twig_extra_tailwind",
            Some(php_array![
                "tailwind_merge" => php_array![
                    "additional_configuration" => php_array![
                        "prefix" => "tw",
                        "theme" => PhpArray::new(),
                        "classGroups" => php_array![
                            "fooKey" => php_array!["otherKey"],
                            "otherKey" => php_array!["fooKey", "fooKey2"],
                        ],
                        "conflictingClassGroups" => php_array![
                            "fooKey" => php_array!["otherKey"],
                            "otherKey" => php_array!["fooKey", "fooKey2"],
                        ],
                    ],
                ],
            ]),
        )?;
        Ok(Returned::Nothing)
    })
}

/// `loadFromFile($container, $file, $format)`.
fn load_from_file(container: ContainerBuilder, file: &str, format: &str) -> ContainerBuilder {
    let shared = shared(container);
    let resource = Value::from(format!("{file}.{format}"));
    let result = match format {
        "php" => {
            let dir = embedded::embed(PHP_FIXTURES, b"");
            let loader = PhpFileLoader::new(
                shared.clone(),
                Arc::new(FileLocator::new([dir.as_bytes()])),
                None,
                false,
            );
            loader.register(
                &embedded::embed(&format!("{PHP_FIXTURES}/additional-configuration.php"), b""),
                additional_configuration_php(),
            );
            loader.load(&resource, None)
        }
        "yml" => YamlFileLoader::new(
            shared.clone(),
            Arc::new(FileLocator::new([format!("{DIR}/Fixtures/yml")])),
            None,
            false,
        )
        .load(&resource, None),
        _ => unreachable!(),
    };
    result.map_err(|e| from_config_error(&e)).unwrap();
    Arc::try_unwrap(shared)
        .unwrap_or_else(|_| panic!("the only reference"))
        .into_inner()
        .unwrap()
}

/// The class of a definition.
fn class(container: &ContainerBuilder, id: &str) -> Option<String> {
    container.get_definition(id).unwrap().class()
}

/// The runtime's first argument.
fn additional_configuration(container: &ContainerBuilder) -> Value {
    container
        .get_definition("twig.runtime.tailwind")
        .unwrap()
        .argument(0)
        .unwrap()
}

#[rstest]
fn testDefaultConfiguration(mut container: ContainerBuilder) {
    container
        .load_from_extension("tales_from_a_dev_twig_extra_tailwind", None)
        .unwrap();
    compile_container(&mut container);

    assert_eq!(
        Some(TAILWIND_EXTENSION.to_owned()),
        class(&container, "twig.extension.tailwind")
    );
    assert_eq!(
        Some(TAILWIND_RUNTIME.to_owned()),
        class(&container, "twig.runtime.tailwind")
    );
    // assertEmpty(): empty().
    assert!(!additional_configuration(&container).is_truthy());
}

#[rstest]
#[case::_0("php")]
#[case::_1("yml")]
fn testAdditionalConfiguration(container: ContainerBuilder, #[case] file_format: &str) {
    let mut container = load_from_file(container, "additional-configuration", file_format);
    compile_container(&mut container);

    assert_eq!(
        Some(TAILWIND_EXTENSION.to_owned()),
        class(&container, "twig.extension.tailwind")
    );
    assert_eq!(
        Some(TAILWIND_RUNTIME.to_owned()),
        class(&container, "twig.runtime.tailwind")
    );
    assert_eq!(
        Value::Array(php_array![
            "prefix" => "tw",
            "theme" => PhpArray::new(),
            "classGroups" => php_array![
                "fooKey" => php_array!["otherKey"],
                "otherKey" => php_array!["fooKey", "fooKey2"],
            ],
            "conflictingClassGroups" => php_array![
                "fooKey" => php_array!["otherKey"],
                "otherKey" => php_array!["fooKey", "fooKey2"],
            ],
        ]),
        additional_configuration(&container)
    );
}
