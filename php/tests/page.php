<?php

declare(strict_types=1);

require __DIR__ . '/common.php';

// Given php/README.md, when the example runs, then its output is the output on the page.
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, 'package: in preparation'), 'the page still says in preparation');
check(str_contains($page, '## Release notes'), 'the page has no release notes');
check(preg_match('/```php\n(.*?)\n```/s', $page, $code) === 1, 'no php example on the page');
check(preg_match('/Output:\n\n```text\n(.*?)\n```/s', $page, $output) === 1, 'no output block on the page');
$dir = repoRoot() . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$script = $dir . '/example.php';
$source = str_replace("require 'php/src/bootstrap.php';", "require '" . repoRoot() . "/php/src/bootstrap.php';", $code[1]);
file_put_contents($script, $source . "\n");
$command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg($script) . ' 2>&1';
exec($command, $lines, $status);
check($status === 0, 'the example failed: ' . implode("\n", $lines));
check(implode("\n", $lines) === $output[1], "the example output differs from the page:\n" . implode("\n", $lines));
echo "page: the example ran and its output matches\n";
