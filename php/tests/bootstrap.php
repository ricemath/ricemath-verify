<?php

declare(strict_types=1);

// Shared by the test programs: report all errors as failures, load the package, count checks.

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $level, $file, $line);
});

require_once dirname(__DIR__) . '/src/autoload.php';

const REPO_ROOT = __DIR__ . '/../..';

function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

function expect(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

function expectSame(mixed $expected, mixed $actual, string $message): void
{
    if ($expected !== $actual) {
        fail($message . ': expected ' . var_export($expected, true) . ', got ' . var_export($actual, true));
    }
}

/** Return the names of the C functions in the headers, read now. */
function headerFunctions(): array
{
    $text = (string) file_get_contents(REPO_ROOT . '/capi/include/ricemath_verify.h');
    preg_match_all('/\b(rm_verify_[a-z0-9_]+)\s*\(/', $text, $found);
    return array_values(array_unique($found[1]));
}
