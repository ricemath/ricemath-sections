package body Ricemath_Sections.Libm is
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

   function Atan2 (Y, X : Real) return Real is
   begin
      if Y = 0.0 then
         if Real'Copy_Sign (1.0, X) < 0.0 then
            return Real'Copy_Sign (Pi, Y);
         end if;
         return Y;
      end if;
      return Elementary.Arctan (Y, X);
   end Atan2;

   function Hypot (X, Y : Real) return Real is
      A : constant Real := Real'Max (abs X, abs Y);
      B : constant Real := Real'Min (abs X, abs Y);
   begin
      if abs X > Real'Last then
         return abs X;
      elsif abs Y > Real'Last then
         return abs Y;
      elsif Is_Nan (X) then
         return X;
      elsif Is_Nan (Y) then
         return Y;
      elsif A = 0.0 then
         return 0.0;
      end if;
      return A * Sqrt (1.0 + (B / A) * (B / A));
   end Hypot;

   --  Ada provides the IEEE fused multiply-add as a machine intrinsic.
   function Mul_Add (X, Y, Z : Real) return Real is
      function Fma_32 (A, B, C : Float) return Float
      with Import, Convention => Intrinsic, External_Name => "__builtin_fmaf";
      function Fma_64 (A, B, C : Long_Float) return Long_Float
      with Import, Convention => Intrinsic, External_Name => "__builtin_fma";
   begin
      if Real'Machine_Mantissa <= Float'Machine_Mantissa then
         return Real (Fma_32 (Float (X), Float (Y), Float (Z)));
      end if;
      return Real (Fma_64 (Long_Float (X), Long_Float (Y), Long_Float (Z)));
   end Mul_Add;
end Ricemath_Sections.Libm;
