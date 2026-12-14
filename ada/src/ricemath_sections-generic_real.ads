with Interfaces;

generic
   type Real is digits <>;
   --  Float arithmetic must retain the caller's precision and operation order.
package Ricemath_Sections.Generic_Real with SPARK_Mode => Off is
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_C64          : constant Long_Float := 16#3.243f6a8885a3#E+0;
   Pi              : constant Real := Real (Pi_C64);
   Epsilon         : constant Real := Real'Model_Epsilon;
   Min_Positive    : constant Real := Real'Model_Small;
   Max             : constant Real := Real'Last;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   type Optional_Real (Present : Boolean := False) is record
      case Present is
         when True =>
            Value : Real;

         when False =>
            null;
      end case;
   end record;

   --  Centroidal moments, principal moments, and principal axis angle.
   type Moments is record
      Ixx, Iyy, Ixy : Real;
   end record;
   type Principal is record
      I1, I2, Theta : Real;
   end record;
   type Section is record
      Area, Cx, Cy                         : Real;
      Ixx, Iyy, Ixy, Polar                 : Real;
      I1, I2, Theta                        : Real;
      Rx, Ry, R1, R2                       : Real;
      C_Left, C_Right, C_Bottom, C_Top     : Real;
      Zx_Bottom, Zx_Top, Zy_Left, Zy_Right : Real;
      Zpx, Zpy                             : Optional_Real;
   end record;
   type Plastic is record
      Zpx, Zpy, X_Pna, Y_Pna : Real;
   end record;

   --  Checked shape storage. Constructors are added by the shape rows.
   type Rectangle (<>) is private;
   type Circle (<>) is private;
   type Hollow_Circle (<>) is private;
   type Hollow_Rectangle (<>) is private;
   type Ellipse (<>) is private;
   type Hollow_Ellipse (<>) is private;
   type Triangle (<>) is private;
   type Trapezoid (<>) is private;
   type Regular_Polygon (<>) is private;
   type Circular_Sector (<>) is private;
   type Circular_Segment (<>) is private;
   type Semicircle (<>) is private;
   type I_Shape (<>) is private;
   type Channel (<>) is private;
   type Tee (<>) is private;
   type Angle (<>) is private;
   type Z_Shape (<>) is private;
   type Composite (<>) is private;

   --  An error result has no numeric value to read by mistake.
   generic
      type Value_Type is private;
   package Results is
      type Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Value_Type;

            when False =>
               Fault : Error;
         end case;
      end record;
   end Results;
   package Real_Results is new Results (Real);
   package Section_Results is new Results (Section);
   package Plastic_Results is new Results (Plastic);
private
   type Rectangle is record
      Width, Height : Real;
   end record;
   type Circle is record
      Diameter : Real;
   end record;
   type Hollow_Circle is record
      Diameter, Thickness : Real;
   end record;
   type Hollow_Rectangle is record
      Width, Height, Thickness, Outer_Radius : Real;
   end record;
   type Ellipse is record
      Width, Height : Real;
   end record;
   type Hollow_Ellipse is record
      Width, Height, Inner_Width, Inner_Height : Real;
   end record;
   type Triangle is record
      Base, Height, Apex_Offset : Real;
   end record;
   type Trapezoid is record
      Bottom_Width, Top_Width, Height : Real;
   end record;
   type Regular_Polygon is record
      Sides        : Interfaces.Unsigned_32;
      Circumradius : Real;
   end record;
   type Circular_Sector is record
      Radius, Half_Angle : Real;
   end record;
   type Circular_Segment is record
      Radius, Half_Angle : Real;
   end record;
   type Semicircle is record
      Diameter : Real;
   end record;
   type I_Shape is record
      Depth, Top_Width, Top_Thickness                            : Real;
      Bottom_Width, Bottom_Thickness, Web_Thickness, Root_Radius : Real;
   end record;
   type Channel is record
      Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real;
   end record;
   type Tee is record
      Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real;
   end record;
   type Angle is record
      Leg_X, Leg_Y, Thickness : Real;
   end record;
   type Z_Shape is record
      Depth, Flange_Width, Flange_Thickness, Web_Thickness : Real;
   end record;
   type Composite is record
      Count                               : Interfaces.Unsigned_32;
      Ox, Oy, S0, S1x, S1y, Sxx, Syy, Sxy : Real;
      X_Min, X_Max, Y_Min, Y_Max          : Real;
   end record;
end Ricemath_Sections.Generic_Real;
