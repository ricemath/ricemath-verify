<?php

declare(strict_types=1);

namespace RiceMath\Verify;

use FFI\CData;

/**
 * Static calls over the C library. A name with the suffix F32 calls the C function for float.
 * A C u64 is a PHP int with the same 64 bits: print it with sprintf('%u').
 */
final class Verify
{
    // ---- helpers -------------------------------------------------------------------------

    private static function ffi(): \FFI
    {
        return Library::ffi();
    }

    private static function detail(): CData
    {
        return self::ffi()->new('RmVerifyErrorDetail');
    }

    private static function fail(int $code, CData $detail): never
    {
        $kind = ErrorKind::fromCode($code);
        throw new VerifyException(
            $kind,
            \FFI::string($detail->reason),
            \FFI::string($detail->field),
            $code,
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
        );
    }

    /** Call a C function whose last two parameters are out and detail; return out. */
    private static function run(string $name, string $outType, mixed ...$args): CData
    {
        $ffi = self::ffi();
        $out = $ffi->new($outType);
        $detail = self::detail();
        $code = $ffi->{$name}(...[...$args, \FFI::addr($out), \FFI::addr($detail)]);
        if ($code !== 0) {
            self::fail($code, $detail);
        }
        return $out;
    }

    private static function scalar(string $name, string $type, mixed ...$args): int|float
    {
        return self::run($name, $type, ...$args)->cdata;
    }

    /**
     * @param list<int|float> $values
     */
    private static function vec(string $type, array $values): CData
    {
        $array = self::ffi()->new($type . '[' . max(1, count($values)) . ']');
        $i = 0;
        foreach ($values as $value) {
            $array[$i++] = $value;
        }
        return $array;
    }

    /** Copy a string to a byte array; return the array. */
    private static function bytes(string $text): CData
    {
        $length = strlen($text);
        $buffer = self::ffi()->new('uint8_t[' . max(1, $length) . ']');
        if ($length > 0) {
            \FFI::memcpy($buffer, $text, $length);
        }
        return $buffer;
    }

    private static function toleranceData(Tolerance $t, bool $narrow): CData
    {
        $data = self::ffi()->new($narrow ? 'RmVerifyTolerance_f32' : 'RmVerifyTolerance');
        self::fillTolerance($data, $t);
        return $data;
    }

    private static function fillTolerance(CData $data, Tolerance $t): void
    {
        $data->kind = $t->kind;
        $data->abs = $t->abs;
        $data->rel = $t->rel;
        $data->ulps = $t->ulps;
    }

    /** @param list<Tolerance> $tiers */
    private static function toleranceArray(array $tiers, bool $narrow): CData
    {
        $type = $narrow ? 'RmVerifyTolerance_f32' : 'RmVerifyTolerance';
        $array = self::ffi()->new($type . '[' . max(1, count($tiers)) . ']');
        foreach ($tiers as $i => $tier) {
            self::fillTolerance($array[$i], $tier);
        }
        return $array;
    }

    private static function axisData(Axis $axis): CData
    {
        $data = self::ffi()->new('RmVerifyAxis');
        $data->kind = $axis->kind;
        $data->lo = $axis->lo;
        $data->hi = $axis->hi;
        return $data;
    }

    /** @param list<HistCase> $cases */
    private static function histCases(array $cases): CData
    {
        $array = self::ffi()->new('RmVerifyHistCase[' . max(1, count($cases)) . ']');
        foreach ($cases as $i => $case) {
            $array[$i]->x = $case->x;
            $array[$i]->ulps = $case->ulps;
            $array[$i]->present = $case->present ? 1 : 0;
        }
        return $array;
    }

    /** @return array{CData, CData} the score and the case array that it points to; keep both alive */
    private static function scoreData(Score $score, bool $narrow): array
    {
        if (count($score->tiers) !== 3) {
            throw new VerifyException(ErrorKind::InvalidInput, 'a score needs exactly three tiers', 'tiers');
        }
        $ffi = self::ffi();
        $cases = $ffi->new(($narrow ? 'RmVerifyCase_f32' : 'RmVerifyCase') . '[' . max(1, count($score->cases)) . ']');
        foreach ($score->cases as $i => $case) {
            $cases[$i]->index = $case->index;
            $cases[$i]->input = $case->input;
            $cases[$i]->expected = $case->expected;
            $cases[$i]->got = $case->got;
        }
        $data = $ffi->new($narrow ? 'RmVerifyScore_f32' : 'RmVerifyScore');
        foreach ($score->tiers as $i => $tier) {
            self::fillTolerance($data->tiers[$i], $tier);
        }
        $data->axis = $score->axis;
        $data->lo = $score->lo;
        $data->hi = $score->hi;
        $data->cases = $ffi->cast($narrow ? 'const RmVerifyCase_f32 *' : 'const RmVerifyCase *', $cases);
        $data->len = count($score->cases);
        return [$data, $cases];
    }

    /**
     * Call a writer function with a PHP callable that receives each chunk as a string.
     * A throw in the callable stops the C writer and is thrown again here.
     *
     * @param callable(string): void $writer
     */
    private static function writing(string $name, callable $writer, mixed ...$args): int
    {
        $ffi = self::ffi();
        $caught = null;
        $callback = static function (mixed $context, CData $data, int $length) use ($writer, &$caught): int {
            try {
                $writer($length > 0 ? \FFI::string($data, $length) : '');
                return 0;
            } catch (\Throwable $e) {
                $caught = $e;
                return 1;
            }
        };
        $out = $ffi->new('size_t');
        $detail = self::detail();
        $code = $ffi->{$name}(...[$callback, null, ...$args, \FFI::addr($out), \FFI::addr($detail)]);
        if ($caught !== null) {
            throw $caught;
        }
        if ($code !== 0) {
            self::fail($code, $detail);
        }
        return $out->cdata;
    }

    private static function tier(CData $out): Tier
    {
        return new Tier($out->value, $out->present !== 0);
    }

    private static function reading(string $name, string $path): string
    {
        $ffi = self::ffi();
        $raw = self::bytes($path);
        $capacity = 4096;
        while (true) {
            $buffer = $ffi->new('uint8_t[' . $capacity . ']');
            $out = $ffi->new('size_t');
            $detail = self::detail();
            $code = $ffi->{$name}($raw, strlen($path), $buffer, $capacity, \FFI::addr($out), \FFI::addr($detail));
            if ($code === 0) {
                return $out->cdata === 0 ? '' : \FFI::string($buffer, $out->cdata);
            }
            if (\FFI::string($detail->field) !== 'capacity') {
                self::fail($code, $detail);
            }
            $capacity *= 2;
        }
    }

    private static function expectation(string $name, string $text): Expect
    {
        $raw = self::bytes($text);
        $out = self::run($name, 'RmVerifyExpect', $raw, strlen($text));
        $label = $out->name->len > 0 ? \FFI::string($out->name->data, $out->name->len) : '';
        return new Expect($out->kind, $label, $out->line);
    }

    /** @return list<string> */
    private static function splitting(string $name, string $text, int $separator): array
    {
        $ffi = self::ffi();
        $raw = self::bytes($text);
        $capacity = strlen($text) + 1;
        $buffer = $ffi->new('RmVerifyText[' . $capacity . ']');
        $out = $ffi->new('size_t');
        $detail = self::detail();
        $code = $ffi->{$name}($raw, strlen($text), $separator, $buffer, $capacity, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            self::fail($code, $detail);
        }
        $items = [];
        for ($i = 0; $i < $out->cdata; $i++) {
            $item = $buffer[$i];
            $items[] = $item->len > 0 ? \FFI::string($item->data, $item->len) : '';
        }
        return $items;
    }

    /** @return list<int> */
    private static function counts(CData $array, int $length): array
    {
        $list = [];
        for ($i = 0; $i < $length; $i++) {
            $list[] = $array[$i];
        }
        return $list;
    }

    private static function binOf(string $name, Axis $axis, int $bins, float $x): XBin
    {
        $axisData = self::axisData($axis);
        $out = self::run($name, 'RmVerifyXBin', \FFI::addr($axisData), $bins, $x);
        return new XBin($out->kind, $out->index);
    }

    // ---- scalars -------------------------------------------------------------------------

    /** Return the class tag 0 to 8: NaN, -inf, -normal, -subnormal, -zero, +zero, +subnormal, +normal, +inf. */
    public static function classify(float $x): int
    {
        return self::scalar('rm_verify_class', 'int32_t', $x);
    }

    public static function classifyF32(float $x): int
    {
        return self::scalar('rm_verify_class_f32', 'int32_t', $x);
    }

    public static function classMatch(float $expected, float $got): bool
    {
        return self::scalar('rm_verify_class_match', 'int32_t', $expected, $got) !== 0;
    }

    public static function classMatchF32(float $expected, float $got): bool
    {
        return self::scalar('rm_verify_class_match_f32', 'int32_t', $expected, $got) !== 0;
    }

    public static function absError(float $expected, float $got): float
    {
        return self::scalar('rm_verify_abs_error', 'double', $expected, $got);
    }

    public static function absErrorF32(float $expected, float $got): float
    {
        return self::scalar('rm_verify_abs_error_f32', 'float', $expected, $got);
    }

    public static function relError(float $expected, float $got): float
    {
        return self::scalar('rm_verify_rel_error', 'double', $expected, $got);
    }

    public static function relErrorF32(float $expected, float $got): float
    {
        return self::scalar('rm_verify_rel_error_f32', 'float', $expected, $got);
    }

    private static function distance(string $name, float $a, float $b): ?int
    {
        $ffi = self::ffi();
        $out = $ffi->new('uint64_t');
        $present = $ffi->new('int32_t');
        $detail = self::detail();
        $code = $ffi->{$name}($a, $b, \FFI::addr($out), \FFI::addr($present), \FFI::addr($detail));
        if ($code !== 0) {
            self::fail($code, $detail);
        }
        return $present->cdata === 0 ? null : $out->cdata;
    }

    /** Return the ULP distance as an unsigned 64-bit count in an int, or null when there is none. */
    public static function ulpDistance(float $a, float $b): ?int
    {
        return self::distance('rm_verify_ulp_distance', $a, $b);
    }

    public static function ulpDistanceF32(float $a, float $b): ?int
    {
        return self::distance('rm_verify_ulp_distance_f32', $a, $b);
    }

    public static function ulpSize(float $x): float
    {
        return self::scalar('rm_verify_ulp_size', 'double', $x);
    }

    public static function ulpSizeF32(float $x): float
    {
        return self::scalar('rm_verify_ulp_size_f32', 'float', $x);
    }

    public static function parseF64(string $text): float
    {
        return self::scalar('rm_verify_parse_f64', 'double', self::bytes($text), strlen($text));
    }

    public static function parseF32(string $text): float
    {
        return self::scalar('rm_verify_parse_f32', 'float', self::bytes($text), strlen($text));
    }

    public static function ulpError(float $oracle, float $got): float
    {
        return self::scalar('rm_verify_ulp_error', 'double', $oracle, $got);
    }

    public static function ulpErrorF32(float $oracle, float $got): float
    {
        return self::scalar('rm_verify_ulp_error_f32', 'double', $oracle, $got);
    }

    public static function signedUlpError(float $oracle, float $got): float
    {
        return self::scalar('rm_verify_signed_ulp_error', 'double', $oracle, $got);
    }

    public static function signedUlpErrorF32(float $oracle, float $got): float
    {
        return self::scalar('rm_verify_signed_ulp_error_f32', 'double', $oracle, $got);
    }

    public static function minAbs(float $expected, float $got): float
    {
        return self::scalar('rm_verify_min_abs', 'double', $expected, $got);
    }

    public static function minAbsF32(float $expected, float $got): float
    {
        return self::scalar('rm_verify_min_abs_f32', 'float', $expected, $got);
    }

    public static function minRel(float $expected, float $got): float
    {
        return self::scalar('rm_verify_min_rel', 'double', $expected, $got);
    }

    public static function minRelF32(float $expected, float $got): float
    {
        return self::scalar('rm_verify_min_rel_f32', 'float', $expected, $got);
    }

    // ---- vectors -------------------------------------------------------------------------

    /** @param list<float> $x */
    public static function l2Norm(array $x): float
    {
        return self::scalar('rm_verify_l2_norm', 'double', self::vec('double', $x), count($x));
    }

    /** @param list<float> $x */
    public static function l2NormF32(array $x): float
    {
        return self::scalar('rm_verify_l2_norm_f32', 'float', self::vec('float', $x), count($x));
    }

    /** @param list<float> $x */
    public static function l1Norm(array $x): float
    {
        return self::scalar('rm_verify_l1_norm', 'double', self::vec('double', $x), count($x));
    }

    /** @param list<float> $x */
    public static function l1NormF32(array $x): float
    {
        return self::scalar('rm_verify_l1_norm_f32', 'float', self::vec('float', $x), count($x));
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function relL2Error(array $expected, array $got): float
    {
        return self::scalar('rm_verify_rel_l2_error', 'double', self::vec('double', $expected), count($expected), self::vec('double', $got), count($got));
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function relL2ErrorF32(array $expected, array $got): float
    {
        return self::scalar('rm_verify_rel_l2_error_f32', 'float', self::vec('float', $expected), count($expected), self::vec('float', $got), count($got));
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function relMaxError(array $expected, array $got): float
    {
        return self::scalar('rm_verify_rel_max_error', 'double', self::vec('double', $expected), count($expected), self::vec('double', $got), count($got));
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function relMaxErrorF32(array $expected, array $got): float
    {
        return self::scalar('rm_verify_rel_max_error_f32', 'float', self::vec('float', $expected), count($expected), self::vec('float', $got), count($got));
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function relL1Error(array $expected, array $got): float
    {
        return self::scalar('rm_verify_rel_l1_error', 'double', self::vec('double', $expected), count($expected), self::vec('double', $got), count($got));
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function relL1ErrorF32(array $expected, array $got): float
    {
        return self::scalar('rm_verify_rel_l1_error_f32', 'float', self::vec('float', $expected), count($expected), self::vec('float', $got), count($got));
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function maxAbsError(array $expected, array $got): AbsMaximum
    {
        $o = self::run('rm_verify_max_abs_error', 'RmVerifyAbsMaximum', self::vec('double', $expected), count($expected), self::vec('double', $got), count($got));
        return new AbsMaximum($o->value, $o->index);
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function maxAbsErrorF32(array $expected, array $got): AbsMaximum
    {
        $o = self::run('rm_verify_max_abs_error_f32', 'RmVerifyAbsMaximum_f32', self::vec('float', $expected), count($expected), self::vec('float', $got), count($got));
        return new AbsMaximum($o->value, $o->index);
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function maxUlpDistance(array $expected, array $got): DistanceMaximum
    {
        $o = self::run('rm_verify_max_ulp_distance', 'RmVerifyDistanceMaximum', self::vec('double', $expected), count($expected), self::vec('double', $got), count($got));
        return new DistanceMaximum($o->value, $o->index);
    }

    /**
     * @param list<float> $expected
     * @param list<float> $got
     */
    public static function maxUlpDistanceF32(array $expected, array $got): DistanceMaximum
    {
        $o = self::run('rm_verify_max_ulp_distance_f32', 'RmVerifyDistanceMaximum', self::vec('float', $expected), count($expected), self::vec('float', $got), count($got));
        return new DistanceMaximum($o->value, $o->index);
    }

    /**
     * @param list<float> $oracle
     * @param list<float> $got
     */
    public static function maxUlpError(array $oracle, array $got): UlpMaximum
    {
        $o = self::run('rm_verify_max_ulp_error', 'RmVerifyUlpMaximum', self::vec('double', $oracle), count($oracle), self::vec('double', $got), count($got));
        return new UlpMaximum($o->value, $o->index);
    }

    /**
     * @param list<float> $oracle
     * @param list<float> $got
     */
    public static function maxUlpErrorF32(array $oracle, array $got): UlpMaximum
    {
        $o = self::run('rm_verify_max_ulp_error_f32', 'RmVerifyUlpMaximum', self::vec('double', $oracle), count($oracle), self::vec('float', $got), count($got));
        return new UlpMaximum($o->value, $o->index);
    }

    /**
     * @param list<float> $sizes
     * @param list<float> $errors
     */
    public static function growthFit(array $sizes, array $errors): Growth
    {
        $o = self::run('rm_verify_growth_fit', 'RmVerifyGrowth', self::vec('double', $sizes), count($sizes), self::vec('double', $errors), count($errors));
        return new Growth($o->exponent, $o->intercept);
    }

    /**
     * @param list<float> $sizes
     * @param list<float> $errors
     */
    public static function growthFitF32(array $sizes, array $errors): Growth
    {
        $o = self::run('rm_verify_growth_fit_f32', 'RmVerifyGrowth_f32', self::vec('float', $sizes), count($sizes), self::vec('float', $errors), count($errors));
        return new Growth($o->exponent, $o->intercept);
    }

    // ---- tolerances ----------------------------------------------------------------------

    public static function check(Tolerance $tolerance, float $expected, float $got): bool
    {
        $t = self::toleranceData($tolerance, false);
        return self::scalar('rm_verify_check', 'int32_t', \FFI::addr($t), $expected, $got) !== 0;
    }

    public static function checkF32(Tolerance $tolerance, float $expected, float $got): bool
    {
        $t = self::toleranceData($tolerance, true);
        return self::scalar('rm_verify_check_f32', 'int32_t', \FFI::addr($t), $expected, $got) !== 0;
    }

    /** @param list<Tolerance> $tiers */
    public static function firstPassing(array $tiers, float $expected, float $got): Tier
    {
        $a = self::toleranceArray($tiers, false);
        return self::tier(self::run('rm_verify_first_passing', 'RmVerifyTier', $a, count($tiers), $expected, $got));
    }

    /** @param list<Tolerance> $tiers */
    public static function firstPassingF32(array $tiers, float $expected, float $got): Tier
    {
        $a = self::toleranceArray($tiers, true);
        return self::tier(self::run('rm_verify_first_passing_f32', 'RmVerifyTier', $a, count($tiers), $expected, $got));
    }

    // ---- text ----------------------------------------------------------------------------

    public static function parseExpect(string $text): Expect
    {
        return self::expectation('rm_verify_parse_expect', $text);
    }

    public static function parseExpectF32(string $text): Expect
    {
        return self::expectation('rm_verify_parse_expect_f32', $text);
    }

    /** @return list<string> */
    public static function list(string $text, string $separator): array
    {
        return self::splitting('rm_verify_list', $text, mb_ord($separator));
    }

    /** @return list<string> */
    public static function listF32(string $text, string $separator): array
    {
        return self::splitting('rm_verify_list_f32', $text, mb_ord($separator));
    }

    private static function tableOf(string $name, string $text): Table
    {
        $o = self::run($name, 'RmVerifyTable', self::bytes($text), strlen($text));
        return new Table($o->columns, $o->header, $o->records);
    }

    public static function parseTable(string $text): Table
    {
        return self::tableOf('rm_verify_parse_table', $text);
    }

    public static function parseTableF32(string $text): Table
    {
        return self::tableOf('rm_verify_parse_table_f32', $text);
    }

    public static function readFile(string $path): string
    {
        return self::reading('rm_verify_read_file', $path);
    }

    public static function readFileF32(string $path): string
    {
        return self::reading('rm_verify_read_file_f32', $path);
    }

    /** Write the shortest text that reads back as x. Return the byte count. */
    public static function writeReprF64(callable $writer, float $x): int
    {
        return self::writing('rm_verify_write_repr_f64', $writer, $x);
    }

    public static function writeReprF32(callable $writer, float $x): int
    {
        return self::writing('rm_verify_write_repr_f32', $writer, $x);
    }

    public static function writeSummary(callable $writer, Score $score): int
    {
        [$data, $keep] = self::scoreData($score, false);
        return self::writing('rm_verify_write_summary', $writer, \FFI::addr($data));
    }

    public static function writeSummaryF32(callable $writer, Score $score): int
    {
        [$data, $keep] = self::scoreData($score, true);
        return self::writing('rm_verify_write_summary_f32', $writer, \FFI::addr($data));
    }

    public static function writeMarkdown(callable $writer, string $title, Score $score): int
    {
        [$data, $keep] = self::scoreData($score, false);
        return self::writing('rm_verify_write_markdown', $writer, self::bytes($title), strlen($title), \FFI::addr($data));
    }

    public static function writeMarkdownF32(callable $writer, string $title, Score $score): int
    {
        [$data, $keep] = self::scoreData($score, true);
        return self::writing('rm_verify_write_markdown_f32', $writer, self::bytes($title), strlen($title), \FFI::addr($data));
    }

    // ---- histograms ----------------------------------------------------------------------

    public static function xBin(Axis $axis, int $bins, float $x): XBin
    {
        return self::binOf('rm_verify_x_bin', $axis, $bins, $x);
    }

    public static function xBinF32(Axis $axis, int $bins, float $x): XBin
    {
        return self::binOf('rm_verify_x_bin_f32', $axis, $bins, $x);
    }

    public static function errorBin(int $bins, ?int $ulps): int
    {
        return self::scalar('rm_verify_error_bin', 'size_t', $bins, $ulps ?? 0, $ulps === null ? 0 : 1);
    }

    public static function errorBinF32(int $bins, ?int $ulps): int
    {
        return self::scalar('rm_verify_error_bin_f32', 'size_t', $bins, $ulps ?? 0, $ulps === null ? 0 : 1);
    }

    /**
     * Return 35 counts: 32 cells row by row, then under, over, NaN.
     *
     * @param list<HistCase> $cases
     * @param list<HistCase> $fromCases
     * @return list<int>
     */
    public static function mergeHistograms(Axis $axis, array $cases, Axis $from, array $fromCases): array
    {
        $a = self::axisData($axis);
        $b = self::axisData($from);
        $out = self::ffi()->new('uint64_t[35]');
        $detail = self::detail();
        $code = self::ffi()->rm_verify_merge_histograms(\FFI::addr($a), self::histCases($cases), count($cases), \FFI::addr($b), self::histCases($fromCases), count($fromCases), $out, \FFI::addr($detail));
        if ($code !== 0) {
            self::fail($code, $detail);
        }
        return self::counts($out, 35);
    }

    /**
     * @param list<HistCase> $cases
     * @param list<HistCase> $fromCases
     * @return list<int>
     */
    public static function mergeHistogramsF32(Axis $axis, array $cases, Axis $from, array $fromCases): array
    {
        $a = self::axisData($axis);
        $b = self::axisData($from);
        $out = self::ffi()->new('uint64_t[35]');
        $detail = self::detail();
        $code = self::ffi()->rm_verify_merge_histograms_f32(\FFI::addr($a), self::histCases($cases), count($cases), \FFI::addr($b), self::histCases($fromCases), count($fromCases), $out, \FFI::addr($detail));
        if ($code !== 0) {
            self::fail($code, $detail);
        }
        return self::counts($out, 35);
    }

    /** @param list<HistCase> $cases */
    public static function histogramTotal(Axis $axis, array $cases): int
    {
        $a = self::axisData($axis);
        return self::scalar('rm_verify_histogram_total', 'uint64_t', \FFI::addr($a), self::histCases($cases), count($cases));
    }

    /** @param list<HistCase> $cases */
    public static function histogramTotalF32(Axis $axis, array $cases): int
    {
        $a = self::axisData($axis);
        return self::scalar('rm_verify_histogram_total_f32', 'uint64_t', \FFI::addr($a), self::histCases($cases), count($cases));
    }

    /** @param list<HistCase> $cases */
    public static function errorQuantile(Axis $axis, array $cases, int $num, int $den): Tier
    {
        $a = self::axisData($axis);
        return self::tier(self::run('rm_verify_error_quantile', 'RmVerifyTier', \FFI::addr($a), self::histCases($cases), count($cases), $num, $den));
    }

    /** @param list<HistCase> $cases */
    public static function errorQuantileF32(Axis $axis, array $cases, int $num, int $den): Tier
    {
        $a = self::axisData($axis);
        return self::tier(self::run('rm_verify_error_quantile_f32', 'RmVerifyTier', \FFI::addr($a), self::histCases($cases), count($cases), $num, $den));
    }

    // ---- diagnostics ---------------------------------------------------------------------

    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::tryFrom(self::ffi()->rm_verify_error_kind($code)) ?? ErrorKind::UnknownError;
    }

    public static function errorKindName(int $code): string
    {
        return (string) self::ffi()->rm_verify_error_kind_name($code);
    }

    public static function version(): string
    {
        return (string) self::ffi()->rm_verify_version();
    }
}
