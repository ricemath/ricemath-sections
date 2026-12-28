<?php

declare(strict_types=1);

namespace RiceMath\Sections;

/**
 * Kind of a C error. The integer is the kind in the encoded code.
 */
enum Kind: int
{
    case OK = 0;
    case INVALID_INPUT = 1;
    case TOO_FEW_VERTICES = 2;
    case ZERO_AREA = 3;
    case OUT_OF_RANGE = 4;
    case NULL_POINTER = 5;
    case PANIC = 6;
    case UNKNOWN_ERROR = 7;
    case BAD_STD_DEV = 8;
    case BAD_CORRELATION = 9;
    case UNAVAILABLE = 10;
}

/**
 * One calculation failure. The fields are the C error detail.
 */
class SectionsException extends \RuntimeException
{
    public $code;

    public function __construct(
        public readonly Kind $kind,
        int $code,
        public readonly int $set,
        public readonly int $expected,
        public readonly int $found,
        public readonly int $index,
        public readonly float $expectedValue,
        public readonly float $foundValue,
        public readonly string $field,
        public readonly string $reason,
    ) {
        $this->code = $code;
        parent::__construct($kind->name . ': ' . $field . ': ' . $reason, $code);
    }

    /**
     * Return the zero-based C argument position, or -1 when none applies.
     */
    public function argumentPosition(): int
    {
        return ($this->code >> 8) - 1;
    }
}
