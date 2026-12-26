# Differences from PHP

This is the complete list of the known differences between
`php2rs-tales-from-a-dev-twig-tailwind-extra` and `tales-from-a-dev/twig-tailwind-extra` 1.5.0.
Each one has its reason, and the test that fixes the behaviour of the port. The port also has the
differences of the crates that it uses (Twig, tailwind-merge-php and the Symfony components).

Review: tests and source compared with the PHP source on 2026-12-26
(`parity/ported-test-audit.tsv`).
Approved by the owner on 2026-12-26.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `TailwindClassList::__toString()` throws the exception of the merger, for example for a class that is an object. | It gives an empty string. `getValue()` gives the exception. | The string conversion of a PHP object in Rust cannot fail. | `tailwind_class_list_test.rs::a_class_that_is_not_a_string_is_a_type_error` |
| 2 | An exception of the cache keeps its class. | Its class is `Psr\SimpleCache\CacheException`; the message is the same. | The cache trait of Rust does not give a PHP class name. | None |
| 3 | One runtime object has all calls. | Each thread has its own Twig environment and its own runtime value. All of them use one merger and one cache pool. | A Twig environment in Rust is for one thread. | `tales_from_a_dev_twig_extra_tailwind_extension_test.rs` |
| 4 | The container makes the two services from their class names. | A program must call `bundle::service_objects::register_classes()` first. | Rust cannot make an object from a class name. | None |
