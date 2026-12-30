<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-tales-from-a-dev-twig-tailwind-extra

Private workspace crate (library name `twig_tailwind_extra`): a port of
[tales-from-a-dev/twig-tailwind-extra](https://github.com/tales-from-a-dev/twig-tailwind-extra)
1.5.0 (`0474fe3b`), the Twig extension with the `tailwind_merge` and
`tailwind_classes` filters and its Symfony bundle. It runs on php2rust's
Twig (php2rust/twigphp--Twig-rs) and the tailwind-merge-php port
(php2rust/tales-from-a-dev--tailwind-merge-php-rs). This port is MIT;
the upstream notice (MIT, Tales from a Dev) is in [LICENSE-UPSTREAM](https://github.com/php2rust/tales-from-a-dev--twig-tailwind-extra-rs/blob/main/LICENSE-UPSTREAM).
Unofficial, not affiliated with or endorsed by the upstream authors or
Tailwind Labs.

Each PHP file ported adds a row here; nothing outside this table is
claimed. The per-test status is in
`parity/tales-from-a-dev/twig-tailwind-extra.tsv` (14 of 15 ported, 1
not applicable: `testLegacyIntegration`, as there is no `.legacy.test`
fixture).

| Contract | Source | Evidence |
|---|---|---|
| `TailwindRuntime`: `merge()` and `classes()` on one merger with the additional configuration and a PSR-16 pool (a `FilesystemAdapter` by default); the filters' argument types and `TypeError` texts | `src/TailwindRuntime.php` | FunctionalTest (all), TailwindClassListTest::testRuntimeClassesFactory |
| `TailwindClassList`: the lazy class list, `getValue()`, `__toString()`, `mergeInto()`, `appendFrom()`; the html-extra `AttributeValueInterface` and `MergeableInterface` that `html_attr` uses | `src/TailwindClassList.php` | TailwindClassListTest (all) |
| `TailwindExtension`: the `tailwind_merge` and `tailwind_classes` filters | `src/TailwindExtension.php` | IntegrationTest::testIntegration: both fixtures, output recorded from PHP |
| The bundle: its extension, the `tales_from_a_dev_twig_extra_tailwind` configuration tree and the services of `tailwind.php` (`cache.twig.tailwind`, `twig.extension.tailwind`, `twig.runtime.tailwind`) | `src/Bridge/Symfony/Bundle/**` | TalesFromADevTwigExtraTailwindExtensionTest (all, `php` and `yml`) |

## Differences

See [docs/differences.md](https://github.com/php2rust/tales-from-a-dev--twig-tailwind-extra-rs/blob/main/docs/differences.md).

## Tests

The integration fixtures are recorded from PHP
(`scripts/record.sh fixtures` -> `tests/data/fixtures.json`) and compiled
by `build.rs`.
