<?php

declare(strict_types=1);

namespace RiceMath\Verify;

/** The one exception of the package. It holds the fields of the C error detail. */
final class VerifyException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $reason,
        public readonly string $field = '',
        public readonly int $fullCode = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        $where = $field === '' ? '' : " ($field)";
        parent::__construct($kind->name . ': ' . $reason . $where, $fullCode);
    }
}
