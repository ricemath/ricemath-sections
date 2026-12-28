<?php

declare(strict_types=1);

require __DIR__ . '/common.php';

// Given the C headers, when each function name is read, then the wrapper has a call or the
// list php/not-in-this-package.tsv has a reason.
$names = headerNames();
check(count($names) > 0, 'no function name was found in the C headers');
$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || str_starts_with($line, '#')) {
        continue;
    }
    $parts = explode("\t", $line);
    check(count($parts) === 2 && $parts[1] !== '', 'bad line in not-in-this-package.tsv: ' . $line);
    $reasons[$parts[0]] = $parts[1];
}
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
$missing = [];
$covered = 0;
foreach ($names as $name) {
    if (method_exists(RiceMath\Sections\Sections::class, camelName($name))) {
        $covered++;
        check(str_contains($page, '`rm_sections_' . $name . '`'), 'the page has no line for ' . $name);
    } elseif (isset($reasons['rm_sections_' . $name]) || isset($reasons[$name])) {
        echo 'not in this package: ' . $name . ': ' . ($reasons['rm_sections_' . $name] ?? $reasons[$name]) . "\n";
    } else {
        $missing[] = $name;
    }
}
if ($missing !== []) {
    fwrite(STDERR, 'FAIL: no PHP call and no reason for: ' . implode(', ', $missing) . "\n");
    exit(1);
}
echo 'coverage: ' . $covered . ' of ' . count($names) . " C functions have a PHP call\n";
