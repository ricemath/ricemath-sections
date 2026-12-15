with Ricemath_Sections.Polygon;
with Ricemath_Sections.Errors;

generic
   type Real is digits <>;
package Ricemath_Sections.Plastic with
    SPARK_Mode => Off  --  Edge integrals and bisection use float arithmetic.
is
   package Geometry is new Ricemath_Sections.Polygon (Real);
   subtype Points is Geometry.Points;
   type Plastic_Result (Ok : Boolean := False) is record
      Fault : Errors.Error;
      case Ok is
         when True =>
            Value : Geometry.Values.Plastic;

         when False =>
            null;
      end case;
   end record;
   --  Bisect to half area. Clipped edges add (xa+xb)*dy/2 to area and
   --  dy*(2*xa*ua+xa*ub+xb*ua+2*xb*ub)/6 to moment, where u = axis-y.
   --  Add moments of both sides. Moduli: length**3; neutral axes: length.
   --  Errors: Too_Few_Vertices, Invalid_Input vertices (must be finite),
   --  Zero_Area, Out_Of_Range zpx, zpy, x_pna, y_pna, in that order.
   --  Moduli must be normal and positive; all outputs must be finite.
   --  Either winding is accepted; self-intersections are not checked.
   function Polygon_Plastic (Vertices : Points) return Plastic_Result;
end Ricemath_Sections.Plastic;
