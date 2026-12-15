with Ricemath_Sections.Types;
with Ricemath_Sections.Errors;
with Ricemath_Sections.Libm;

generic
   type Real is digits <>;
package Ricemath_Sections.Polygon with
    SPARK_Mode => Off  --  Boundary integrals use floating point arithmetic.
is
   package Values is new Ricemath_Sections.Types (Real);
   package Math is new Ricemath_Sections.Libm (Real);
   type Point is record
      X, Y : Real;
   end record;
   type Points is array (Natural range <>) of Point;
   type Section_Result (Ok : Boolean := False) is record
      Fault : Errors.Error;
      case Ok is
         when True =>
            Value : Values.Section;

         when False =>
            null;
      end case;
   end record;
   --  Green edge sums give area /2, centroid /6A, moments /12 and /24.
   --  Coordinates and radii: length; area: length**2; moments: length**4;
   --  moduli: length**3; theta: radians. Plastic moduli are absent.
   --  Errors: Too_Few_Vertices, Invalid_Input vertices (must be finite),
   --  Zero_Area, Out_Of_Range for nonfinite or subnormal positive results.
   --  Either winding is accepted; self-intersections are not checked.
   function Polygon (Vertices : Points) return Section_Result;
end Ricemath_Sections.Polygon;
