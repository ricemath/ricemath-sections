<?php

declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\Sections\Library;
use RiceMath\Sections\Sections;
use RiceMath\Sections\SectionsException;

// Given a bad path in RICEMATH_SECTIONS_LIB, when the library loads, then the exception names
// what was tried, and a later good path works.
$good = getenv('RICEMATH_SECTIONS_LIB');
check(is_string($good) && is_file($good), 'RICEMATH_SECTIONS_LIB must name the built library');
$bad = sys_get_temp_dir() . '/no-such-ricemath-library.so';
putenv('RICEMATH_SECTIONS_LIB=' . $bad);
Library::reset();
try {
    Sections::version();
    check(false, 'a missing library was accepted');
} catch (SectionsException $error) {
    check(str_contains($error->reason, $bad), 'the exception names the environment path');
    check(str_contains($error->reason, 'php/lib') || str_contains($error->reason, 'lib/libricemath'), 'it names php/lib');
    check(str_contains($error->reason, 'system search'), 'it names the system search');
}
putenv('RICEMATH_SECTIONS_LIB=' . $good);
Library::reset();
check(Sections::version() !== '', 'the good path loads');
echo "loader: order and error text\n";
