package body Ricemath_Sections.Libm is
   function Atan2 (Y, X : Real) return Real is
   begin
      --  Keep IEEE nonfinite values outside elementary-function contracts.
      if Is_Nan (Y) or else Is_Nan (X) then
         return Y + X;
      elsif abs Y > Real'Last then
         if abs X > Real'Last then
            return
              Elementary.Arctan
                (Real'Copy_Sign (1.0, Y), Real'Copy_Sign (1.0, X));
         end if;
         return Real'Copy_Sign (Pi * Half, Y);
      elsif abs X > Real'Last then
         return Real'Copy_Sign ((if X > 0.0 then 0.0 else Pi), Y);
      elsif Y = 0.0 then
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
