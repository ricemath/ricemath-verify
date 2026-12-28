<?php

declare(strict_types=1);

namespace RiceMath\Verify;

/** Load the C library once with FFI. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_verify_capi.dylib',
            'Windows' => 'ricemath_verify_capi.dll',
            default => 'libricemath_verify_capi.so',
        };
    }

    /**
     * Return the places to try, in order: RICEMATH_VERIFY_LIB, php/lib/, the system search.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_VERIFY_LIB');
        if ($env !== false && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** Return the FFI object of the C library. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $tried = [];
        if (!extension_loaded('ffi')) {
            throw new VerifyException(ErrorKind::Load, 'the PHP extension ffi is not loaded');
        }
        $code = (string) file_get_contents(__DIR__ . '/declarations.h');
        foreach (self::candidates() as $path) {
            $absolute = str_contains($path, '/') || str_contains($path, '\\');
            if ($absolute && !is_file($path)) {
                $tried[] = $path . ': no such file';
                continue;
            }
            try {
                self::$ffi = \FFI::cdef($code, $path);
                return self::$ffi;
            } catch (\FFI\Exception $e) {
                $tried[] = $path . ': ' . $e->getMessage();
            }
        }
        $reason = 'cannot load the C library; tried ' . implode('; ', $tried)
            . '. Set RICEMATH_VERIFY_LIB and run php with -d ffi.enable=1';
        throw new VerifyException(ErrorKind::Load, $reason);
    }

    /** Forget the loaded library. A test uses this to try the loader again. */
    public static function reset(): void
    {
        self::$ffi = null;
    }
}
