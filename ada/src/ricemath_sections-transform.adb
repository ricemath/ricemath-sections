package body Ricemath_Sections.Transform is
   use Math;

   function Shift
     (M : Values.Moments; Area, Dx, Dy : Real) return Values.Moments is
   begin
      return
        (Ixx => M.Ixx + Area * Dy * Dy,
         Iyy => M.Iyy + Area * Dx * Dx,
         Ixy => M.Ixy + Area * Dx * Dy);
   end Shift;

   function Rotate (M : Values.Moments; Angle : Real) return Values.Moments is
      A2, S, C, Mean, Half : Real;
   begin
      if Angle = Zero then
         return M;
      end if;
      A2 := Angle + Angle;
      S := Sin (A2);
      C := Cos (A2);
      Mean := (M.Ixx + M.Iyy) * Math.Half;
      Half := (M.Ixx - M.Iyy) * Math.Half;
      return
        (Ixx => Mean + Half * C - M.Ixy * S,
         Iyy => Mean - Half * C + M.Ixy * S,
         Ixy => Half * S + M.Ixy * C);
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
