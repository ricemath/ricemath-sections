with Interfaces;

package body Ricemath_Sections.Torsion is
   use Errors;
   use Math;

   Lambda5_64 : constant Long_Float := 1.0045237627951396;
   Limit_64   : constant Long_Float := 8.673617379884035E-19;

   function Invalid (Name, Reason : String) return Torsion_Result
   is (Ok    => False,
       Fault =>
         (Kind   => Invalid_Input,
          Name   => To_Text (Name),
          Reason => To_Text (Reason)));

   function Bad_Length (Name : String) return Torsion_Result
   is (Invalid (Name, "must be finite and greater than 0"));

   function Positive (V : Real) return Torsion_Result is
   begin
      if Is_Finite (V) and then V >= Min_Positive then
         return (Ok => True, Fault => (Kind => Zero_Area), Value => V);
      end if;
      return
        (Ok => False, Fault => (Kind => Out_Of_Range, Field => To_Text ("j")));
   end Positive;

   function Good (V : Real) return Boolean
   is (Is_Finite (V) and then V > 0.0);

   --  Ok when both inputs are good; else the error for the first bad one.
   function Check
     (N1 : String; V1 : Real; N2 : String := ""; V2 : Real := 1.0)
      return Torsion_Result
   is (if not Good (V1) then Bad_Length (N1)
       elsif not Good (V2) then Bad_Length (N2)
       else (Ok => True, Fault => (Kind => Zero_Area), Value => 0.0));

   function Torsion_Circle (Diameter : Real) return Torsion_Result is
   begin
      if not Good (Diameter) then
         return Bad_Length ("diameter");
      end if;
      return
        Positive
          (Pi
           / From_F64 (32.0)
           * (Diameter * Diameter)
           * (Diameter * Diameter));
   end Torsion_Circle;

   function Torsion_Hollow_Circle
     (Diameter, Thickness : Real) return Torsion_Result
   is
      Di : Real;
   begin
      Chk := Check ("diameter", Diameter, "thickness", Thickness);
      if not Chk.Ok then
         return Chk;
      elsif not (Thickness + Thickness < Diameter) then
         return
           Invalid
             ("thickness",
              "must be less than half of the dimension it sits in");
      end if;
      Di := Diameter - Two * Thickness;
      return
        Positive
          (Pi
           / From_F64 (8.0)
           * Thickness
           * (Diameter - Thickness)
           * (Diameter * Diameter + Di * Di));
   end Torsion_Hollow_Circle;

   function Torsion_Ellipse (Width, Height : Real) return Torsion_Result is
      A, B, T : Real;
   begin
      Chk := Check ("width", Width, "height", Height);
      if not Chk.Ok then
         return Chk;
      end if;
      A := Width / Two;
      B := Height / Two;
      T := A * B;
      return Positive (Pi * T * (T * T / (A * A + B * B)));
   end Torsion_Ellipse;

   function Torsion_Equilateral_Triangle (Side : Real) return Torsion_Result is
   begin
      if not Good (Side) then
         return Bad_Length ("side");
      end if;
      return
        Positive
          (Sqrt (From_F64 (3.0))
           * (Side * Side)
           * (Side * Side)
           / From_F64 (80.0));
   end Torsion_Equilateral_Triangle;

   function Torsion_Rectangle (Width, Height : Real) return Torsion_Result is
      Big, Small, Lambda5, Limit, Tail, X, N5, Term, Pi2, Bracket : Real;
      N64                                                         : Long_Float;
   begin
      Chk := Check ("width", Width, "height", Height);
      if not Chk.Ok then
         return Chk;
      end if;
      Big := Real'Max (Width, Height);
      Small := Real'Min (Width, Height);
      Lambda5 := From_F64 (Lambda5_64);
      Limit := From_F64 (Limit_64) * Lambda5;
      Tail := Zero;
      for K in 0 .. 2000 loop
         N64 := Long_Float (2 * K + 1);
         X :=
           From_U32 (Interfaces.Unsigned_32 (2 * K + 1))
           * Pi
           * Big
           / (Two * Small);
         N5 := From_F64 ((N64 * N64) * (N64 * N64) * N64);
         Term := Two / (Exp (Two * X) + One) / N5;
         Tail := Tail + Term;
         exit when Term <= Limit;
      end loop;
      Pi2 := Pi * Pi;
      Bracket :=
        One
        / From_F64 (3.0)
        - From_F64 (64.0)
          / (Pi2 * Pi2 * Pi)
          * (Small / Big)
          * (Lambda5 - Tail);
      return Positive (Big * Small * Small * Small * Bracket);
   end Torsion_Rectangle;

   --  Same check and order as the Rust check_segments; Ok means valid.
   function Check_Segments (S : Segments) return Torsion_Result is
   begin
      for E of S loop
         if not Good (E.Length) or else not Good (E.Thickness) then
            return Invalid ("segments", "must be finite and greater than 0");
         end if;
      end loop;
      if S'Length = 0 then
         return Invalid ("segments", "must not be empty");
      end if;
      return (Ok => True, Fault => (Kind => Zero_Area), Value => 0.0);
   end Check_Segments;

   function Torsion_Thin_Wall_Closed
     (Enclosed_Area : Real; S : Segments) return Torsion_Result
   is
      Sum : Real := Zero;
   begin
      if not Good (Enclosed_Area) then
         return Bad_Length ("enclosed_area");
      elsif not Check_Segments (S).Ok then
         return Check_Segments (S);
      end if;
      for E of S loop
         Sum := Sum + E.Length / E.Thickness;
      end loop;
      return Positive (From_F64 (4.0) * Enclosed_Area * Enclosed_Area / Sum);
   end Torsion_Thin_Wall_Closed;

   function Torsion_Thin_Wall_Open_Approx (S : Segments) return Torsion_Result
   is
      Sum : Real := Zero;
   begin
      if not Check_Segments (S).Ok then
         return Check_Segments (S);
      end if;
      for E of S loop
         Sum := Sum + E.Length * E.Thickness * E.Thickness * E.Thickness;
      end loop;
      return Positive (Sum / From_F64 (3.0));
   end Torsion_Thin_Wall_Open_Approx;
end Ricemath_Sections.Torsion;
