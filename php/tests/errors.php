<?php

declare(strict_types=1);

// The error detail of the C library reaches the exception; callbacks and empty inputs work.

require __DIR__ . '/bootstrap.php';

use RiceMath\Verify\ErrorKind;
use RiceMath\Verify\Tolerance;
use RiceMath\Verify\Verify;
use RiceMath\Verify\VerifyException;

function caught(callable $call): VerifyException
{
    try {
        $call();
    } catch (VerifyException $e) {
        return $e;
    }
    fail('no exception');
}

$e = caught(static fn () => Verify::relError(0.0, 1.0));
expectSame(ErrorKind::InvalidInput, $e->kind, 'kind');
expectSame('expected', $e->field, 'field');
expectSame(1, $e->fullCode & 255, 'code kind');
expectSame(1, $e->fullCode >> 8, 'code position');
expect($e->reason !== '' && str_contains($e->getMessage(), 'InvalidInput'), 'reason in the message');

$e = caught(static fn () => Verify::parseF64('abc'));
expectSame('text', $e->field, 'parse field');

$e = caught(static fn () => Verify::parseTable("a\ta\n1\t2\n"));
expectSame(ErrorKind::Format, $e->kind, 'format kind');
expect($e->index > 0, 'format error has a line number');
expect(($e->set & 4) !== 0, 'index presence bit');

$e = caught(static fn () => Verify::readFile('/nonexistent/path/for/the/test'));
expectSame(ErrorKind::Io, $e->kind, 'io kind');

$e = caught(static fn () => Verify::check(Tolerance::absRel(-1.0, 0.0), 1.0, 1.0));
expectSame('abs', $e->field, 'tolerance field');

// A throw in a writer callback stops the writer and arrives here unchanged.
$marker = new LogicException('stop');
$thrown = null;
try {
    Verify::writeReprF64(static function (string $chunk) use ($marker): void {
        throw $marker;
    }, 0.1);
} catch (LogicException $x) {
    $thrown = $x;
}
expect($thrown === $marker, 'writer exception is thrown again');

// Empty inputs and text with multibyte characters.
expectSame(['a', 'é'], Verify::list('a;é', ';'), 'list with multibyte text');
expectSame(0.0, Verify::l2Norm([0.0]), 'norm of zero');
expect(Verify::ulpDistance(NAN, 1.0) === null, 'no distance for NaN');
$wide = Verify::ulpDistance(-1.7976931348623157e308, 1.7976931348623157e308);
expect($wide !== null && $wide < 0 && strlen(sprintf('%u', $wide)) === 20, 'a distance above 2^63 prints as unsigned');
expectSame(ErrorKind::Panic, ErrorKind::fromCode(6), 'fromCode');
expectSame(ErrorKind::UnknownError, ErrorKind::fromCode(99), 'fromCode unknown');
echo "errors: ok\n";
