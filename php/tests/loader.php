<?php

declare(strict_types=1);

// Loader order: RICEMATH_VERIFY_LIB, php/lib/, system search. The exception names what was tried.

require __DIR__ . '/bootstrap.php';

use RiceMath\Verify\ErrorKind;
use RiceMath\Verify\Library;
use RiceMath\Verify\Verify;
use RiceMath\Verify\VerifyException;

$good = getenv('RICEMATH_VERIFY_LIB');
expect($good !== false && $good !== '', 'the loader test needs RICEMATH_VERIFY_LIB');
$candidates = Library::candidates();
expectSame($good, $candidates[0], 'first candidate is RICEMATH_VERIFY_LIB');
expect(str_ends_with($candidates[1], 'php/lib/' . Library::fileName()), 'second candidate is php/lib/');
expectSame(Library::fileName(), $candidates[2], 'third candidate is the system search');

// A wrong path with no other library: the error lists each place in order.
Library::reset();
putenv('RICEMATH_VERIFY_LIB=/nonexistent/dir/' . Library::fileName());
try {
    Verify::version();
    fail('the loader accepted a wrong path');
} catch (VerifyException $e) {
    expectSame(ErrorKind::Load, $e->kind, 'load kind');
    $text = $e->reason;
    $first = strpos($text, '/nonexistent/dir/');
    $second = strpos($text, 'php/lib/');
    expect($first !== false && $second !== false && $first < $second, 'the message names the places in order');
    expect(str_contains($text, 'RICEMATH_VERIFY_LIB'), 'the message names the variable');
}

// A good path loads again after the reset.
Library::reset();
putenv('RICEMATH_VERIFY_LIB=' . $good);
expect(Verify::version() !== '', 'the library loads from RICEMATH_VERIFY_LIB');
echo "loader: ok\n";
