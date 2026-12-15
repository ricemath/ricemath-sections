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
   --  Green's theorem: area = sum(cross)/2.
   --  Centroid = sum(cross*(a+b))/(6*area).
   --  Moments use edge sums /12 and /24, then the parallel-axis rule.
   --  Units: coordinates length, area length**2, moments length**4,
   --  Radii length, elastic moduli length**3, theta radians.
   --  No plastic moduli.
   --  Errors in order: Too_Few_Vertices, Invalid_Input vertices (must be
   --  finite), Zero_Area, Out_Of_Range for nonfinite or subnormal results.
   --  Either winding is accepted. Self-intersections are not checked.
   function Polygon (Vertices : Points) return Section_Result;
end Ricemath_Sections.Polygon;
