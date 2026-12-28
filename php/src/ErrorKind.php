<?php

declare(strict_types=1);

namespace RiceMath\Verify;

/** The kind of a failure. Values 0 to 7 are the C kinds; Load is a failure to load the library. */
enum ErrorKind: int
{
    case Ok = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case Format = 3;
    case Io = 4;
    case NullPointer = 5;
    case Panic = 6;
    case UnknownError = 7;
    case Load = 8;

    /** Return the kind of a full C return code. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }
}
