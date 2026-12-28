<?php

declare(strict_types=1);

namespace RiceMath\Sections;

/**
 * Load the C library and read C values.
 */
final class Library
{
    private static ?\FFI $ffi = null;

    /**
     * Drop the loaded library so a test can try another path.
     */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /**
     * Return the loaded library. The search order is the environment, php/lib, then the system.
     */
    public static function ffi(): \FFI
    {
        if (self::$ffi instanceof \FFI) {
            return self::$ffi;
        }
        $header = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $candidate) {
            $tried[] = $candidate['label'];
            $loaded = self::tryOne($header, $candidate);
            if ($loaded instanceof \FFI) {
                $loaded->type('rm_sections_error_detail');
                self::$ffi = $loaded;
                return self::$ffi;
            }
        }
        $reason = 'Could not load the C library. Tried: ' . implode(', ', $tried);
        throw new SectionsException(
            Kind::UNKNOWN_ERROR,
            Kind::UNKNOWN_ERROR->value,
            0,
            0,
            0,
            0,
            0.0,
            0.0,
            'library',
            $reason,
        );
    }

    /**
     * Throw when the C status is not 0. Copy every detail field first.
     */
    public static function raiseIfError(\FFI $ffi, int $status, \FFI\CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $code = (int) $detail->code;
        $kind = Kind::tryFrom($code & 255) ?? Kind::UNKNOWN_ERROR;
        throw new SectionsException(
            $kind,
            $code,
            (int) $detail->set,
            self::asInt($detail->expected),
            self::asInt($detail->found),
            self::asInt($detail->index),
            (float) $detail->expected_value,
            (float) $detail->found_value,
            self::cString($ffi, $detail->field),
            self::cString($ffi, $detail->reason),
        );
    }

    /**
     * Copy a C character array into a PHP string.
     */
    public static function cString(\FFI $ffi, \FFI\CData $field): string
    {
        $pointer = $ffi->cast('char*', \FFI::addr($field));
        return \FFI::string($pointer);
    }

    /**
     * Fill a double or float buffer. The buffer has at least one element.
     */
    public static function numberBuffer(\FFI $ffi, array $values, bool $single): \FFI\CData
    {
        $count = max(1, count($values));
        $kind = $single ? 'float' : 'double';
        $buffer = $ffi->new($kind . '[' . $count . ']');
        $index = 0;
        foreach ($values as $value) {
            if ($single) {
                $buffer[$index] = $ffi->cast('float', $value)->cdata;
            } else {
                $buffer[$index] = $value;
            }
            $index++;
        }
        return $buffer;
    }

    /**
     * @return list<array{kind: string, path: string, label: string}>
     */
    private static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_SECTIONS_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = ['kind' => 'file', 'path' => $env, 'label' => $env];
        }
        $dir = dirname(__DIR__) . '/lib';
        $names = [
            'libricemath_sections_capi.so',
            'libricemath_sections_capi.dylib',
            'ricemath_sections_capi.dll',
        ];
        foreach ($names as $name) {
            $path = $dir . DIRECTORY_SEPARATOR . $name;
            $list[] = ['kind' => 'file', 'path' => $path, 'label' => $path];
        }
        foreach ($names as $name) {
            $list[] = ['kind' => 'system', 'path' => $name, 'label' => $name . ' (system search)'];
        }
        return $list;
    }

    /**
     * @param array{kind: string, path: string, label: string} $candidate
     */
    private static function tryOne(string $header, array $candidate): ?\FFI
    {
        if ($candidate['kind'] === 'file' && !is_file($candidate['path'])) {
            return null;
        }
        $previous = set_error_handler(static function (): bool {
            return true;
        });
        try {
            return \FFI::cdef($header, $candidate['path']);
        } catch (\Throwable) {
            return null;
        } finally {
            if ($previous === null) {
                restore_error_handler();
            } else {
                set_error_handler($previous);
            }
        }
    }

    /**
     * Return a C unsigned value as a PHP int.
     */
    private static function asInt(mixed $value): int
    {
        if (is_int($value)) {
            return $value;
        }
        return (int) $value;
    }
}
