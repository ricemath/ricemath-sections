--  Port of hypot from the Rust libm crate 0.2.16.
--  Copyright (c) 2018 Jorge Aparicio and the libm contributors. MIT licence:
--  Permission is hereby granted, free of charge, to any person
--  obtaining a copy of this
--  software and associated documentation files, to deal in the software
--  without
--  restriction, subject to the copyright notice and this permission
--  notice being
--  included in all copies. The software is provided "as is", without warranty.
--  The crate derives from the FreeBSD msun and musl libm (Sun
--  Microsystems notice kept
--  in the crate source).

with Ada.Numerics.Long_Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Ricemath_Sections.Libm is
   function Raw is new Ada.Unchecked_Conversion (Long_Float, Bits);
   function Cook is new Ada.Unchecked_Conversion (Bits, Long_Float);

   function To_Bits (X : Long_Float) return Bits
   is (Raw (X));

   function From_Bits (B : Bits) return Long_Float
   is (Cook (B));

   Split : constant Long_Float := 134_217_728.0 + 1.0;  --  2**27 + 1

   --  The square of X as a high and a low part.
   procedure Sq (X : Long_Float; Hi, Lo : out Long_Float) is
      Xc : constant Long_Float := X * Split;
      Xh : constant Long_Float := X - Xc + Xc;
      Xl : constant Long_Float := X - Xh;
   begin
      Hi := X * X;
      Lo := Xh * Xh - Hi + 2.0 * Xh * Xl + Xl * Xl;
   end Sq;

   function Hypot (X, Y : Long_Float) return Long_Float is
      X1p700  : constant Long_Float := From_Bits (16#6BB0_0000_0000_0000#);
      X1p_700 : constant Long_Float := From_Bits (16#1430_0000_0000_0000#);
      Abs_Mask : constant Bits := 16#7FFF_FFFF_FFFF_FFFF#;
      Ux      : Bits := To_Bits (X) and Abs_Mask;
      Uy      : Bits := To_Bits (Y) and Abs_Mask;
      Tmp     : Bits;
   begin
      if Ux < Uy then
         Tmp := Ux;
         Ux := Uy;
         Uy := Tmp;
      end if;
      declare
         Ex : constant Integer := Integer (Ux / 2**52);
         Ey : constant Integer := Integer (Uy / 2**52);
         A  : Long_Float := From_Bits (Ux);
         B  : Long_Float := From_Bits (Uy);
         Z  : Long_Float := 1.0;
         Hx, Lx, Hy, Ly : Long_Float;
      begin
         if Ey = 16#7FF# then
            return B;
         end if;
         if Ex = 16#7FF# or else Uy = 0 then
            return A;
         end if;
         if Ex - Ey > 64 then
            return A + B;
         end if;
         if Ex > 16#3FF# + 510 then
            Z := X1p700;
            A := A * X1p_700;
            B := B * X1p_700;
         elsif Ey < 16#3FF# - 450 then
            Z := X1p_700;
            A := A * X1p700;
            B := B * X1p700;
         end if;
         Sq (A, Hx, Lx);
         Sq (B, Hy, Ly);
         return
           Z
           * Ada.Numerics.Long_Elementary_Functions.Sqrt (Ly + Lx + Hy + Hx);
      end;
   end Hypot;
end Ricemath_Sections.Libm;
