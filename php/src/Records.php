<?php

declare(strict_types=1);

namespace RiceMath\Verify;

/** A tolerance. Kind 0 is absolute plus relative; kind 1 is a count of ULPs. */
final readonly class Tolerance
{
    public function __construct(
        public int $kind,
        public float $abs = 0.0,
        public float $rel = 0.0,
        public int $ulps = 0,
    ) {
    }

    public static function absRel(float $abs, float $rel): self
    {
        return new self(0, $abs, $rel, 0);
    }

    public static function ulps(int $count): self
    {
        return new self(1, 0.0, 0.0, $count);
    }
}

/** An axis. Kind 0 is linear; kind 1 is log10. */
final readonly class Axis
{
    public function __construct(public int $kind, public float $lo, public float $hi)
    {
    }
}

/** A histogram case: input x and its ULP distance, or no distance when present is false. */
final readonly class HistCase
{
    public function __construct(public float $x, public int $ulps, public bool $present)
    {
    }
}

/** A score case: index, input coordinate, expected value and got value. */
final readonly class ScoreCase
{
    public function __construct(
        public int $index,
        public float $input,
        public float $expected,
        public float $got,
    ) {
    }
}

/** A score: three tolerances, an axis kind, the axis ends and the cases. */
final readonly class Score
{
    /**
     * @param list<Tolerance> $tiers
     * @param list<ScoreCase> $cases
     */
    public function __construct(
        public array $tiers,
        public int $axis,
        public float $lo,
        public float $hi,
        public array $cases,
    ) {
    }
}

/** An optional first passing tier. */
final readonly class Tier
{
    public function __construct(public int $value, public bool $present)
    {
    }
}

/** The largest fractional ULP error and its first zero-based index. */
final readonly class UlpMaximum
{
    public function __construct(public float $value, public int $index)
    {
    }
}

/** The largest absolute error in input units and its first index. */
final readonly class AbsMaximum
{
    public function __construct(public float $value, public int $index)
    {
    }
}

/** The largest ULP distance and its first index. The value is an unsigned 64-bit count. */
final readonly class DistanceMaximum
{
    public function __construct(public int $value, public int $index)
    {
    }
}

/** The exponent and intercept of a log2 growth fit. */
final readonly class Growth
{
    public function __construct(public float $exponent, public float $intercept)
    {
    }
}

/** The counts of a valid table. */
final readonly class Table
{
    public function __construct(public int $columns, public int $header, public int $records)
    {
    }
}

/** An expectation: kind 0 value, 1 NoValue, 2 InvalidInput, 3 Format, 4 Io. */
final readonly class Expect
{
    public function __construct(public int $kind, public string $name, public int $line)
    {
    }
}

/** An input bin: kind 0 bin, 1 under, 2 over, 3 NaN. */
final readonly class XBin
{
    public function __construct(public int $kind, public int $index)
    {
    }
}
