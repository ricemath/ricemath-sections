<?php

declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\Sections\Part;
use RiceMath\Sections\Sections;
use RiceMath\Sections\SectionsException;

// Given the native fixture results, when each row is replayed through PHP, then every bit
// and every error agrees (the tolerance of the Java test is zero).
$path = $argv[1] ?? '';
check(is_file($path), 'give the path of the native results as the first argument');

/**
 * @param list<float> $input
 * @return list<mixed>
 */
function callArgs(string $item, array $input): array
{
    switch ($item) {
        case 'polygon':
        case 'polygon_plastic':
        case 'torsion_thin_wall_open_approx':
            return [$input];
        case 'torsion_thin_wall_closed':
            return [$input[0], array_slice($input, 1)];
        case 'composite':
            check(count($input) % 11 === 0, 'part framing');
            $parts = [];
            for ($i = 0; $i < count($input); $i += 11) {
                $parts[] = new Part(
                    (int) $input[$i],
                    array_slice($input, $i + 1, 6),
                    $input[$i + 7],
                    $input[$i + 8],
                    $input[$i + 9],
                    $input[$i + 10],
                );
            }
            return [$parts];
        default:
            $args = [];
            foreach ($input as $i => $value) {
                $args[] = ($item === 'regular_polygon' && $i === 0) ? (int) $value : $value;
            }
            return $args;
    }
}

$rows = 0;
$ended = false;
$seen = [];
foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    check(!$ended, 'data after END');
    if (str_starts_with($line, 'END ')) {
        check($rows === (int) substr($line, 4), 'END count');
        $ended = true;
        continue;
    }
    $row = explode("\t", $line);
    check(count($row) === 8 && $row[0] === 'R', 'invalid record');
    $single = $row[1] === 'f32';
    check($single || $row[1] === 'f64', 'invalid precision');
    $seen[$row[1] . ':' . $row[2]] = true;
    $input = $row[4] === '-' ? [] : array_map('doubleFromHex', explode(',', $row[4]));
    $status = (int) $row[5];
    $method = camelName($row[2]) . ($single ? 'F32' : '');
    try {
        $result = Sections::$method(...callArgs($row[2], $input));
        check($status === 0, 'expected an error: ' . $line);
        $values = is_float($result) ? [$result] : array_values(get_object_vars($result));
        $bits = explode(',', $row[6]);
        check(count($values) === count($bits), 'result width: ' . $line);
        foreach ($bits as $i => $hex) {
            $actual = $values[$i];
            $expected = doubleFromHex($hex);
            $same = (is_nan($actual) && is_nan($expected)) || hexFromDouble($actual) === $hex;
            if (!$same) {
                $where = $row[1] . ' ' . $row[2] . ' ' . $row[3] . ' field ' . $i;
                check(false, $where . ': ' . hexFromDouble($actual) . ' != ' . $hex);
            }
        }
    } catch (SectionsException $error) {
        check($status !== 0 && $error->kind->value === $status, 'wrong error ' . $line . ' ' . $error->getMessage());
        if ($status === 1 || $status === 4) {
            check($error->field === $row[7], 'wrong field ' . $line);
        }
        check($row[6] === '-', 'error on a success row ' . $line);
    }
    $rows++;
}
check($ended && $rows > 0 && count($seen) > 0, 'replay coverage: ' . $rows);
echo 'replay: ' . $rows . ' rows, ' . count($seen) . " precision and function pairs, identical native bits\n";
echo "replay: no replay data for the uncertain and fem calls: the C tests of the repository check them\n";
