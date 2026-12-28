<?php

declare(strict_types=1);

// The page php/README.md: no preparation marker, every C function named, and the example runs
// and prints the output that the page shows.

require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
expect(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says that the package is in preparation');
foreach (['Maven Central', 'Packagist', 'NuGet'] as $word) {
    foreach (explode("\n", $page) as $line) {
        expect(!str_contains($line, $word) || str_contains($line, 'not on'), "the page names $word");
    }
}
expect(str_contains($page, "\n## Release notes"), 'no release notes');
expect(str_contains($page, 'ffi.enable') && str_contains($page, 'opcache.preload'), 'the page does not explain ffi.enable and preload');
expect(!str_contains($page, 'composer require ricemath/'), 'the page has a composer require line');

foreach (headerFunctions() as $name) {
    expect(str_contains($page, '`' . $name . '`'), "the page has no table line for $name");
}

$start = strpos($page, "\n## Example");
expect($start !== false, 'no example section');
preg_match('/```php\n(.*?)```/s', $page, $code, 0, $start);
preg_match('/\nOutput:\n\n```text\n(.*?)```/s', $page, $output, 0, $start);
expect(isset($code[1], $output[1]), 'no example or no output on the page');

// The page loads the package through Composer; the test loads it from the source folder.
$line = "require __DIR__ . '/vendor/autoload.php';";
expect(str_contains($code[1], $line), 'the example does not load vendor/autoload.php');
$program = str_replace($line, "require '" . dirname(__DIR__) . "/src/autoload.php';", $code[1]);
$dir = REPO_ROOT . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$file = $dir . '/example.php';
file_put_contents($file, $program);
$command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1';
$actual = (string) shell_exec($command);
expectSame($output[1], $actual, 'the example prints another output than the page');
echo "page: ok\n";
