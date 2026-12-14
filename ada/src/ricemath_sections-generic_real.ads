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
end Ricemath_Sections.Generic_Real;
