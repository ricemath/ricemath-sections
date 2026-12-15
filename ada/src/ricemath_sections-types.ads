--  The public structs of the Rust crate, generic over the float type.

generic
   type Real is digits <>;
package Ricemath_Sections.Types with
    SPARK_Mode => Off  --  Real is a float type: no proof of float code.
is
   --  An optional value (Rust Option).
   type Optional_Real (Present : Boolean := False) is record
      case Present is
         when True =>
            Value : Real := 0.0;

         when False =>
            null;
      end case;
   end record;

   --  Rust Section.
   type Section is record
      Area, Cx, Cy, Ixx, Iyy, Ixy, Polar, I1, I2, Theta : Real := 0.0;
      Rx, Ry, R1, R2                                    : Real := 0.0;
      C_Left, C_Right, C_Bottom, C_Top                  : Real := 0.0;
      Zx_Bottom, Zx_Top, Zy_Left, Zy_Right              : Real := 0.0;
      Zpx, Zpy                                          : Optional_Real;
   end record;

   --  Rust Plastic.
   type Plastic is record
      Zpx, Zpy, X_Pna, Y_Pna : Real := 0.0;
   end record;

   --  Rust Moments.
   type Moments is record
      Ixx, Iyy, Ixy : Real := 0.0;
   end record;

   --  Rust Principal.
   type Principal is record
      I1, I2, Theta : Real := 0.0;
   end record;
end Ricemath_Sections.Types;
