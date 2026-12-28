<?php

declare(strict_types=1);

// Every C function of the headers needs a call in php/src/ or a line in php/not-in-this-package.tsv.

require __DIR__ . '/bootstrap.php';

use RiceMath\Verify\ErrorKind;
use RiceMath\Verify\Tolerance;
use RiceMath\Verify\Verify;
use RiceMath\Verify\Axis;
use RiceMath\Verify\HistCase;

/**
 * @param list<string> $names
 * @param array<string, string> $excluded
 * @return list<string> names with no call and no reason
 */
function uncovered(array $names, string $source, array $excluded): array
{
    $missing = [];
    foreach ($names as $name) {
        $called = str_contains($source, "'" . $name . "'") || str_contains($source, '->' . $name . '(');
        if (!$called && !isset($excluded[$name])) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$names = headerFunctions();
expect($names !== [], 'the headers have no function: the coverage test cannot run');
$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$excluded = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line, 2);
    expect(count($parts) === 2 && trim($parts[1]) !== '', "line without a reason: $line");
    expect(in_array($parts[0], $names, true), "not-in-this-package.tsv names an unknown function: {$parts[0]}");
    $excluded[$parts[0]] = $parts[1];
}
$missing = uncovered($names, $source, $excluded);
expect($missing === [], 'no PHP call and no reason for: ' . implode(', ', $missing));

// The check itself must fail on a function with no call and no reason, and name it.
$probe = uncovered([...$names, 'rm_verify_probe_without_call'], $source, $excluded);
expectSame(['rm_verify_probe_without_call'], $probe, 'the coverage check does not name a missing function');
expectSame([], uncovered(['rm_verify_probe_without_call'], $source, ['rm_verify_probe_without_call' => 'x']), 'a reason line is not accepted');

// Calls that no replay row reaches: simple values that follow from the definitions.
expectSame(7.0, Verify::l1Norm([3.0, -4.0]), 'l1Norm');
expectSame(7.0, Verify::l1NormF32([3.0, -4.0]), 'l1NormF32');
expect(abs(Verify::relL1Error([1.0, 2.0], [1.0, 3.0]) - 1.0 / 3.0) < 1e-15, 'relL1Error');
expectSame(1, Verify::maxUlpDistance([1.0], [1.0000000000000002])->value, 'maxUlpDistance');
expectSame(0, Verify::maxUlpDistance([1.0, 2.0], [1.0000000000000002, 2.0])->index, 'maxUlpDistance index');
expectSame(1.0, Verify::signedUlpError(1.0, 1.0000000000000002), 'signedUlpError');
expectSame(0.0, Verify::maxUlpError([1.0], [1.0])->value, 'maxUlpError');
expectSame(0.5, Verify::minAbs(1.0, 1.5), 'minAbs');
expectSame(0.5, Verify::minRel(2.0, 3.0), 'minRel');
$growth = Verify::growthFit([1.0, 2.0, 4.0, 8.0], [1.0, 2.0, 4.0, 8.0]);
expect(abs($growth->exponent - 1.0) < 1e-12 && abs($growth->intercept) < 1e-12, 'growthFit');
$axis = new Axis(0, 0.0, 1.0);
$cases = [new HistCase(0.1, 0, true), new HistCase(0.5, 3, true), new HistCase(2.0, 0, false)];
expectSame(3, Verify::histogramTotal($axis, $cases), 'histogramTotal');
expectSame(5, array_sum(Verify::mergeHistograms($axis, $cases, $axis, [new HistCase(0.2, 1, true), new HistCase(0.3, 1, true)])), 'mergeHistograms');
expect(Verify::errorQuantile($axis, $cases, 1, 2)->present, 'errorQuantile');
expect(Verify::check(Tolerance::ulps(1), 1.0, 1.0000000000000002), 'check ulps');
expectSame(ErrorKind::InvalidInput, Verify::errorKind(1 | (2 << 8)), 'errorKind');
expectSame('invalid_input', strtolower(preg_replace('/(?<!^)[A-Z]/', '_$0', ErrorKind::InvalidInput->name) ?? ''), 'kind name style');
expect(Verify::errorKindName(0) !== '', 'errorKindName');
expect(preg_match('/^\d+\.\d+\.\d+/', Verify::version()) === 1, 'version');
echo 'coverage: ' . count($names) . " C functions, " . count($excluded) . " listed as not in this package\n";
