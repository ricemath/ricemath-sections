with Ricemath_Sections.Polygon;

generic
   type Real is digits <>;
package Ricemath_Sections.Formed with
    SPARK_Mode => Off  --  Exact section moments use floating point arithmetic.
is
   package Geometry is new Ricemath_Sections.Polygon (Real);
   subtype Section_Result is Geometry.Section_Result;
   --  Length inputs use one unit L; slope is dimensionless. Section fields
   --  use L, L**2, L**3 and L**4. Plastic moduli are absent.
   --  Invalid_Input names the first bad dimension, radius or slope;
   --  Out_Of_Range reports results outside Real. No exception is returned.
   function Channel_Filleted
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Root_Radius : Real)
      return Section_Result;
   function Tee_Filleted
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Root_Radius : Real)
      return Section_Result;
   function Angle_Filleted
     (Leg_X, Leg_Y, Thickness, Root_Radius : Real) return Section_Result;
   --  Equal-leg angle (the Rust Angle::equal form): leg and thickness, with
   --  Invalid_Input for leg or thickness, and thickness not below the leg.
   function Angle_Equal (Leg, Thickness : Real) return Section_Result;
   --  Hollow rectangle with concentric rounded corners. Errors: Invalid_Input
   --  for width, height, thickness or outer_radius (t < r, 2r < each side).
   function Hollow_Rectangle_Rounded
     (Width, Height, Thickness, Outer_Radius : Real) return Section_Result;
   --  Symmetric I shape with four root fillets. Radius: finite, positive,
   --  2r < depth - 2 tf and 2r < flange_width - web_thickness.
   function IShape_Symmetric_Filleted
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Root_Radius : Real)
      return Section_Result;
   function IShape_Symmetric_Tapered
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Slope : Real)
      return Section_Result;
   function Channel_Tapered
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness, Slope : Real)
      return Section_Result;
   --  The plain shapes, from the origin at the lower left of the box. Each
   --  function checks its dimensions in the order of its parameters and gives
   --  Invalid_Input with the first bad name, or Out_Of_Range. Lengths use one
   --  unit L. Plastic moduli are absent. Regular_Polygon takes at least 3
   --  sides.
   function Rectangle (Width, Height : Real) return Section_Result;
   function Circle (Diameter : Real) return Section_Result;
   function Hollow_Circle (Diameter, Thickness : Real) return Section_Result;
   function Hollow_Rectangle
     (Width, Height, Thickness : Real) return Section_Result;
   --  Circular_Sector and Circular_Segment take a radius and a half angle in
   --  radians in (0, Pi]; Semicircle takes the diameter of the flat side.
   function Circular_Sector (Radius, Half_Angle : Real) return Section_Result;
   function Circular_Segment (Radius, Half_Angle : Real) return Section_Result;
   function Semicircle (Diameter : Real) return Section_Result;
   function Ellipse (Width, Height : Real) return Section_Result;
   function Hollow_Ellipse
     (Width, Height, Inner_Width, Inner_Height : Real) return Section_Result;
   function Triangle
     (Base_Length, Height, Apex_Offset : Real) return Section_Result;
   function Trapezoid
     (Bottom_Width, Top_Width, Height : Real) return Section_Result;
   function Regular_Polygon
     (Sides : Positive; Circumradius : Real) return Section_Result;
   function IShape
     (Depth,
      Top_Width,
      Top_Thickness,
      Bottom_Width,
      Bottom_Thickness,
      Web_Thickness : Real) return Section_Result;
   function IShape_Symmetric
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real)
      return Section_Result;
   function Channel
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real)
      return Section_Result;
   function Tee
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real)
      return Section_Result;
   function Angle (Leg_X, Leg_Y, Thickness : Real) return Section_Result;
   function Z_Shape
     (Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real)
      return Section_Result;
end Ricemath_Sections.Formed;
