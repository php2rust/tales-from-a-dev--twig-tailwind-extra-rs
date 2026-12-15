<?php
// The Twig fixtures of tales-from-a-dev/twig-tailwind-extra
// (tests/Fixtures/**/*.test), run as tests/IntegrationTest.php runs them
// (Twig\Test\IntegrationTestCase with TailwindExtension, HtmlExtension and
// a runtime loader that makes `new TailwindRuntime()`): per case, the
// templates, the --DATA-- context as a typed tree, and the trimmed output
// or the exception. Strings are base64.
//
// Output: crates/twig-tailwind-extra/tests/data/fixtures.json
// (scripts/record.sh fixtures).

declare(strict_types=1);

require '/oracle/vendor/autoload.php';

use TalesFromADev\Twig\Extra\Tailwind\TailwindExtension;
use TalesFromADev\Twig\Extra\Tailwind\TailwindRuntime;
use Twig\Environment;
use Twig\Extra\Html\HtmlExtension;
use Twig\Loader\ArrayLoader;
use Twig\RuntimeLoader\RuntimeLoaderInterface;

// A value as a typed tree: ["n"], ["b", bool], ["i", int], ["f", repr],
// ["s", base64], ["a", [[key, value], ...]] with int keys or ["s", base64]
// keys, ["o", class] for an object.
function typed($value)
{
    if (null === $value) {
        return ['n'];
    }
    if (is_bool($value)) {
        return ['b', $value];
    }
    if (is_int($value)) {
        return ['i', $value];
    }
    if (is_float($value)) {
        return ['f', var_export($value, true)];
    }
    if (is_string($value)) {
        return ['s', base64_encode($value)];
    }
    if (is_array($value)) {
        $pairs = [];
        foreach ($value as $k => $v) {
            $pairs[] = [is_int($k) ? $k : ['s', base64_encode($k)], typed($v)];
        }

        return ['a', $pairs];
    }

    return ['o', get_debug_type($value)];
}

function parse_templates(string $test): array
{
    $templates = [];
    preg_match_all('/--TEMPLATE(?:\((.*?)\))?--(.*?)(?=\-\-TEMPLATE|$)/s', $test, $matches, \PREG_SET_ORDER);
    foreach ($matches as $match) {
        $templates[$match[1] ?: 'index.twig'] = $match[2];
    }

    return $templates;
}

$fixtures = '/work/upstream/tales-from-a-dev/twig-tailwind-extra/tests/Fixtures';
$files = new RecursiveIteratorIterator(new RecursiveDirectoryIterator($fixtures, FilesystemIterator::SKIP_DOTS));
$paths = [];
foreach ($files as $file) {
    if (str_ends_with($file->getPathname(), '.test')) {
        $paths[] = $file->getPathname();
    }
}
sort($paths);

$out = ['fixtures' => []];
$problems = [];
foreach ($paths as $path) {
    $relative = substr($path, strlen($fixtures) + 1);
    $test = file_get_contents($path);
    if (!preg_match('/--TEST--\s*(.*?)\s*(?:--CONDITION--\s*(.*))?\s*(?:--DEPRECATION--\s*(.*?))?\s*((?:--TEMPLATE(?:\(.*?\))?--(?:.*?))+)--DATA--.*?--EXPECT--.*/s', $test, $match)) {
        $problems[] = "$relative: not an output test";
        continue;
    }
    $sources = parse_templates($match[4]);
    preg_match_all('/--DATA--(.*?)(?:--CONFIG--(.*?))?--EXPECT--(.*?)(?=\-\-DATA\-\-|$)/s', $test, $outputs, \PREG_SET_ORDER);
    foreach ($outputs as $i => $case) {
        $config = array_merge(['cache' => false, 'strict_variables' => true], ($case[2] ?? null) ? eval($case[2].';') : []);
        $templates = [];
        foreach ($sources as $name => $source) {
            $templates[$name] = $source.str_repeat(' ', $i);
        }
        $twig = new Environment(new ArrayLoader($templates), $config);
        $twig->addGlobal('global', 'global');
        $twig->addRuntimeLoader(new class implements RuntimeLoaderInterface {
            public function load($class): ?TailwindRuntime
            {
                return TailwindRuntime::class === $class ? new TailwindRuntime() : null;
            }
        });
        $twig->addExtension(new TailwindExtension());
        $twig->addExtension(new HtmlExtension());
        $data = eval($case[1].';');
        $record = [
            'file' => $relative,
            'case' => $i,
            'templates' => array_map(fn ($name) => [base64_encode($name), base64_encode($templates[$name])], array_keys($templates)),
            'data' => typed($data),
        ];
        try {
            $output = trim($twig->load('index.twig')->render($data), "\n ");
            $record['output'] = base64_encode($output);
            if (trim($case[3], "\n ") !== $output) {
                $problems[] = "$relative #$i: output differs from --EXPECT--";
            }
        } catch (\Exception $e) {
            $record['error'] = base64_encode(sprintf('%s: %s', $e::class, $e->getMessage()));
            $problems[] = "$relative #$i: ".$e->getMessage();
        }
        $out['fixtures'][] = $record;
    }
}
if ($problems) {
    fwrite(\STDERR, implode("\n", $problems)."\n");
    exit(1);
}

echo json_encode($out, \JSON_UNESCAPED_SLASHES | \JSON_PRETTY_PRINT | \JSON_THROW_ON_ERROR), "\n";
