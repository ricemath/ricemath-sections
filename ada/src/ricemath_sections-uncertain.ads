--  Optional: numbers with an uncertainty. A program that does not use this
--  package does not change. Each function has the name of the plain function
--  and takes one Measured (Value, Std_Dev) for each input, in the order of
--  the plain function. The value of an output has the same bits as the plain
--  result. Output variance = sum over i and j of g(i) g(j) u(i) u(j) r(i,j);
--  Corr is the correlation matrix (no matrix: the inputs are independent).
--  Std_Dev 0 is an exact input. The unit of Std_Dev is the unit of its input.
--  ALWAYS READ the Note of each output: a result without an error can still
--  carry the note Near_Limit (the result is valid; the input at Note.Input is
--  within 2 standard deviations of its limit, or a formula seam is that
--  near). To read the value of an unavailable output raises
--  Unavailable_Output.
with Ricemath_Sections.Errors;
with Ricemath_Sections.Libm;
with Ricemath_Sections.Torsion;
with Ricemath_Sections.Transform;

generic
   type Real is digits <>;
package Ricemath_Sections.Uncertain with
    SPARK_Mode => Off  --  Closed forms and series use float arithmetic.
is
   package Plain_Torsion is new Ricemath_Sections.Torsion (Real);
   package Plain_Transform is new Ricemath_Sections.Transform (Real);
   package Math is new Ricemath_Sections.Libm (Real);

   Unavailable_Output : exception;

   --  One measured number.
   type Measured is record
      Value, Std_Dev : Real;
   end record;

   --  Correlation matrix of the inputs, n x n; the empty matrix means none.
   type Matrix is array (Positive range <>, Positive range <>) of Real;
   No_Correlation : constant Matrix (1 .. 0, 1 .. 0) :=
     [others => [others => 0.0]];

   type Note_Kind is (None, Near_Limit, Unavailable);

   --  Input is the position of the input (counted from 1), or 0.
   type Note is record
      Kind  : Note_Kind := None;
      Input : Natural := 0;
   end record;

   --  The text of a note: "" for None, "near_limit: input 2", "unavailable".
   function Image (N : Note) return String;

   type Gradient is array (1 .. 6) of Real;

   --  One output: value, standard deviation, note and the gradient (the
   --  partial derivative of each input; Count entries are used).
   type Output is record
      Value, Std_Dev : Real := 0.0;
      Note           : Uncertain.Note;
      Count          : Natural := 0;
      Grad           : Gradient := [others => 0.0];
   end record;

   --  The value of an output; raises Unavailable_Output if it has none.
   function Value_Of (O : Output) return Real;

   type Result (Ok : Boolean := False) is record
      Fault : Errors.Error;
      case Ok is
         when True =>
            Item : Output;

         when False =>
            null;
      end case;
   end record;

   type Moments_Output is record
      Ixx, Iyy, Ixy : Output;
   end record;

   type Moments_Result (Ok : Boolean := False) is record
      Fault : Errors.Error;
      case Ok is
         when True =>
            Item : Moments_Output;

         when False =>
            null;
      end case;
   end record;

   function Torsion_Circle
     (Diameter : Measured; Corr : Matrix := No_Correlation) return Result;
   function Torsion_Hollow_Circle
     (Diameter, Thickness : Measured; Corr : Matrix := No_Correlation)
      return Result;
   function Torsion_Ellipse
     (Width, Height : Measured; Corr : Matrix := No_Correlation) return Result;
   function Torsion_Equilateral_Triangle
     (Side : Measured; Corr : Matrix := No_Correlation) return Result;
   function Torsion_Rectangle
     (Width, Height : Measured; Corr : Matrix := No_Correlation) return Result;
   function Shift
     (Ixx, Iyy, Ixy, Area, Dx, Dy : Measured; Corr : Matrix := No_Correlation)
      return Moments_Result;
   function Rotate
     (Ixx, Iyy, Ixy, Angle : Measured; Corr : Matrix := No_Correlation)
      return Moments_Result;

   --  The uncertain principal moments: I1 and I2 (with the near_limit note
   --  on Ixx when r is within 2 standard deviations of 0) and Theta, which is
   --  Unavailable where the angle jumps or is undefined.
   type Principal_Output is record
      I1, I2, Theta : Output;
   end record;

   type Principal_Result (Ok : Boolean := False) is record
      Fault : Errors.Error;
      case Ok is
         when True =>
            Item : Principal_Output;

         when False =>
            null;
      end case;
   end record;

   function Principal
     (Ixx, Iyy, Ixy : Measured; Corr : Matrix := No_Correlation)
      return Principal_Result;
end Ricemath_Sections.Uncertain;
