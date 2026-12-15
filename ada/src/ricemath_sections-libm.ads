--  Float helpers. Math functions use the Ada elementary functions.

with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Sections.Libm with
    SPARK_Mode => Off  --  Elementary functions use floating point arithmetic.
is
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_64           : constant Long_Float := Ada.Numerics.Pi;
   Pi              : constant Real := Real (Pi_64);
   Epsilon         : constant Real := Real'Model_Epsilon;
   Min_Positive    : constant Real :=
     Real (Real'Machine_Radix)**(Real'Machine_Emin - 1);
   Max             : constant Real := Real'Last;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   function From_F64 (X : Long_Float) return Real
   is (Real (X));
   function From_U32 (X : Interfaces.Unsigned_32) return Real
   is (Real (X));
   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));
   function Absolute (X : Real) return Real
   is (abs X);
   function Is_Nan (X : Real) return Boolean
   is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);

   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Sqrt (X : Real) return Real renames Elementary.Sqrt;
   function Sin (X : Real) return Real renames Elementary.Sin;
   function Cos (X : Real) return Real renames Elementary.Cos;
   function Exp (X : Real) return Real renames Elementary.Exp;
   function Tanh (X : Real) return Real renames Elementary.Tanh;
   function Atan2 (Y, X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
   function Mul_Add (X, Y, Z : Real) return Real;
end Ricemath_Sections.Libm;
