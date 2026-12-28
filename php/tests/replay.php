<?php

declare(strict_types=1);

// Replay the oracle tables that the Java replay test reads, at the same bounds.

require __DIR__ . '/bootstrap.php';

use RiceMath\Verify\Axis;
use RiceMath\Verify\Score;
use RiceMath\Verify\ScoreCase;
use RiceMath\Verify\Tolerance;
use RiceMath\Verify\Verify;
use RiceMath\Verify\VerifyException;

const CLASSES = ['nan', '-inf', '-normal', '-subnormal', '-zero', '+zero', '+subnormal', '+normal', '+inf'];

function unescape(string $s): string
{
    return preg_replace_callback('/\\\\(.)/s', static fn (array $m): string => match ($m[1]) {
        'n' => "\n", 't' => "\t", 'r' => "\r", default => $m[1],
    }, $s) ?? $s;
}

/** Read a bit pattern: 0x plus 8 hex digits is a float, 0x plus 16 is a double. */
function real(string $s): float
{
    if (strlen($s) === 10) {
        return unpack('g', pack('V', hexdec(substr($s, 2))))[1];
    }
    $bits = (hexdec(substr($s, 2, 8)) << 32) | hexdec(substr($s, 10, 8));
    return unpack('E', pack('J', $bits))[1];
}

function u64(string $s): int
{
    $lo = 0;
    $hi = 0;
    foreach (str_split($s) as $ch) {
        $lo = $lo * 10 + (int) $ch;
        $carry = $lo >> 32;
        $lo &= 0xFFFFFFFF;
        $hi = ($hi * 10 + $carry) & 0xFFFFFFFF;
    }
    return ($hi << 32) | $lo;
}

function decimal(string $s): float
{
    return match (strtolower($s)) {
        'nan' => NAN, 'inf', 'infinity', '+inf' => INF, '-inf', '-infinity' => -INF, default => (float) $s,
    };
}

function tolerance(string $s): Tolerance
{
    $t = explode(':', $s);
    return $t[0] === 'ulps' ? Tolerance::ulps(u64($t[1])) : Tolerance::absRel(real($t[1]), real($t[2]));
}

/** @return list<float> */
function vector(string $s): array
{
    return $s === '-' ? [] : array_map(real(...), explode(',', $s));
}

function score(string $data): Score
{
    $parts = explode('|', $data);
    $tiers = array_map(tolerance(...), explode(',', $parts[0]));
    $axis = explode(',', $parts[1]);
    $cases = [];
    if ($parts[2] !== '-') {
        foreach (explode(',', $parts[2]) as $c) {
            $f = explode(':', $c);
            $cases[] = new ScoreCase((int) $f[0], real($f[1]), real($f[2]), real($f[3]));
        }
    }
    return new Score($tiers, $axis[0] === 'linear' ? 0 : 1, real($axis[1]), real($axis[2]), $cases);
}

function collect(callable $call): string
{
    $out = '';
    $call(static function (string $chunk) use (&$out): void {
        $out .= $chunk;
    });
    return $out;
}

function replayRow(array $r): mixed
{
    $f = $r[0];
    $narrow = $r[1] === 'f32';
    $arg = unescape($r[2]);
    $a = explode(',', $arg);
    $n = $narrow ? 'F32' : '';
    switch ($f) {
        case 'class':
            return CLASSES[$narrow ? Verify::classifyF32(real($arg)) : Verify::classify(real($arg))];
        case 'ulp_distance':
            $d = $narrow ? Verify::ulpDistanceF32(real($a[0]), real($a[1])) : Verify::ulpDistance(real($a[0]), real($a[1]));
            return $d === null ? 'none' : sprintf('%u', $d);
        case 'ulp_size':
            return $narrow ? Verify::ulpSizeF32(real($a[0])) : Verify::ulpSize(real($a[0]));
        case 'abs_error':
            return $narrow ? Verify::absErrorF32(real($a[0]), real($a[1])) : Verify::absError(real($a[0]), real($a[1]));
        case 'rel_error':
            return $narrow ? Verify::relErrorF32(real($a[0]), real($a[1])) : Verify::relError(real($a[0]), real($a[1]));
        case 'ulp_error':
            return $narrow ? Verify::ulpErrorF32(real($a[0]), real($a[1])) : Verify::ulpError(real($a[0]), real($a[1]));
        case 'class_match':
            $m = $narrow ? Verify::classMatchF32(real($a[0]), real($a[1])) : Verify::classMatch(real($a[0]), real($a[1]));
            return $m ? 'true' : 'false';
        case 'check':
            $m = $narrow ? Verify::checkF32(tolerance($a[0]), real($a[1]), real($a[2])) : Verify::check(tolerance($a[0]), real($a[1]), real($a[2]));
            return $m ? 'true' : 'false';
        case 'first_passing':
            $k = count($a) - 2;
            $tiers = array_map(tolerance(...), array_slice($a, 0, $k));
            $t = $narrow ? Verify::firstPassingF32($tiers, real($a[$k]), real($a[$k + 1])) : Verify::firstPassing($tiers, real($a[$k]), real($a[$k + 1]));
            return $t->present ? (string) $t->value : 'none';
        case 'x_bin':
            $b = Verify::xBin(new Axis($a[0] === 'linear' ? 0 : 1, real($a[1]), real($a[2])), (int) $a[3], real($a[4]));
            return match ($b->kind) { 0 => 'bin:' . $b->index, 1 => 'under', 2 => 'over', default => 'nan' };
        case 'error_bin':
            return (string) Verify::errorBin((int) $a[0], $a[1] === 'none' ? null : u64($a[1]));
        case 'parse_f64':
            return Verify::parseF64($arg);
        case 'parse_f32':
            return Verify::parseF32($arg);
        case 'parse_expect':
            $e = Verify::parseExpect($arg);
            return match ($e->kind) { 0 => 'value', 1 => 'NoValue', 2 => 'InvalidInput:' . $e->name, 3 => 'Format:' . $e->line, default => 'Io' };
        case 'list':
            $items = Verify::list(substr($arg, 2), $arg[0]);
            return count($items) . ':' . implode('|', $items);
        case 'parse_table':
            return Verify::parseTable($arg);
        case 'read_file':
            $text = Verify::readFile($arg);
            return 'bytes=' . strlen($text) . ';lines=' . substr_count($text, "\n");
        case 'write_repr_f64':
            return collect(static fn (callable $w) => Verify::writeReprF64($w, real($arg)));
        case 'l2_norm':
            return $narrow ? Verify::l2NormF32(vector($arg)) : Verify::l2Norm(vector($arg));
        case 'rel_l2_error':
        case 'rel_max_error':
        case 'max_abs_error':
            [$x, $y] = array_map(vector(...), explode('|', $arg));
            $name = lcfirst(str_replace('_', '', ucwords($f, '_'))) . $n;
            return Verify::$name($x, $y);
        case 'write_summary':
            return collect(static fn (callable $w) => $narrow ? Verify::writeSummaryF32($w, score($arg)) : Verify::writeSummary($w, score($arg)));
        case 'write_markdown':
            $at = strpos($arg, '|');
            $title = substr($arg, 0, $at);
            $sc = score(substr($arg, $at + 1));
            return collect(static fn (callable $w) => $narrow ? Verify::writeMarkdownF32($w, $title, $sc) : Verify::writeMarkdown($w, $title, $sc));
    }
    throw new LogicException("unhandled function $f");
}

function sameValue(float $got, string $expected): bool
{
    if ($expected === 'nan') {
        return is_nan($got);
    }
    if (strlen($expected) === 10) {
        return pack('g', $got) === pack('V', hexdec(substr($expected, 2)));
    }
    return pack('E', $got) === pack('E', real($expected));
}

function same(mixed $got, string $expected): bool
{
    if ($got instanceof RiceMath\Verify\Table) {
        return str_starts_with($expected, "columns=$got->columns;header=$got->header;records=$got->records");
    }
    if ($got instanceof RiceMath\Verify\AbsMaximum) {
        [$value, $index] = explode('@', $expected);
        return sameValue($got->value, $value) && $got->index === (int) $index;
    }
    if (is_float($got)) {
        return sameValue($got, $expected);
    }
    return (string) $got === $expected;
}

function errorText(VerifyException $e): string
{
    return match ($e->kind) {
        RiceMath\Verify\ErrorKind::InvalidInput => 'InvalidInput:' . $e->field,
        RiceMath\Verify\ErrorKind::NoValue => 'NoValue',
        RiceMath\Verify\ErrorKind::Format => 'Format:' . $e->index,
        RiceMath\Verify\ErrorKind::Io => 'Io',
        default => $e->kind->name,
    };
}

$count = 0;
$seen = [];
foreach (['exact.tsv', 'values.tsv'] as $file) {
    $lines = file(REPO_ROOT . '/tests/fixtures/' . $file, FILE_IGNORE_NEW_LINES);
    expect($lines !== false, "cannot read $file");
    foreach ($lines as $number => $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
            continue;
        }
        $r = explode("\t", $line);
        $where = $file . ':' . ($number + 1) . ' ' . $r[0];
        $seen[$r[0]] = true;
        try {
            $got = replayRow($r);
        } catch (VerifyException $e) {
            expectSame($r[3], errorText($e), $where . ' error');
            $count++;
            continue;
        }
        expectSame('-', $r[3], "$where expected the failure {$r[3]}");
        if ($file === 'exact.tsv') {
            expect(same($got, unescape($r[4])), "$where: got " . var_export($got instanceof RiceMath\Verify\Table ? $got->columns : $got, true) . ", expected {$r[4]}");
        } else {
            $y = (float) $got;
            $oracle = decimal($r[4]);
            $narrow = $r[1] === 'f32' && $r[0] !== 'ulp_error';
            $eps = $narrow ? 2.0 ** -23 : 2.0 ** -52;
            $least = $narrow ? 2.0 ** -126 : 2.2250738585072014E-308;
            $bound = (float) $r[5] * ($eps * abs($oracle) + $least);
            expect(abs($y - $oracle) <= $bound, "$where: $y != $oracle, bound $bound");
            if ($r[6] !== '-') {
                $x = decimal($r[6]);
                expect(abs($y - $x) <= $bound + abs($x - $oracle), "$where: second route");
            }
        }
        $count++;
    }
}
expect($count >= 7000, "missing replay rows: $count");
$wrapped = [];
foreach (headerFunctions() as $name) {
    $base = preg_replace('/^rm_verify_|_f32$/', '', $name) ?? $name;
    $wrapped[$base] = true;
}
foreach (array_keys($wrapped) as $base) {
    $key = $base === 'write_repr_f64' ? 'write_repr_f64' : $base;
    if (!isset($seen[$key]) && !isset($seen[$key . '_f64'])) {
        echo "no replay data: $base: no row of this function in tests/fixtures/exact.tsv or values.tsv (see coverage.php for its checks)\n";
    }
}
echo "PHP oracle replay: $count rows passed\n";
