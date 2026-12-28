<?php

declare(strict_types=1);

// DO NOT EDIT. tools/gen_php.py writes this file.

namespace RiceMath\Sections;

final class Shape
{
    public const RECTANGLE = 0;
    public const CIRCLE = 1;
    public const HOLLOW_CIRCLE = 2;
    public const HOLLOW_RECTANGLE = 3;
    public const ELLIPSE = 4;
    public const HOLLOW_ELLIPSE = 5;
    public const TRIANGLE = 6;
    public const TRAPEZOID = 7;
    public const REGULAR_POLYGON = 8;
    public const CIRCULAR_SECTOR = 9;
    public const CIRCULAR_SEGMENT = 10;
    public const SEMICIRCLE = 11;
    public const I_SHAPE = 12;
    public const I_SHAPE_SYMMETRIC = 13;
    public const CHANNEL = 14;
    public const TEE = 15;
    public const ANGLE = 16;
    public const ANGLE_EQUAL = 17;
    public const Z_SHAPE = 18;
}

readonly class Point
{
    public function __construct(public float $x, public float $y) {}

    /** @return list<float> */
    public function values(): array
    {
        return [$this->x, $this->y];
    }
}

readonly class Measured
{
    public function __construct(public float $value, public float $stdDev)
    {
        if (!($stdDev >= 0.0) || is_infinite($stdDev)) {
            $reason = 'std_dev must be finite and not negative, found ' . $stdDev;
            throw new SectionsException(
                Kind::BAD_STD_DEV,
                Kind::BAD_STD_DEV->value,
                0,
                0,
                0,
                0,
                0.0,
                0.0,
                'std_dev',
                $reason,
            );
        }
    }

    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}

readonly class MeasuredOut
{
    /** @param list<float> $gradient @param list<string> $names */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
        public array $gradient,
        public array $names,
    ) {}

    public static function fromC(\FFI\CData $out, array $names): self
    {
        $note = (int) $out->note;
        $text = $note === 0 ? '' : Sections::noteText($note);
        return new self((float) $out->value, (float) $out->std_dev, $note, $text, [], $names);
    }

    /** @param list<float> $gradient @param list<string> $names */
    public static function fromParts(
        float $value,
        float $stdDev,
        int $note,
        array $gradient,
        array $names,
        string $noteText,
    ): self {
        return new self($value, $stdDev, $note, $noteText, $gradient, $names);
    }

    public function isAvailable(): bool
    {
        return ($this->note & 255) !== 2;
    }

    /** @return list<string> */
    public function warnings(): array
    {
        if (($this->note & 255) !== 1) {
            return [];
        }
        $position = $this->note >> 8;
        $name = '';
        if ($position > 0 && $position <= count($this->names)) {
            $name = ': input ' . $this->names[$position - 1];
        }
        return ['near_limit' . $name . ': ' . $this->noteText];
    }

    public function __toString(): string
    {
        if (!$this->isAvailable()) {
            $text = 'unavailable (' . $this->noteText . ')';
        } else {
            $text = $this->value . ' +/- ' . $this->stdDev;
        }
        $warnings = $this->warnings();
        if ($warnings === []) {
            return $text;
        }
        return $text . ' ' . implode(' ', $warnings);
    }
}

readonly class MomentsU
{
    public function __construct(
        public MeasuredOut $ixx,
        public MeasuredOut $iyy,
        public MeasuredOut $ixy,
    ) {}
}

readonly class PrincipalU
{
    public function __construct(
        public MeasuredOut $i1,
        public MeasuredOut $i2,
        public MeasuredOut $theta,
    ) {}
}

readonly class Part
{
    /** @param list<float> $params */
    public function __construct(
        public int $shape,
        public array $params,
        public float $dx,
        public float $dy,
        public float $angle,
        public float $weight,
    ) {}
}

readonly class Section
{
    public function __construct(
        public float $area,
        public float $cx,
        public float $cy,
        public float $ixx,
        public float $iyy,
        public float $ixy,
        public float $polar,
        public float $i1,
        public float $i2,
        public float $theta,
        public float $rx,
        public float $ry,
        public float $r1,
        public float $r2,
        public float $cLeft,
        public float $cRight,
        public float $cBottom,
        public float $cTop,
        public float $zxBottom,
        public float $zxTop,
        public float $zyLeft,
        public float $zyRight,
        public float $zpx,
        public float $zpy,
    ) {}

    public static function fromC(\FFI\CData $out): self
    {
        return new self(
            (float) $out->area,
            (float) $out->cx,
            (float) $out->cy,
            (float) $out->ixx,
            (float) $out->iyy,
            (float) $out->ixy,
            (float) $out->polar,
            (float) $out->i1,
            (float) $out->i2,
            (float) $out->theta,
            (float) $out->rx,
            (float) $out->ry,
            (float) $out->r1,
            (float) $out->r2,
            (float) $out->c_left,
            (float) $out->c_right,
            (float) $out->c_bottom,
            (float) $out->c_top,
            (float) $out->zx_bottom,
            (float) $out->zx_top,
            (float) $out->zy_left,
            (float) $out->zy_right,
            (float) $out->zpx,
            (float) $out->zpy,
        );
    }

    /** @return list<float> */
    public function values(): array
    {
        return [$this->area, $this->cx, $this->cy, $this->ixx, $this->iyy, $this->ixy, $this->polar, $this->i1, $this->i2, $this->theta, $this->rx, $this->ry, $this->r1, $this->r2, $this->cLeft, $this->cRight, $this->cBottom, $this->cTop, $this->zxBottom, $this->zxTop, $this->zyLeft, $this->zyRight, $this->zpx, $this->zpy];
    }
}

readonly class SectionF32
{
    public function __construct(
        public float $area,
        public float $cx,
        public float $cy,
        public float $ixx,
        public float $iyy,
        public float $ixy,
        public float $polar,
        public float $i1,
        public float $i2,
        public float $theta,
        public float $rx,
        public float $ry,
        public float $r1,
        public float $r2,
        public float $cLeft,
        public float $cRight,
        public float $cBottom,
        public float $cTop,
        public float $zxBottom,
        public float $zxTop,
        public float $zyLeft,
        public float $zyRight,
        public float $zpx,
        public float $zpy,
    ) {}

    public static function fromC(\FFI\CData $out): self
    {
        return new self(
            (float) $out->area,
            (float) $out->cx,
            (float) $out->cy,
            (float) $out->ixx,
            (float) $out->iyy,
            (float) $out->ixy,
            (float) $out->polar,
            (float) $out->i1,
            (float) $out->i2,
            (float) $out->theta,
            (float) $out->rx,
            (float) $out->ry,
            (float) $out->r1,
            (float) $out->r2,
            (float) $out->c_left,
            (float) $out->c_right,
            (float) $out->c_bottom,
            (float) $out->c_top,
            (float) $out->zx_bottom,
            (float) $out->zx_top,
            (float) $out->zy_left,
            (float) $out->zy_right,
            (float) $out->zpx,
            (float) $out->zpy,
        );
    }

    /** @return list<float> */
    public function values(): array
    {
        return [$this->area, $this->cx, $this->cy, $this->ixx, $this->iyy, $this->ixy, $this->polar, $this->i1, $this->i2, $this->theta, $this->rx, $this->ry, $this->r1, $this->r2, $this->cLeft, $this->cRight, $this->cBottom, $this->cTop, $this->zxBottom, $this->zxTop, $this->zyLeft, $this->zyRight, $this->zpx, $this->zpy];
    }
}

readonly class Plastic
{
    public function __construct(
        public float $zpx,
        public float $zpy,
        public float $xPna,
        public float $yPna,
    ) {}

    public static function fromC(\FFI\CData $out): self
    {
        return new self(
            (float) $out->zpx,
            (float) $out->zpy,
            (float) $out->x_pna,
            (float) $out->y_pna,
        );
    }

    /** @return list<float> */
    public function values(): array
    {
        return [$this->zpx, $this->zpy, $this->xPna, $this->yPna];
    }
}

readonly class PlasticF32
{
    public function __construct(
        public float $zpx,
        public float $zpy,
        public float $xPna,
        public float $yPna,
    ) {}

    public static function fromC(\FFI\CData $out): self
    {
        return new self(
            (float) $out->zpx,
            (float) $out->zpy,
            (float) $out->x_pna,
            (float) $out->y_pna,
        );
    }

    /** @return list<float> */
    public function values(): array
    {
        return [$this->zpx, $this->zpy, $this->xPna, $this->yPna];
    }
}

readonly class Moments
{
    public function __construct(
        public float $ixx,
        public float $iyy,
        public float $ixy,
    ) {}

    public static function fromC(\FFI\CData $out): self
    {
        return new self(
            (float) $out->ixx,
            (float) $out->iyy,
            (float) $out->ixy,
        );
    }

    /** @return list<float> */
    public function values(): array
    {
        return [$this->ixx, $this->iyy, $this->ixy];
    }
}

readonly class MomentsF32
{
    public function __construct(
        public float $ixx,
        public float $iyy,
        public float $ixy,
    ) {}

    public static function fromC(\FFI\CData $out): self
    {
        return new self(
            (float) $out->ixx,
            (float) $out->iyy,
            (float) $out->ixy,
        );
    }

    /** @return list<float> */
    public function values(): array
    {
        return [$this->ixx, $this->iyy, $this->ixy];
    }
}

readonly class ShearAreas
{
    public function __construct(
        public float $asy,
        public float $asz,
        public float $ky,
        public float $kz,
    ) {}

    public static function fromC(\FFI\CData $out): self
    {
        return new self(
            (float) $out->asy,
            (float) $out->asz,
            (float) $out->ky,
            (float) $out->kz,
        );
    }

    /** @return list<float> */
    public function values(): array
    {
        return [$this->asy, $this->asz, $this->ky, $this->kz];
    }
}

readonly class ShearAreasF32
{
    public function __construct(
        public float $asy,
        public float $asz,
        public float $ky,
        public float $kz,
    ) {}

    public static function fromC(\FFI\CData $out): self
    {
        return new self(
            (float) $out->asy,
            (float) $out->asz,
            (float) $out->ky,
            (float) $out->kz,
        );
    }

    /** @return list<float> */
    public function values(): array
    {
        return [$this->asy, $this->asz, $this->ky, $this->kz];
    }
}

final class Sections
{
    public static function rectangle(float $width, float $height): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_rectangle(
        $width,
        $height,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function rectangleF32(float $width, float $height): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_rectangle_f32(
        $ffi->cast('float', $width),
        $ffi->cast('float', $height),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function circle(float $diameter): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_circle(
        $diameter,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function circleF32(float $diameter): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_circle_f32(
        $ffi->cast('float', $diameter),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function hollowCircle(float $diameter, float $thickness): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_hollow_circle(
        $diameter,
        $thickness,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function hollowCircleF32(float $diameter, float $thickness): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_hollow_circle_f32(
        $ffi->cast('float', $diameter),
        $ffi->cast('float', $thickness),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function hollowRectangle(float $width, float $height, float $thickness): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_hollow_rectangle(
        $width,
        $height,
        $thickness,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function hollowRectangleF32(float $width, float $height, float $thickness): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_hollow_rectangle_f32(
        $ffi->cast('float', $width),
        $ffi->cast('float', $height),
        $ffi->cast('float', $thickness),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function hollowRectangleRounded(float $width, float $height, float $thickness, float $outer_radius): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_hollow_rectangle_rounded(
        $width,
        $height,
        $thickness,
        $outer_radius,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function hollowRectangleRoundedF32(float $width, float $height, float $thickness, float $outer_radius): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_hollow_rectangle_rounded_f32(
        $ffi->cast('float', $width),
        $ffi->cast('float', $height),
        $ffi->cast('float', $thickness),
        $ffi->cast('float', $outer_radius),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function ellipse(float $width, float $height): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_ellipse(
        $width,
        $height,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function ellipseF32(float $width, float $height): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_ellipse_f32(
        $ffi->cast('float', $width),
        $ffi->cast('float', $height),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function hollowEllipse(float $width, float $height, float $inner_width, float $inner_height): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_hollow_ellipse(
        $width,
        $height,
        $inner_width,
        $inner_height,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function hollowEllipseF32(float $width, float $height, float $inner_width, float $inner_height): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_hollow_ellipse_f32(
        $ffi->cast('float', $width),
        $ffi->cast('float', $height),
        $ffi->cast('float', $inner_width),
        $ffi->cast('float', $inner_height),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function triangle(float $base, float $height, float $apex_offset): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_triangle(
        $base,
        $height,
        $apex_offset,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function triangleF32(float $base, float $height, float $apex_offset): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_triangle_f32(
        $ffi->cast('float', $base),
        $ffi->cast('float', $height),
        $ffi->cast('float', $apex_offset),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function trapezoid(float $bottom_width, float $top_width, float $height): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_trapezoid(
        $bottom_width,
        $top_width,
        $height,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function trapezoidF32(float $bottom_width, float $top_width, float $height): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_trapezoid_f32(
        $ffi->cast('float', $bottom_width),
        $ffi->cast('float', $top_width),
        $ffi->cast('float', $height),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function regularPolygon(int $sides, float $circumradius): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_regular_polygon(
        $sides,
        $circumradius,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function regularPolygonF32(int $sides, float $circumradius): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_regular_polygon_f32(
        $sides,
        $ffi->cast('float', $circumradius),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function circularSector(float $radius, float $half_angle): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_circular_sector(
        $radius,
        $half_angle,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function circularSectorF32(float $radius, float $half_angle): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_circular_sector_f32(
        $ffi->cast('float', $radius),
        $ffi->cast('float', $half_angle),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function circularSegment(float $radius, float $half_angle): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_circular_segment(
        $radius,
        $half_angle,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function circularSegmentF32(float $radius, float $half_angle): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_circular_segment_f32(
        $ffi->cast('float', $radius),
        $ffi->cast('float', $half_angle),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function semicircle(float $diameter): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_semicircle(
        $diameter,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function semicircleF32(float $diameter): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_semicircle_f32(
        $ffi->cast('float', $diameter),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function iShape(float $depth, float $top_width, float $top_thickness, float $bottom_width, float $bottom_thickness, float $web_thickness): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_i_shape(
        $depth,
        $top_width,
        $top_thickness,
        $bottom_width,
        $bottom_thickness,
        $web_thickness,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function iShapeF32(float $depth, float $top_width, float $top_thickness, float $bottom_width, float $bottom_thickness, float $web_thickness): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_i_shape_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $top_width),
        $ffi->cast('float', $top_thickness),
        $ffi->cast('float', $bottom_width),
        $ffi->cast('float', $bottom_thickness),
        $ffi->cast('float', $web_thickness),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function iShapeSymmetric(float $depth, float $flange_width, float $flange_thickness, float $web_thickness): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_i_shape_symmetric(
        $depth,
        $flange_width,
        $flange_thickness,
        $web_thickness,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function iShapeSymmetricF32(float $depth, float $flange_width, float $flange_thickness, float $web_thickness): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_i_shape_symmetric_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $flange_width),
        $ffi->cast('float', $flange_thickness),
        $ffi->cast('float', $web_thickness),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function iShapeSymmetricFilleted(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $root_radius): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_i_shape_symmetric_filleted(
        $depth,
        $flange_width,
        $flange_thickness,
        $web_thickness,
        $root_radius,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function iShapeSymmetricFilletedF32(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $root_radius): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_i_shape_symmetric_filleted_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $flange_width),
        $ffi->cast('float', $flange_thickness),
        $ffi->cast('float', $web_thickness),
        $ffi->cast('float', $root_radius),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function channel(float $depth, float $flange_width, float $flange_thickness, float $web_thickness): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_channel(
        $depth,
        $flange_width,
        $flange_thickness,
        $web_thickness,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function channelF32(float $depth, float $flange_width, float $flange_thickness, float $web_thickness): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_channel_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $flange_width),
        $ffi->cast('float', $flange_thickness),
        $ffi->cast('float', $web_thickness),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function tee(float $depth, float $flange_width, float $flange_thickness, float $web_thickness): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_tee(
        $depth,
        $flange_width,
        $flange_thickness,
        $web_thickness,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function teeF32(float $depth, float $flange_width, float $flange_thickness, float $web_thickness): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_tee_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $flange_width),
        $ffi->cast('float', $flange_thickness),
        $ffi->cast('float', $web_thickness),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function channelFilleted(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $root_radius): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_channel_filleted(
        $depth,
        $flange_width,
        $flange_thickness,
        $web_thickness,
        $root_radius,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function channelFilletedF32(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $root_radius): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_channel_filleted_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $flange_width),
        $ffi->cast('float', $flange_thickness),
        $ffi->cast('float', $web_thickness),
        $ffi->cast('float', $root_radius),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function teeFilleted(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $root_radius): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_tee_filleted(
        $depth,
        $flange_width,
        $flange_thickness,
        $web_thickness,
        $root_radius,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function teeFilletedF32(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $root_radius): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_tee_filleted_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $flange_width),
        $ffi->cast('float', $flange_thickness),
        $ffi->cast('float', $web_thickness),
        $ffi->cast('float', $root_radius),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function angleFilleted(float $leg_x, float $leg_y, float $thickness, float $root_radius): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_angle_filleted(
        $leg_x,
        $leg_y,
        $thickness,
        $root_radius,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function angleFilletedF32(float $leg_x, float $leg_y, float $thickness, float $root_radius): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_angle_filleted_f32(
        $ffi->cast('float', $leg_x),
        $ffi->cast('float', $leg_y),
        $ffi->cast('float', $thickness),
        $ffi->cast('float', $root_radius),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function iShapeSymmetricTapered(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $slope): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_i_shape_symmetric_tapered(
        $depth,
        $flange_width,
        $flange_thickness,
        $web_thickness,
        $slope,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function iShapeSymmetricTaperedF32(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $slope): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_i_shape_symmetric_tapered_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $flange_width),
        $ffi->cast('float', $flange_thickness),
        $ffi->cast('float', $web_thickness),
        $ffi->cast('float', $slope),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function channelTapered(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $slope): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_channel_tapered(
        $depth,
        $flange_width,
        $flange_thickness,
        $web_thickness,
        $slope,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function channelTaperedF32(float $depth, float $flange_width, float $flange_thickness, float $web_thickness, float $slope): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_channel_tapered_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $flange_width),
        $ffi->cast('float', $flange_thickness),
        $ffi->cast('float', $web_thickness),
        $ffi->cast('float', $slope),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function angle(float $leg_x, float $leg_y, float $thickness): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_angle(
        $leg_x,
        $leg_y,
        $thickness,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function angleF32(float $leg_x, float $leg_y, float $thickness): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_angle_f32(
        $ffi->cast('float', $leg_x),
        $ffi->cast('float', $leg_y),
        $ffi->cast('float', $thickness),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function angleEqual(float $leg, float $thickness): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_angle_equal(
        $leg,
        $thickness,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function angleEqualF32(float $leg, float $thickness): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_angle_equal_f32(
        $ffi->cast('float', $leg),
        $ffi->cast('float', $thickness),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function zShape(float $depth, float $flange_width, float $flange_thickness, float $web_thickness): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
        $status = $ffi->rm_sections_z_shape(
        $depth,
        $flange_width,
        $flange_thickness,
        $web_thickness,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function zShapeF32(float $depth, float $flange_width, float $flange_thickness, float $web_thickness): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
        $status = $ffi->rm_sections_z_shape_f32(
        $ffi->cast('float', $depth),
        $ffi->cast('float', $flange_width),
        $ffi->cast('float', $flange_thickness),
        $ffi->cast('float', $web_thickness),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function polygon(array $xy): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
    $xyN = count($xy);
    if ($xyN % 2 !== 0) {
        $message = 'polygon requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $xyBuf = $ffi->new('double[' . max(1, $xyN) . ']');
    foreach ($xy as $index => $item) {
        $xyBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_polygon(
        $ffi->cast('double*', $xyBuf),
        intdiv($xyN, 2),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function polygonPlastic(array $xy): Plastic
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_plastic');
    $xyN = count($xy);
    if ($xyN % 2 !== 0) {
        $message = 'polygonPlastic requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $xyBuf = $ffi->new('double[' . max(1, $xyN) . ']');
    foreach ($xy as $index => $item) {
        $xyBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_polygon_plastic(
        $ffi->cast('double*', $xyBuf),
        intdiv($xyN, 2),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Plastic::fromC($out);
    }

    public static function composite(array $parts): Section
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section');
    $partsN = count($parts);
    $partsBuf = $ffi->new('rm_sections_part[' . max(1, $partsN) . ']');
    foreach ($parts as $index => $part) {
        if (!$part instanceof Part) {
            $message = 'composite requires Part values';
            throw new \InvalidArgumentException($message);
        }
        if (count($part->params) !== 6) {
            $message = 'composite requires 6 params';
            throw new \InvalidArgumentException($message);
        }
        $partsBuf[$index]->shape = $part->shape;
        for ($k = 0; $k < 6; $k++) { $partsBuf[$index]->params[$k] = $part->params[$k]; }
        $partsBuf[$index]->dx = $part->dx;
        $partsBuf[$index]->dy = $part->dy;
        $partsBuf[$index]->angle = $part->angle;
        $partsBuf[$index]->weight = $part->weight;
    }
        $status = $ffi->rm_sections_composite(
        $ffi->cast('rm_sections_part*', $partsBuf),
        $partsN,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Section::fromC($out);
    }

    public static function polygonF32(array $xy): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
    $xyN = count($xy);
    if ($xyN % 2 !== 0) {
        $message = 'polygonF32 requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $xyBuf = $ffi->new('float[' . max(1, $xyN) . ']');
    foreach ($xy as $index => $item) {
        $xyBuf[$index] = $ffi->cast('float', $item)->cdata;
    }
        $status = $ffi->rm_sections_polygon_f32(
        $ffi->cast('float*', $xyBuf),
        intdiv($xyN, 2),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function polygonPlasticF32(array $xy): PlasticF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_plastic_f32');
    $xyN = count($xy);
    if ($xyN % 2 !== 0) {
        $message = 'polygonPlasticF32 requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $xyBuf = $ffi->new('float[' . max(1, $xyN) . ']');
    foreach ($xy as $index => $item) {
        $xyBuf[$index] = $ffi->cast('float', $item)->cdata;
    }
        $status = $ffi->rm_sections_polygon_plastic_f32(
        $ffi->cast('float*', $xyBuf),
        intdiv($xyN, 2),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return PlasticF32::fromC($out);
    }

    public static function compositeF32(array $parts): SectionF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_section_f32');
    $partsN = count($parts);
    $partsBuf = $ffi->new('rm_sections_part_f32[' . max(1, $partsN) . ']');
    foreach ($parts as $index => $part) {
        if (!$part instanceof Part) {
            $message = 'compositeF32 requires Part values';
            throw new \InvalidArgumentException($message);
        }
        if (count($part->params) !== 6) {
            $message = 'compositeF32 requires 6 params';
            throw new \InvalidArgumentException($message);
        }
        $partsBuf[$index]->shape = $part->shape;
        for ($k = 0; $k < 6; $k++) { $partsBuf[$index]->params[$k] = $ffi->cast('float', $part->params[$k])->cdata; }
        $partsBuf[$index]->dx = $ffi->cast('float', $part->dx)->cdata;
        $partsBuf[$index]->dy = $ffi->cast('float', $part->dy)->cdata;
        $partsBuf[$index]->angle = $ffi->cast('float', $part->angle)->cdata;
        $partsBuf[$index]->weight = $ffi->cast('float', $part->weight)->cdata;
    }
        $status = $ffi->rm_sections_composite_f32(
        $ffi->cast('rm_sections_part_f32*', $partsBuf),
        $partsN,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return SectionF32::fromC($out);
    }

    public static function torsionCircle(float $diameter): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[1]');
        $status = $ffi->rm_sections_torsion_circle(
        $diameter,
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionCircleF32(float $diameter): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[1]');
        $status = $ffi->rm_sections_torsion_circle_f32(
        $ffi->cast('float', $diameter),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionHollowCircle(float $diameter, float $thickness): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[1]');
        $status = $ffi->rm_sections_torsion_hollow_circle(
        $diameter,
        $thickness,
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionHollowCircleF32(float $diameter, float $thickness): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[1]');
        $status = $ffi->rm_sections_torsion_hollow_circle_f32(
        $ffi->cast('float', $diameter),
        $ffi->cast('float', $thickness),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionEllipse(float $width, float $height): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[1]');
        $status = $ffi->rm_sections_torsion_ellipse(
        $width,
        $height,
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionEllipseF32(float $width, float $height): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[1]');
        $status = $ffi->rm_sections_torsion_ellipse_f32(
        $ffi->cast('float', $width),
        $ffi->cast('float', $height),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionEquilateralTriangle(float $side): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[1]');
        $status = $ffi->rm_sections_torsion_equilateral_triangle(
        $side,
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionEquilateralTriangleF32(float $side): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[1]');
        $status = $ffi->rm_sections_torsion_equilateral_triangle_f32(
        $ffi->cast('float', $side),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionRectangle(float $width, float $height): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[1]');
        $status = $ffi->rm_sections_torsion_rectangle(
        $width,
        $height,
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionRectangleF32(float $width, float $height): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[1]');
        $status = $ffi->rm_sections_torsion_rectangle_f32(
        $ffi->cast('float', $width),
        $ffi->cast('float', $height),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionThinWallClosed(float $enclosed_area, array $segments): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[1]');
    $segmentsN = count($segments);
    if ($segmentsN % 2 !== 0) {
        $message = 'torsionThinWallClosed requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $segmentsBuf = $ffi->new('double[' . max(1, $segmentsN) . ']');
    foreach ($segments as $index => $item) {
        $segmentsBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_torsion_thin_wall_closed(
        $enclosed_area,
        $ffi->cast('double*', $segmentsBuf),
        intdiv($segmentsN, 2),
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionThinWallOpenApprox(array $segments): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[1]');
    $segmentsN = count($segments);
    if ($segmentsN % 2 !== 0) {
        $message = 'torsionThinWallOpenApprox requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $segmentsBuf = $ffi->new('double[' . max(1, $segmentsN) . ']');
    foreach ($segments as $index => $item) {
        $segmentsBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_torsion_thin_wall_open_approx(
        $ffi->cast('double*', $segmentsBuf),
        intdiv($segmentsN, 2),
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionThinWallClosedF32(float $enclosed_area, array $segments): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[1]');
    $segmentsN = count($segments);
    if ($segmentsN % 2 !== 0) {
        $message = 'torsionThinWallClosedF32 requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $segmentsBuf = $ffi->new('float[' . max(1, $segmentsN) . ']');
    foreach ($segments as $index => $item) {
        $segmentsBuf[$index] = $ffi->cast('float', $item)->cdata;
    }
        $status = $ffi->rm_sections_torsion_thin_wall_closed_f32(
        $ffi->cast('float', $enclosed_area),
        $ffi->cast('float*', $segmentsBuf),
        intdiv($segmentsN, 2),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function torsionThinWallOpenApproxF32(array $segments): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[1]');
    $segmentsN = count($segments);
    if ($segmentsN % 2 !== 0) {
        $message = 'torsionThinWallOpenApproxF32 requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $segmentsBuf = $ffi->new('float[' . max(1, $segmentsN) . ']');
    foreach ($segments as $index => $item) {
        $segmentsBuf[$index] = $ffi->cast('float', $item)->cdata;
    }
        $status = $ffi->rm_sections_torsion_thin_wall_open_approx_f32(
        $ffi->cast('float*', $segmentsBuf),
        intdiv($segmentsN, 2),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function femTorsionConstant(array $nodes, array $triangles): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[1]');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femTorsionConstant requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('double[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $item;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femTorsionConstant requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_torsion_constant(
        $ffi->cast('double*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function femWarpingConstant(array $nodes, array $triangles): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[1]');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femWarpingConstant requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('double[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $item;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femWarpingConstant requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_warping_constant(
        $ffi->cast('double*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function femShearCentre(array $nodes, array $triangles): Point
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('double[2]');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femShearCentre requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('double[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $item;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femShearCentre requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_shear_centre(
        $ffi->cast('double*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $ffi->cast('double*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return new Point((float) $out[0], (float) $out[1]);
    }

    public static function femShearAreasPilkey(array $nodes, array $triangles, float $poisson_ratio): ShearAreas
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_shear_areas');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femShearAreasPilkey requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('double[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $item;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femShearAreasPilkey requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_shear_areas_pilkey(
        $ffi->cast('double*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $poisson_ratio,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return ShearAreas::fromC($out);
    }

    public static function femShearAreasCowper(array $nodes, array $triangles, float $poisson_ratio): ShearAreas
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_shear_areas');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femShearAreasCowper requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('double[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $item;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femShearAreasCowper requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_shear_areas_cowper(
        $ffi->cast('double*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $poisson_ratio,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return ShearAreas::fromC($out);
    }

    public static function femTorsionConstantF32(array $nodes, array $triangles): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[1]');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femTorsionConstantF32 requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('float[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $ffi->cast('float', $item)->cdata;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femTorsionConstantF32 requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_torsion_constant_f32(
        $ffi->cast('float*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function femWarpingConstantF32(array $nodes, array $triangles): float
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[1]');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femWarpingConstantF32 requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('float[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $ffi->cast('float', $item)->cdata;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femWarpingConstantF32 requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_warping_constant_f32(
        $ffi->cast('float*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return (float) $out[0];
    }

    public static function femShearCentreF32(array $nodes, array $triangles): Point
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('float[2]');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femShearCentreF32 requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('float[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $ffi->cast('float', $item)->cdata;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femShearCentreF32 requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_shear_centre_f32(
        $ffi->cast('float*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $ffi->cast('float*', $out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return new Point((float) $out[0], (float) $out[1]);
    }

    public static function femShearAreasPilkeyF32(array $nodes, array $triangles, float $poisson_ratio): ShearAreasF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_shear_areas_f32');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femShearAreasPilkeyF32 requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('float[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $ffi->cast('float', $item)->cdata;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femShearAreasPilkeyF32 requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_shear_areas_pilkey_f32(
        $ffi->cast('float*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $ffi->cast('float', $poisson_ratio),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return ShearAreasF32::fromC($out);
    }

    public static function femShearAreasCowperF32(array $nodes, array $triangles, float $poisson_ratio): ShearAreasF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_shear_areas_f32');
    $nodesN = count($nodes);
    if ($nodesN % 2 !== 0) {
        $message = 'femShearAreasCowperF32 requires groups of 2';
        throw new \InvalidArgumentException($message);
    }
    $nodesBuf = $ffi->new('float[' . max(1, $nodesN) . ']');
    foreach ($nodes as $index => $item) {
        $nodesBuf[$index] = $ffi->cast('float', $item)->cdata;
    }
    $trianglesN = count($triangles);
    if ($trianglesN % 3 !== 0) {
        $message = 'femShearAreasCowperF32 requires groups of 3';
        throw new \InvalidArgumentException($message);
    }
    $trianglesBuf = $ffi->new('size_t[' . max(1, $trianglesN) . ']');
    foreach ($triangles as $index => $item) {
        $trianglesBuf[$index] = $item;
    }
        $status = $ffi->rm_sections_fem_shear_areas_cowper_f32(
        $ffi->cast('float*', $nodesBuf),
        intdiv($nodesN, 2),
        $ffi->cast('size_t*', $trianglesBuf),
        intdiv($trianglesN, 3),
        $ffi->cast('float', $poisson_ratio),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return ShearAreasF32::fromC($out);
    }

    public static function shift(float $ixx, float $iyy, float $ixy, float $area, float $dx, float $dy): Moments
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_moments');
        $status = $ffi->rm_sections_shift(
        $ixx,
        $iyy,
        $ixy,
        $area,
        $dx,
        $dy,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Moments::fromC($out);
    }

    public static function rotate(float $ixx, float $iyy, float $ixy, float $angle): Moments
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_moments');
        $status = $ffi->rm_sections_rotate(
        $ixx,
        $iyy,
        $ixy,
        $angle,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Moments::fromC($out);
    }

    public static function principal(float $ixx, float $iyy, float $ixy): Principal
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('struct rm_sections_principal');
        $status = $ffi->rm_sections_principal(
        $ixx,
        $iyy,
        $ixy,
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return Principal::fromC($out);
    }

    public static function shiftF32(float $ixx, float $iyy, float $ixy, float $area, float $dx, float $dy): MomentsF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_moments_f32');
        $status = $ffi->rm_sections_shift_f32(
        $ffi->cast('float', $ixx),
        $ffi->cast('float', $iyy),
        $ffi->cast('float', $ixy),
        $ffi->cast('float', $area),
        $ffi->cast('float', $dx),
        $ffi->cast('float', $dy),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MomentsF32::fromC($out);
    }

    public static function rotateF32(float $ixx, float $iyy, float $ixy, float $angle): MomentsF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('rm_sections_moments_f32');
        $status = $ffi->rm_sections_rotate_f32(
        $ffi->cast('float', $ixx),
        $ffi->cast('float', $iyy),
        $ffi->cast('float', $ixy),
        $ffi->cast('float', $angle),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MomentsF32::fromC($out);
    }

    public static function principalF32(float $ixx, float $iyy, float $ixy): PrincipalF32
    {
    $ffi = Library::ffi();
    $detail = $ffi->new('rm_sections_error_detail');
    $out = $ffi->new('struct rm_sections_principal_f32');
        $status = $ffi->rm_sections_principal_f32(
        $ffi->cast('float', $ixx),
        $ffi->cast('float', $iyy),
        $ffi->cast('float', $ixy),
        \FFI::addr($out),
        \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return PrincipalF32::fromC($out);
    }

    public static function errorKind(int $code): Kind
    {
        $ffi = Library::ffi();
        $value = $ffi->rm_sections_error_kind($code);
        return Kind::tryFrom($value) ?? Kind::UNKNOWN_ERROR;
    }

    public static function errorKindName(int $code): string
    {
        $ffi = Library::ffi();
        $value = $ffi->rm_sections_error_kind_name($code);
        if (is_string($value)) {
            return $value;
        }
        return \FFI::string($value);
    }

    public static function statusName(int $status): string
    {
        $ffi = Library::ffi();
        $value = $ffi->rm_sections_status_name($status);
        if (is_string($value)) {
            return $value;
        }
        return \FFI::string($value);
    }

    public static function version(): string
    {
        $ffi = Library::ffi();
        $value = $ffi->rm_sections_version();
        if (is_string($value)) {
            return $value;
        }
        return \FFI::string($value);
    }

    public static function noteText(int $note): string
    {
        $ffi = Library::ffi();
        $value = $ffi->rm_sections_note_text($note);
        if (is_string($value)) {
            return $value;
        }
        return \FFI::string($value);
    }

    public static function torsionCircleU(Measured $diameter): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $diameterC = $ffi->new('rm_measured');
        $diameterC->value = $diameter->value;
        $diameterC->std_dev = $diameter->stdDev;
        $out = $ffi->new('rm_measured_out');
        $status = $ffi->rm_sections_torsion_circle_u(
            $diameterC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['diameter']);
    }

    public static function torsionCircleF32U(Measured $diameter): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $diameterC = $ffi->new('rm_measured_f32');
        $diameterC->value = $ffi->cast('float', $diameter->value)->cdata;
        $diameterC->std_dev = $ffi->cast('float', $diameter->stdDev)->cdata;
        $out = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_sections_torsion_circle_f32_u(
            $diameterC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['diameter']);
    }

    public static function torsionHollowCircleU(Measured $diameter, Measured $thickness): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $diameterC = $ffi->new('rm_measured');
        $diameterC->value = $diameter->value;
        $diameterC->std_dev = $diameter->stdDev;
        $thicknessC = $ffi->new('rm_measured');
        $thicknessC->value = $thickness->value;
        $thicknessC->std_dev = $thickness->stdDev;
        $out = $ffi->new('rm_measured_out');
        $status = $ffi->rm_sections_torsion_hollow_circle_u(
            $diameterC,
            $thicknessC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['diameter', 'thickness']);
    }

    public static function torsionHollowCircleF32U(Measured $diameter, Measured $thickness): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $diameterC = $ffi->new('rm_measured_f32');
        $diameterC->value = $ffi->cast('float', $diameter->value)->cdata;
        $diameterC->std_dev = $ffi->cast('float', $diameter->stdDev)->cdata;
        $thicknessC = $ffi->new('rm_measured_f32');
        $thicknessC->value = $ffi->cast('float', $thickness->value)->cdata;
        $thicknessC->std_dev = $ffi->cast('float', $thickness->stdDev)->cdata;
        $out = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_sections_torsion_hollow_circle_f32_u(
            $diameterC,
            $thicknessC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['diameter', 'thickness']);
    }

    public static function torsionEllipseU(Measured $width, Measured $height): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $widthC = $ffi->new('rm_measured');
        $widthC->value = $width->value;
        $widthC->std_dev = $width->stdDev;
        $heightC = $ffi->new('rm_measured');
        $heightC->value = $height->value;
        $heightC->std_dev = $height->stdDev;
        $out = $ffi->new('rm_measured_out');
        $status = $ffi->rm_sections_torsion_ellipse_u(
            $widthC,
            $heightC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['width', 'height']);
    }

    public static function torsionEllipseF32U(Measured $width, Measured $height): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $widthC = $ffi->new('rm_measured_f32');
        $widthC->value = $ffi->cast('float', $width->value)->cdata;
        $widthC->std_dev = $ffi->cast('float', $width->stdDev)->cdata;
        $heightC = $ffi->new('rm_measured_f32');
        $heightC->value = $ffi->cast('float', $height->value)->cdata;
        $heightC->std_dev = $ffi->cast('float', $height->stdDev)->cdata;
        $out = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_sections_torsion_ellipse_f32_u(
            $widthC,
            $heightC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['width', 'height']);
    }

    public static function torsionEquilateralTriangleU(Measured $side): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $sideC = $ffi->new('rm_measured');
        $sideC->value = $side->value;
        $sideC->std_dev = $side->stdDev;
        $out = $ffi->new('rm_measured_out');
        $status = $ffi->rm_sections_torsion_equilateral_triangle_u(
            $sideC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['side']);
    }

    public static function torsionEquilateralTriangleF32U(Measured $side): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $sideC = $ffi->new('rm_measured_f32');
        $sideC->value = $ffi->cast('float', $side->value)->cdata;
        $sideC->std_dev = $ffi->cast('float', $side->stdDev)->cdata;
        $out = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_sections_torsion_equilateral_triangle_f32_u(
            $sideC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['side']);
    }

    public static function torsionRectangleU(Measured $width, Measured $height): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $widthC = $ffi->new('rm_measured');
        $widthC->value = $width->value;
        $widthC->std_dev = $width->stdDev;
        $heightC = $ffi->new('rm_measured');
        $heightC->value = $height->value;
        $heightC->std_dev = $height->stdDev;
        $out = $ffi->new('rm_measured_out');
        $status = $ffi->rm_sections_torsion_rectangle_u(
            $widthC,
            $heightC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['width', 'height']);
    }

    public static function torsionRectangleF32U(Measured $width, Measured $height): MeasuredOut
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $widthC = $ffi->new('rm_measured_f32');
        $widthC->value = $ffi->cast('float', $width->value)->cdata;
        $widthC->std_dev = $ffi->cast('float', $width->stdDev)->cdata;
        $heightC = $ffi->new('rm_measured_f32');
        $heightC->value = $ffi->cast('float', $height->value)->cdata;
        $heightC->std_dev = $ffi->cast('float', $height->stdDev)->cdata;
        $out = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_sections_torsion_rectangle_f32_u(
            $widthC,
            $heightC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return MeasuredOut::fromC($out, ['width', 'height']);
    }

    public static function shiftU(Measured $ixx, Measured $iyy, Measured $ixy, Measured $area, Measured $dx, Measured $dy): MomentsU
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $ixxC = $ffi->new('rm_measured');
        $ixxC->value = $ixx->value;
        $ixxC->std_dev = $ixx->stdDev;
        $iyyC = $ffi->new('rm_measured');
        $iyyC->value = $iyy->value;
        $iyyC->std_dev = $iyy->stdDev;
        $ixyC = $ffi->new('rm_measured');
        $ixyC->value = $ixy->value;
        $ixyC->std_dev = $ixy->stdDev;
        $areaC = $ffi->new('rm_measured');
        $areaC->value = $area->value;
        $areaC->std_dev = $area->stdDev;
        $dxC = $ffi->new('rm_measured');
        $dxC->value = $dx->value;
        $dxC->std_dev = $dx->stdDev;
        $dyC = $ffi->new('rm_measured');
        $dyC->value = $dy->value;
        $dyC->std_dev = $dy->stdDev;
        $out = $ffi->new('rm_sections_moments_u');
        $status = $ffi->rm_sections_shift_u(
            $ixxC,
            $iyyC,
            $ixyC,
            $areaC,
            $dxC,
            $dyC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return new MomentsU(
            MeasuredOut::fromC($out->ixx, ['ixx', 'iyy', 'ixy', 'area', 'dx', 'dy']),
            MeasuredOut::fromC($out->iyy, ['ixx', 'iyy', 'ixy', 'area', 'dx', 'dy']),
            MeasuredOut::fromC($out->ixy, ['ixx', 'iyy', 'ixy', 'area', 'dx', 'dy'])
        );
    }

    public static function shiftF32U(Measured $ixx, Measured $iyy, Measured $ixy, Measured $area, Measured $dx, Measured $dy): MomentsU
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $ixxC = $ffi->new('rm_measured_f32');
        $ixxC->value = $ffi->cast('float', $ixx->value)->cdata;
        $ixxC->std_dev = $ffi->cast('float', $ixx->stdDev)->cdata;
        $iyyC = $ffi->new('rm_measured_f32');
        $iyyC->value = $ffi->cast('float', $iyy->value)->cdata;
        $iyyC->std_dev = $ffi->cast('float', $iyy->stdDev)->cdata;
        $ixyC = $ffi->new('rm_measured_f32');
        $ixyC->value = $ffi->cast('float', $ixy->value)->cdata;
        $ixyC->std_dev = $ffi->cast('float', $ixy->stdDev)->cdata;
        $areaC = $ffi->new('rm_measured_f32');
        $areaC->value = $ffi->cast('float', $area->value)->cdata;
        $areaC->std_dev = $ffi->cast('float', $area->stdDev)->cdata;
        $dxC = $ffi->new('rm_measured_f32');
        $dxC->value = $ffi->cast('float', $dx->value)->cdata;
        $dxC->std_dev = $ffi->cast('float', $dx->stdDev)->cdata;
        $dyC = $ffi->new('rm_measured_f32');
        $dyC->value = $ffi->cast('float', $dy->value)->cdata;
        $dyC->std_dev = $ffi->cast('float', $dy->stdDev)->cdata;
        $out = $ffi->new('rm_sections_moments_u_f32');
        $status = $ffi->rm_sections_shift_f32_u(
            $ixxC,
            $iyyC,
            $ixyC,
            $areaC,
            $dxC,
            $dyC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return new MomentsU(
            MeasuredOut::fromC($out->ixx, ['ixx', 'iyy', 'ixy', 'area', 'dx', 'dy']),
            MeasuredOut::fromC($out->iyy, ['ixx', 'iyy', 'ixy', 'area', 'dx', 'dy']),
            MeasuredOut::fromC($out->ixy, ['ixx', 'iyy', 'ixy', 'area', 'dx', 'dy'])
        );
    }

    public static function rotateU(Measured $ixx, Measured $iyy, Measured $ixy, Measured $angle): MomentsU
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $ixxC = $ffi->new('rm_measured');
        $ixxC->value = $ixx->value;
        $ixxC->std_dev = $ixx->stdDev;
        $iyyC = $ffi->new('rm_measured');
        $iyyC->value = $iyy->value;
        $iyyC->std_dev = $iyy->stdDev;
        $ixyC = $ffi->new('rm_measured');
        $ixyC->value = $ixy->value;
        $ixyC->std_dev = $ixy->stdDev;
        $angleC = $ffi->new('rm_measured');
        $angleC->value = $angle->value;
        $angleC->std_dev = $angle->stdDev;
        $out = $ffi->new('rm_sections_moments_u');
        $status = $ffi->rm_sections_rotate_u(
            $ixxC,
            $iyyC,
            $ixyC,
            $angleC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return new MomentsU(
            MeasuredOut::fromC($out->ixx, ['ixx', 'iyy', 'ixy', 'angle']),
            MeasuredOut::fromC($out->iyy, ['ixx', 'iyy', 'ixy', 'angle']),
            MeasuredOut::fromC($out->ixy, ['ixx', 'iyy', 'ixy', 'angle'])
        );
    }

    public static function rotateF32U(Measured $ixx, Measured $iyy, Measured $ixy, Measured $angle): MomentsU
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $ixxC = $ffi->new('rm_measured_f32');
        $ixxC->value = $ffi->cast('float', $ixx->value)->cdata;
        $ixxC->std_dev = $ffi->cast('float', $ixx->stdDev)->cdata;
        $iyyC = $ffi->new('rm_measured_f32');
        $iyyC->value = $ffi->cast('float', $iyy->value)->cdata;
        $iyyC->std_dev = $ffi->cast('float', $iyy->stdDev)->cdata;
        $ixyC = $ffi->new('rm_measured_f32');
        $ixyC->value = $ffi->cast('float', $ixy->value)->cdata;
        $ixyC->std_dev = $ffi->cast('float', $ixy->stdDev)->cdata;
        $angleC = $ffi->new('rm_measured_f32');
        $angleC->value = $ffi->cast('float', $angle->value)->cdata;
        $angleC->std_dev = $ffi->cast('float', $angle->stdDev)->cdata;
        $out = $ffi->new('rm_sections_moments_u_f32');
        $status = $ffi->rm_sections_rotate_f32_u(
            $ixxC,
            $iyyC,
            $ixyC,
            $angleC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return new MomentsU(
            MeasuredOut::fromC($out->ixx, ['ixx', 'iyy', 'ixy', 'angle']),
            MeasuredOut::fromC($out->iyy, ['ixx', 'iyy', 'ixy', 'angle']),
            MeasuredOut::fromC($out->ixy, ['ixx', 'iyy', 'ixy', 'angle'])
        );
    }

    public static function principalU(Measured $ixx, Measured $iyy, Measured $ixy): PrincipalU
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $ixxC = $ffi->new('rm_measured');
        $ixxC->value = $ixx->value;
        $ixxC->std_dev = $ixx->stdDev;
        $iyyC = $ffi->new('rm_measured');
        $iyyC->value = $iyy->value;
        $iyyC->std_dev = $iyy->stdDev;
        $ixyC = $ffi->new('rm_measured');
        $ixyC->value = $ixy->value;
        $ixyC->std_dev = $ixy->stdDev;
        $out = $ffi->new('rm_sections_principal_uout');
        $status = $ffi->rm_sections_principal_u(
            $ixxC,
            $iyyC,
            $ixyC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return new PrincipalU(
            MeasuredOut::fromC($out->i1, ['ixx', 'iyy', 'ixy']),
            MeasuredOut::fromC($out->i2, ['ixx', 'iyy', 'ixy']),
            MeasuredOut::fromC($out->theta, ['ixx', 'iyy', 'ixy'])
        );
    }

    public static function principalF32U(Measured $ixx, Measured $iyy, Measured $ixy): PrincipalU
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sections_error_detail');
        $ixxC = $ffi->new('rm_measured_f32');
        $ixxC->value = $ffi->cast('float', $ixx->value)->cdata;
        $ixxC->std_dev = $ffi->cast('float', $ixx->stdDev)->cdata;
        $iyyC = $ffi->new('rm_measured_f32');
        $iyyC->value = $ffi->cast('float', $iyy->value)->cdata;
        $iyyC->std_dev = $ffi->cast('float', $iyy->stdDev)->cdata;
        $ixyC = $ffi->new('rm_measured_f32');
        $ixyC->value = $ffi->cast('float', $ixy->value)->cdata;
        $ixyC->std_dev = $ffi->cast('float', $ixy->stdDev)->cdata;
        $out = $ffi->new('rm_sections_principal_uout_f32');
        $status = $ffi->rm_sections_principal_f32_u(
            $ixxC,
            $iyyC,
            $ixyC,
            \FFI::addr($out),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        return new PrincipalU(
            MeasuredOut::fromC($out->i1, ['ixx', 'iyy', 'ixy']),
            MeasuredOut::fromC($out->i2, ['ixx', 'iyy', 'ixy']),
            MeasuredOut::fromC($out->theta, ['ixx', 'iyy', 'ixy'])
        );
    }

    public static function torsionCirclePropagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 1 || count($stdDev) !== 1) {
            $message = 'torsion_circle requires 1 values and 1 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 1) {
            $message = 'correlation matrix must be 1 x 1';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 1) {
                    $message = 'correlation matrix must be 1 x 1';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, false);
        $ps = Library::numberBuffer($ffi, $stdDev, false);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, false);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('double[1]');
        $outStd = $ffi->new('double[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('double[1]');
        $status = $ffi->rm_sections_torsion_circle_propagate(
            $ffi->cast('double*', $pv),
            $ffi->cast('double*', $ps),
            $pc === null ? null : $ffi->cast('double*', $pc),
            $ffi->cast('double*', $outValue),
            $ffi->cast('double*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('double*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 1; $i++) {
                $grad[] = (float) $outGrad[$o * 1 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['diameter'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_circle', $reason);
        }
        return $items[0];
    }

    public static function torsionCircleF32Propagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 1 || count($stdDev) !== 1) {
            $message = 'torsion_circle requires 1 values and 1 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 1) {
            $message = 'correlation matrix must be 1 x 1';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 1) {
                    $message = 'correlation matrix must be 1 x 1';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, true);
        $ps = Library::numberBuffer($ffi, $stdDev, true);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, true);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('float[1]');
        $outStd = $ffi->new('float[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('float[1]');
        $status = $ffi->rm_sections_torsion_circle_f32_propagate(
            $ffi->cast('float*', $pv),
            $ffi->cast('float*', $ps),
            $pc === null ? null : $ffi->cast('float*', $pc),
            $ffi->cast('float*', $outValue),
            $ffi->cast('float*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('float*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 1; $i++) {
                $grad[] = (float) $outGrad[$o * 1 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['diameter'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_circle', $reason);
        }
        return $items[0];
    }

    public static function torsionHollowCirclePropagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 2 || count($stdDev) !== 2) {
            $message = 'torsion_hollow_circle requires 2 values and 2 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 2) {
            $message = 'correlation matrix must be 2 x 2';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 2) {
                    $message = 'correlation matrix must be 2 x 2';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, false);
        $ps = Library::numberBuffer($ffi, $stdDev, false);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, false);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('double[1]');
        $outStd = $ffi->new('double[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('double[2]');
        $status = $ffi->rm_sections_torsion_hollow_circle_propagate(
            $ffi->cast('double*', $pv),
            $ffi->cast('double*', $ps),
            $pc === null ? null : $ffi->cast('double*', $pc),
            $ffi->cast('double*', $outValue),
            $ffi->cast('double*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('double*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 2; $i++) {
                $grad[] = (float) $outGrad[$o * 2 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['diameter', 'thickness'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_hollow_circle', $reason);
        }
        return $items[0];
    }

    public static function torsionHollowCircleF32Propagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 2 || count($stdDev) !== 2) {
            $message = 'torsion_hollow_circle requires 2 values and 2 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 2) {
            $message = 'correlation matrix must be 2 x 2';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 2) {
                    $message = 'correlation matrix must be 2 x 2';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, true);
        $ps = Library::numberBuffer($ffi, $stdDev, true);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, true);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('float[1]');
        $outStd = $ffi->new('float[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('float[2]');
        $status = $ffi->rm_sections_torsion_hollow_circle_f32_propagate(
            $ffi->cast('float*', $pv),
            $ffi->cast('float*', $ps),
            $pc === null ? null : $ffi->cast('float*', $pc),
            $ffi->cast('float*', $outValue),
            $ffi->cast('float*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('float*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 2; $i++) {
                $grad[] = (float) $outGrad[$o * 2 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['diameter', 'thickness'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_hollow_circle', $reason);
        }
        return $items[0];
    }

    public static function torsionEllipsePropagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 2 || count($stdDev) !== 2) {
            $message = 'torsion_ellipse requires 2 values and 2 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 2) {
            $message = 'correlation matrix must be 2 x 2';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 2) {
                    $message = 'correlation matrix must be 2 x 2';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, false);
        $ps = Library::numberBuffer($ffi, $stdDev, false);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, false);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('double[1]');
        $outStd = $ffi->new('double[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('double[2]');
        $status = $ffi->rm_sections_torsion_ellipse_propagate(
            $ffi->cast('double*', $pv),
            $ffi->cast('double*', $ps),
            $pc === null ? null : $ffi->cast('double*', $pc),
            $ffi->cast('double*', $outValue),
            $ffi->cast('double*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('double*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 2; $i++) {
                $grad[] = (float) $outGrad[$o * 2 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['width', 'height'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_ellipse', $reason);
        }
        return $items[0];
    }

    public static function torsionEllipseF32Propagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 2 || count($stdDev) !== 2) {
            $message = 'torsion_ellipse requires 2 values and 2 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 2) {
            $message = 'correlation matrix must be 2 x 2';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 2) {
                    $message = 'correlation matrix must be 2 x 2';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, true);
        $ps = Library::numberBuffer($ffi, $stdDev, true);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, true);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('float[1]');
        $outStd = $ffi->new('float[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('float[2]');
        $status = $ffi->rm_sections_torsion_ellipse_f32_propagate(
            $ffi->cast('float*', $pv),
            $ffi->cast('float*', $ps),
            $pc === null ? null : $ffi->cast('float*', $pc),
            $ffi->cast('float*', $outValue),
            $ffi->cast('float*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('float*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 2; $i++) {
                $grad[] = (float) $outGrad[$o * 2 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['width', 'height'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_ellipse', $reason);
        }
        return $items[0];
    }

    public static function torsionEquilateralTrianglePropagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 1 || count($stdDev) !== 1) {
            $message = 'torsion_equilateral_triangle requires 1 values and 1 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 1) {
            $message = 'correlation matrix must be 1 x 1';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 1) {
                    $message = 'correlation matrix must be 1 x 1';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, false);
        $ps = Library::numberBuffer($ffi, $stdDev, false);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, false);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('double[1]');
        $outStd = $ffi->new('double[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('double[1]');
        $status = $ffi->rm_sections_torsion_equilateral_triangle_propagate(
            $ffi->cast('double*', $pv),
            $ffi->cast('double*', $ps),
            $pc === null ? null : $ffi->cast('double*', $pc),
            $ffi->cast('double*', $outValue),
            $ffi->cast('double*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('double*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 1; $i++) {
                $grad[] = (float) $outGrad[$o * 1 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['side'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_equilateral_triangle', $reason);
        }
        return $items[0];
    }

    public static function torsionEquilateralTriangleF32Propagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 1 || count($stdDev) !== 1) {
            $message = 'torsion_equilateral_triangle requires 1 values and 1 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 1) {
            $message = 'correlation matrix must be 1 x 1';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 1) {
                    $message = 'correlation matrix must be 1 x 1';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, true);
        $ps = Library::numberBuffer($ffi, $stdDev, true);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, true);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('float[1]');
        $outStd = $ffi->new('float[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('float[1]');
        $status = $ffi->rm_sections_torsion_equilateral_triangle_f32_propagate(
            $ffi->cast('float*', $pv),
            $ffi->cast('float*', $ps),
            $pc === null ? null : $ffi->cast('float*', $pc),
            $ffi->cast('float*', $outValue),
            $ffi->cast('float*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('float*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 1; $i++) {
                $grad[] = (float) $outGrad[$o * 1 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['side'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_equilateral_triangle', $reason);
        }
        return $items[0];
    }

    public static function torsionRectanglePropagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 2 || count($stdDev) !== 2) {
            $message = 'torsion_rectangle requires 2 values and 2 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 2) {
            $message = 'correlation matrix must be 2 x 2';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 2) {
                    $message = 'correlation matrix must be 2 x 2';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, false);
        $ps = Library::numberBuffer($ffi, $stdDev, false);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, false);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('double[1]');
        $outStd = $ffi->new('double[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('double[2]');
        $status = $ffi->rm_sections_torsion_rectangle_propagate(
            $ffi->cast('double*', $pv),
            $ffi->cast('double*', $ps),
            $pc === null ? null : $ffi->cast('double*', $pc),
            $ffi->cast('double*', $outValue),
            $ffi->cast('double*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('double*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 2; $i++) {
                $grad[] = (float) $outGrad[$o * 2 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['width', 'height'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_rectangle', $reason);
        }
        return $items[0];
    }

    public static function torsionRectangleF32Propagate(
        array $value, array $stdDev, ?array $corr
    ): MeasuredOut
    {
        $ffi = Library::ffi();
        if (count($value) !== 2 || count($stdDev) !== 2) {
            $message = 'torsion_rectangle requires 2 values and 2 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 2) {
            $message = 'correlation matrix must be 2 x 2';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 2) {
                    $message = 'correlation matrix must be 2 x 2';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, true);
        $ps = Library::numberBuffer($ffi, $stdDev, true);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, true);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('float[1]');
        $outStd = $ffi->new('float[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('float[2]');
        $status = $ffi->rm_sections_torsion_rectangle_f32_propagate(
            $ffi->cast('float*', $pv),
            $ffi->cast('float*', $ps),
            $pc === null ? null : $ffi->cast('float*', $pc),
            $ffi->cast('float*', $outValue),
            $ffi->cast('float*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('float*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 1; $o++) {
            $grad = [];
            for ($i = 0; $i < 2; $i++) {
                $grad[] = (float) $outGrad[$o * 2 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['width', 'height'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'torsion_rectangle', $reason);
        }
        return $items[0];
    }

    public static function shiftPropagate(
        array $value, array $stdDev, ?array $corr
    ): MomentsU
    {
        $ffi = Library::ffi();
        if (count($value) !== 6 || count($stdDev) !== 6) {
            $message = 'shift requires 6 values and 6 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 6) {
            $message = 'correlation matrix must be 6 x 6';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 6) {
                    $message = 'correlation matrix must be 6 x 6';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, false);
        $ps = Library::numberBuffer($ffi, $stdDev, false);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, false);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('double[3]');
        $outStd = $ffi->new('double[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('double[18]');
        $status = $ffi->rm_sections_shift_propagate(
            $ffi->cast('double*', $pv),
            $ffi->cast('double*', $ps),
            $pc === null ? null : $ffi->cast('double*', $pc),
            $ffi->cast('double*', $outValue),
            $ffi->cast('double*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('double*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 3; $o++) {
            $grad = [];
            for ($i = 0; $i < 6; $i++) {
                $grad[] = (float) $outGrad[$o * 6 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['ixx', 'iyy', 'ixy', 'area', 'dx', 'dy'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'shift', $reason);
        }
        return new MomentsU($items[0], $items[1], $items[2]);
    }

    public static function shiftF32Propagate(
        array $value, array $stdDev, ?array $corr
    ): MomentsU
    {
        $ffi = Library::ffi();
        if (count($value) !== 6 || count($stdDev) !== 6) {
            $message = 'shift requires 6 values and 6 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 6) {
            $message = 'correlation matrix must be 6 x 6';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 6) {
                    $message = 'correlation matrix must be 6 x 6';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, true);
        $ps = Library::numberBuffer($ffi, $stdDev, true);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, true);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('float[3]');
        $outStd = $ffi->new('float[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('float[18]');
        $status = $ffi->rm_sections_shift_f32_propagate(
            $ffi->cast('float*', $pv),
            $ffi->cast('float*', $ps),
            $pc === null ? null : $ffi->cast('float*', $pc),
            $ffi->cast('float*', $outValue),
            $ffi->cast('float*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('float*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 3; $o++) {
            $grad = [];
            for ($i = 0; $i < 6; $i++) {
                $grad[] = (float) $outGrad[$o * 6 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['ixx', 'iyy', 'ixy', 'area', 'dx', 'dy'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'shift', $reason);
        }
        return new MomentsU($items[0], $items[1], $items[2]);
    }

    public static function rotatePropagate(
        array $value, array $stdDev, ?array $corr
    ): MomentsU
    {
        $ffi = Library::ffi();
        if (count($value) !== 4 || count($stdDev) !== 4) {
            $message = 'rotate requires 4 values and 4 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 4) {
            $message = 'correlation matrix must be 4 x 4';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 4) {
                    $message = 'correlation matrix must be 4 x 4';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, false);
        $ps = Library::numberBuffer($ffi, $stdDev, false);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, false);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('double[3]');
        $outStd = $ffi->new('double[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('double[12]');
        $status = $ffi->rm_sections_rotate_propagate(
            $ffi->cast('double*', $pv),
            $ffi->cast('double*', $ps),
            $pc === null ? null : $ffi->cast('double*', $pc),
            $ffi->cast('double*', $outValue),
            $ffi->cast('double*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('double*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 3; $o++) {
            $grad = [];
            for ($i = 0; $i < 4; $i++) {
                $grad[] = (float) $outGrad[$o * 4 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['ixx', 'iyy', 'ixy', 'angle'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'rotate', $reason);
        }
        return new MomentsU($items[0], $items[1], $items[2]);
    }

    public static function rotateF32Propagate(
        array $value, array $stdDev, ?array $corr
    ): MomentsU
    {
        $ffi = Library::ffi();
        if (count($value) !== 4 || count($stdDev) !== 4) {
            $message = 'rotate requires 4 values and 4 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 4) {
            $message = 'correlation matrix must be 4 x 4';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 4) {
                    $message = 'correlation matrix must be 4 x 4';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, true);
        $ps = Library::numberBuffer($ffi, $stdDev, true);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, true);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('float[3]');
        $outStd = $ffi->new('float[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('float[12]');
        $status = $ffi->rm_sections_rotate_f32_propagate(
            $ffi->cast('float*', $pv),
            $ffi->cast('float*', $ps),
            $pc === null ? null : $ffi->cast('float*', $pc),
            $ffi->cast('float*', $outValue),
            $ffi->cast('float*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('float*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 3; $o++) {
            $grad = [];
            for ($i = 0; $i < 4; $i++) {
                $grad[] = (float) $outGrad[$o * 4 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['ixx', 'iyy', 'ixy', 'angle'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'rotate', $reason);
        }
        return new MomentsU($items[0], $items[1], $items[2]);
    }

    public static function principalPropagate(
        array $value, array $stdDev, ?array $corr
    ): PrincipalU
    {
        $ffi = Library::ffi();
        if (count($value) !== 3 || count($stdDev) !== 3) {
            $message = 'principal requires 3 values and 3 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 3) {
            $message = 'correlation matrix must be 3 x 3';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 3) {
                    $message = 'correlation matrix must be 3 x 3';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, false);
        $ps = Library::numberBuffer($ffi, $stdDev, false);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, false);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('double[3]');
        $outStd = $ffi->new('double[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('double[9]');
        $status = $ffi->rm_sections_principal_propagate(
            $ffi->cast('double*', $pv),
            $ffi->cast('double*', $ps),
            $pc === null ? null : $ffi->cast('double*', $pc),
            $ffi->cast('double*', $outValue),
            $ffi->cast('double*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('double*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 3; $o++) {
            $grad = [];
            for ($i = 0; $i < 3; $i++) {
                $grad[] = (float) $outGrad[$o * 3 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['ixx', 'iyy', 'ixy'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'principal', $reason);
        }
        return new PrincipalU($items[0], $items[1], $items[2]);
    }

    public static function principalF32Propagate(
        array $value, array $stdDev, ?array $corr
    ): PrincipalU
    {
        $ffi = Library::ffi();
        if (count($value) !== 3 || count($stdDev) !== 3) {
            $message = 'principal requires 3 values and 3 standard deviations';
            throw new \InvalidArgumentException($message);
        }
        foreach ($stdDev as $dev) {
            new Measured(0.0, $dev);
        }
        if ($corr !== null && count($corr) !== 3) {
            $message = 'correlation matrix must be 3 x 3';
            throw new \InvalidArgumentException($message);
        }
        $flat = null;
        if ($corr !== null) {
            $flat = [];
            foreach ($corr as $row) {
                if (count($row) !== 3) {
                    $message = 'correlation matrix must be 3 x 3';
                    throw new \InvalidArgumentException($message);
                }
                foreach ($row as $cell) { $flat[] = $cell; }
            }
        }
        $pv = Library::numberBuffer($ffi, $value, true);
        $ps = Library::numberBuffer($ffi, $stdDev, true);
        $pc = null;
        if ($flat !== null) {
            $pc = Library::numberBuffer($ffi, $flat, true);
        }
        $detail = $ffi->new('rm_sections_error_detail');
        $outValue = $ffi->new('float[3]');
        $outStd = $ffi->new('float[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('float[9]');
        $status = $ffi->rm_sections_principal_f32_propagate(
            $ffi->cast('float*', $pv),
            $ffi->cast('float*', $ps),
            $pc === null ? null : $ffi->cast('float*', $pc),
            $ffi->cast('float*', $outValue),
            $ffi->cast('float*', $outStd),
            $ffi->cast('int32_t*', $outNote),
            $ffi->cast('float*', $outGrad),
            \FFI::addr($detail)
        );
        Library::raiseIfError($ffi, $status, $detail);
        $items = [];
        for ($o = 0; $o < 3; $o++) {
            $grad = [];
            for ($i = 0; $i < 3; $i++) {
                $grad[] = (float) $outGrad[$o * 3 + $i];
            }
            $note = (int) $outNote[$o];
            $text = $note === 0 ? '' : Sections::noteText($note);
            $items[] = MeasuredOut::fromParts((float) $outValue[$o], (float) $outStd[$o], $note, $grad, ['ixx', 'iyy', 'ixy'], $text);
        }
        $alive = false;
        foreach ($items as $item) {
            if ($item->isAvailable()) { $alive = true; }
        }
        if (!$alive) {
            $reason = $items[0]->noteText;
            throw new SectionsException(Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, 0, 0, 0, 0, 0.0, 0.0, 'principal', $reason);
        }
        return new PrincipalU($items[0], $items[1], $items[2]);
    }
}
