with Ricemath_Sections.Types;
with Ricemath_Sections.Libm;

generic
   type Real is digits <>;
package Ricemath_Sections.Transform with
    SPARK_Mode => Off  --  Moment transforms use floating point arithmetic.
is
   package Values is new Ricemath_Sections.Types (Real);
   package Math is new Ricemath_Sections.Libm (Real);

   --  Units: moments in length**4, area in length**2, offsets in length,
   --  angles in radians. No function checks input; nonfinite values flow
   --  through the arithmetic. No function raises an error.

   --  Parallel-axis rule, the centroid at (Dx, Dy) from the new axes:
   --  ixx + area dy**2, iyy + area dx**2, ixy + area dx dy.
   function Shift
     (M : Values.Moments; Area, Dx, Dy : Real) return Values.Moments;

   --  Axes turned by Angle, counterclockwise:
   --  iuu = (ixx+iyy)/2 + (ixx-iyy)/2 cos 2a - ixy sin 2a,
   --  ivv = (ixx+iyy)/2 - (ixx-iyy)/2 cos 2a + ixy sin 2a,
   --  iuv = (ixx-iyy)/2 sin 2a + ixy cos 2a. Angle 0 returns M unchanged.
   function Rotate (M : Values.Moments; Angle : Real) return Values.Moments;

   --  Principal moments i1 >= i2 and the angle theta of the i1 axis in
   --  (-pi/2, pi/2]: r = hypot((ixx-iyy)/2, ixy), i1,2 = (ixx+iyy)/2 +- r,
   --  theta = atan2(-2 ixy, ixx-iyy)/2. For ixy = 0 theta is 0 or pi/2.
   function Principal (M : Values.Moments) return Values.Principal;
end Ricemath_Sections.Transform;
