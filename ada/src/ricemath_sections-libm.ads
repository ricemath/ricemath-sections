--  Ports of the libm functions that the Rust Float trait calls (libm
--  crate 0.2.16, MIT
--  licence; see the notice in the body). The Ada run time gives other
--  bits, so the code
--  follows the crate step by step. This part holds hypot for Long_Float.

package Ricemath_Sections.Libm with
    SPARK_Mode => Off  --  float arithmetic and bit conversion: no proof.
is
   --  sqrt (x*x + y*y) without overflow or underflow of the squares.
   function Hypot (X, Y : Long_Float) return Long_Float;

   --  The IEEE 754 bits of a value, and the value of bits.
   type Bits is mod 2**64;
   function To_Bits (X : Long_Float) return Bits;
   function From_Bits (B : Bits) return Long_Float;
end Ricemath_Sections.Libm;
