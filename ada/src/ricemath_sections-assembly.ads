with Ricemath_Sections.Formed;

generic
   type Real is digits <>;
package Ricemath_Sections.Assembly with
    SPARK_Mode => Off  --  Weighted section sums use floating point arithmetic.
is
   package Shapes is new Ricemath_Sections.Formed (Real);
   subtype Section_Result is Shapes.Section_Result;
   type Part is record
      Value         : Shapes.Geometry.Values.Section;
      Dx, Dy, Angle : Real := 0.0;
      Weight        : Real := 1.0;
   end record;
   type Parts is array (Natural range <>) of Part;
   --  Turn each section about its frame origin, then translate and weight it.
   --  Negative weights remove material; positive weights extend the bounds.
   --  Units: lengths L, angle radians, weight dimensionless;
   --  result fields as Section.
   --  Empty or nonpositive weighted area: Zero_Area. Invalid_Input for a
   --  nonfinite offset, angle or weight, or a zero weight. Out_Of_Range for
   --  invalid result fields. Plastic moduli are absent. No allocation.
   function Composite (Items : Parts) return Section_Result;
end Ricemath_Sections.Assembly;
