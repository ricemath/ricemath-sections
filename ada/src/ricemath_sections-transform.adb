package body Ricemath_Sections.Transform is
   use Math;
   function Shift
     (M : Values.Moments; Area, Dx, Dy : Real) return Values.Moments is
   begin
      return
        (M.Ixx + Area * Dy * Dy,
         M.Iyy + Area * Dx * Dx,
         M.Ixy + Area * Dx * Dy);
   end Shift;
   function Rotate (M : Values.Moments; Angle : Real) return Values.Moments is
      A2, S, C, Mean, Half : Real;
   begin
      if Angle = Zero then
         return M;
      end if;
      A2 := Angle + Angle;
      if Is_Finite (A2) then
         S := Sin (A2);
         C := Cos (A2);
      else
         --  Ada's elementary functions require finite arguments.
         --  IEEE subtraction gives the NaN that Rust propagates here.
         S := A2 - A2;
         C := S;
      end if;
      Mean := (M.Ixx + M.Iyy) * Math.Half;
      Half := (M.Ixx - M.Iyy) * Math.Half;
      return
        (Mean + Half * C - M.Ixy * S,
         Mean - Half * C + M.Ixy * S,
         Half * S + M.Ixy * C);
   end Rotate;
   function Principal (M : Values.Moments) return Values.Principal is
      Mean, R, Half_Pi, Theta : Real;
   begin
      if M.Ixy = Zero then
         if M.Ixx >= M.Iyy then
            return (I1 => M.Ixx, I2 => M.Iyy, Theta => Zero);
         end if;
         return (I1 => M.Iyy, I2 => M.Ixx, Theta => Pi * Math.Half);
      end if;
      Mean := (M.Ixx + M.Iyy) * Math.Half;
      R := Hypot ((M.Ixx - M.Iyy) * Math.Half, M.Ixy);
      Half_Pi := Pi * Math.Half;
      Theta := Atan2 (-(M.Ixy + M.Ixy), M.Ixx - M.Iyy) * Math.Half;
      if Theta <= -Half_Pi then
         Theta := Half_Pi;
      end if;
      return (I1 => Mean + R, I2 => Mean - R, Theta => Theta);
   end Principal;
end Ricemath_Sections.Transform;
