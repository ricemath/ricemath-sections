<?php

declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\Sections\Kind;
use RiceMath\Sections\Sections;
use RiceMath\Sections\SectionsException;

// Given a rejected dimension, when the call runs, then every detail field is readable.
try {
    Sections::rectangle(-1.0, 2.0);
    check(false, 'invalid input was accepted');
} catch (SectionsException $error) {
    check($error->kind === Kind::INVALID_INPUT && $error->field === 'width', 'kind and field');
    check($error->reason === 'must be finite and greater than 0', 'reason');
    check($error->argumentPosition() === 0, 'argument position');
    check(str_contains($error->getMessage(), 'INVALID_INPUT') && str_contains($error->getMessage(), 'width'), 'message');
    check($error->code !== 0 && $error->set === 0 && $error->expected === 0 && $error->found === 0, 'unused details');
    check($error->index === 0 && $error->expectedValue === 0.0 && $error->foundValue === 0.0, 'unused values');
}

// Given an empty polygon, when the call runs, then the count detail is set.
try {
    Sections::polygon([]);
    check(false, 'empty polygon was accepted');
} catch (SectionsException $error) {
    check($error->kind === Kind::TOO_FEW_VERTICES && ($error->set & 2) !== 0 && $error->found === 0, 'count detail');
}
try {
    Sections::polygonF32([0.0, 0.0, 1.0, 1.0]);
    check(false, 'two vertices were accepted');
} catch (SectionsException $error) {
    check($error->kind === Kind::TOO_FEW_VERTICES && $error->set === 2 && $error->found === 2, 'nonzero count detail');
}

// Given an odd list, when the call runs, then PHP stops it before the C call.
try {
    Sections::polygon([0.0, 1.0, 2.0]);
    check(false, 'odd list was accepted');
} catch (InvalidArgumentException $error) {
    check(str_contains($error->getMessage(), 'groups'), 'slice message');
}

// Given an error, when the next call runs, then the process goes on.
check(Sections::rectangle(2.0, 3.0)->area === 6.0, 'the process must continue');
check(Sections::errorKind(257) === Kind::INVALID_INPUT, 'error decoder');
check(Sections::errorKindName(257) === 'invalid_input' && Sections::statusName(0) === 'ok', 'status names');
check(Sections::version() !== '', 'version');

// Given the strict error level of PHP, when a result is read, then no warning or deprecation came.
check(error_reporting() === E_ALL, 'error_reporting is E_ALL');
echo "errors: copied diagnostics and recovery\n";
