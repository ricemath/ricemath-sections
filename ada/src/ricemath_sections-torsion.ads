with Ricemath_Sections.Errors;
with Ricemath_Sections.Libm;

generic
   type Real is digits <>;
package Ricemath_Sections.Torsion with
    SPARK_Mode => Off  --  Closed forms and series use float arithmetic.
is
   package Math is new Ricemath_Sections.Libm (Real);

   --  A wall segment: mid-line length and thickness.
   type Segment is record
      Length, Thickness : Real;
   end record;
   type Segments is array (Natural range <>) of Segment;

   --  A torsion constant, or the error that Rust returns.
   type Torsion_Result (Ok : Boolean := False) is record
      Fault : Errors.Error;
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            null;
      end case;
   end record;

   --  Units: lengths in one unit, the result J in length**4.
   --  Errors (all functions): Invalid_Input for a nonfinite or nonpositive
   --  input, in the order of the parameters; Out_Of_Range "j" when the
   --  result is nonfinite or below the smallest normal value.

   --  J = pi d**4 / 32.
   function Torsion_Circle (Diameter : Real) return Torsion_Result;

   --  J = pi/8 t (d-t) (d**2 + di**2), di = d - 2t.
   --  Invalid_Input "thickness" if 2 t >= d.
   function Torsion_Hollow_Circle
     (Diameter, Thickness : Real) return Torsion_Result;

   --  Full axes; a, b semiaxes, t = a b: J = pi t (t**2 / (a**2 + b**2)).
   function Torsion_Ellipse (Width, Height : Real) return Torsion_Result;

   --  J = sqrt(3) side**4 / 80.
   function Torsion_Equilateral_Triangle (Side : Real) return Torsion_Result;

   --  J = L S**3 [1/3 - (64/pi**5) (S/L) (lambda5 - tail)], odd n series
   --  stopped at 2**-60 lambda5, at most n = 4001.
   function Torsion_Rectangle (Width, Height : Real) return Torsion_Result;

   --  Bredt: J = 4 A**2 / sum (length / thickness).
   --  Invalid_Input "segments" if empty or an entry is not positive finite.
   function Torsion_Thin_Wall_Closed
     (Enclosed_Area : Real; S : Segments) return Torsion_Result;

   --  J = sum (length thickness**3) / 3. Errors as above ("segments").
   function Torsion_Thin_Wall_Open_Approx (S : Segments) return Torsion_Result;
end Ricemath_Sections.Torsion;
