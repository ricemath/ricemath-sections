<?php

declare(strict_types=1);

require dirname(__DIR__) . '/src/bootstrap.php';

/**
 * Stop the test with exit code 1 when a condition is false.
 */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, 'FAIL: ' . $message . "\n");
        exit(1);
    }
}

/**
 * Return the root of the repository.
 */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/**
 * Turn a C name such as torsion_circle_f32_u into torsionCircleF32U.
 */
function camelName(string $name): string
{
    $out = '';
    $upper = false;
    foreach (str_split($name) as $char) {
        if ($char === '_') {
            $upper = true;
        } else {
            $out .= $upper ? strtoupper($char) : $char;
            $upper = false;
        }
    }
    return $out;
}

/**
 * Read the names of all C functions from the two headers.
 *
 * @return list<string>
 */
function headerNames(): array
{
    $names = [];
    foreach (['ricemath_sections.h', 'ricemath_sections_uncertain.h'] as $file) {
        $text = (string) file_get_contents(repoRoot() . '/capi/include/' . $file);
        preg_match_all('/(?:int32_t|const char \*)\s*rm_sections_(\w+)\(/', $text, $found);
        foreach ($found[1] as $name) {
            $names[$name] = true;
        }
    }
    return array_keys($names);
}

/**
 * Convert 16 hex digits to the double with these bits.
 */
function doubleFromHex(string $hex): float
{
    $bytes = pack('J', (int) hexdec(substr($hex, 0, 8)) << 32 | (int) hexdec(substr($hex, 8, 8)));
    $value = unpack('E', $bytes);
    return (float) $value[1];
}

/**
 * Return the bits of a double as 16 hex digits.
 */
function hexFromDouble(float $value): string
{
    return bin2hex(pack('E', $value));
}
