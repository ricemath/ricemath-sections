with Ada.Exceptions;
with Ada.Numerics;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Sections;
with Ricemath_Fixture;
with Ricemath_Sections.Errors;
with Ricemath_Sections.Libm;
with Ricemath_Sections.Types_Float;
with Ricemath_Sections.Types_Long_Float;

package body Ricemath_Tests is
   use Ricemath_Sections.Errors;

   --  The version line of Cargo.toml, read from the repository root.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 10 and then Line (1 .. 10) = "version = " then
               Ada.Text_IO.Close (File);
               return Line (12 .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Ricemath_Sections.Version = Cargo_Version,
         "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Invalid : constant Error :=
        (Kind   => Invalid_Input,
         Name   => To_Text ("width"),
         Reason => To_Text ("must be finite and greater than 0"));
      Few     : constant Error := (Kind => Too_Few_Vertices, Count => 2);
      Zero    : constant Error := (Kind => Zero_Area);
      Range_E : constant Error :=
        (Kind => Out_Of_Range, Field => To_Text ("ixx"));
   begin
      AUnit.Assertions.Assert
        (Message (Invalid)
         = "invalid input width: must be finite and greater than 0",
         "invalid input text");
      AUnit.Assertions.Assert
        (Message (Few) = "a polygon needs at least 3 vertices, got 2",
         "too few vertices text");
      AUnit.Assertions.Assert
        (Message ((Kind => Too_Few_Vertices, Count => 0))
         = "a polygon needs at least 3 vertices, got 0",
         "too few vertices text, count 0");
      AUnit.Assertions.Assert
        (Message ((Kind => Too_Few_Vertices, Count => 1234))
         = "a polygon needs at least 3 vertices, got 1234",
         "too few vertices text, count 1234");
      AUnit.Assertions.Assert (Message (Zero) = "the area is 0", "zero area");
      AUnit.Assertions.Assert
        (Message (Range_E)
         = "result ixx is out of the range of the float type",
         "out of range text");
   end Test_Error_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Sections;
      use Ada.Strings.Fixed;
      SF : Types_Float.Section;
      SL : Types_Long_Float.Section;
   begin
      AUnit.Assertions.Assert
        (Batch_Chunk = Natural'Value ("64"), "Batch_Chunk");
      AUnit.Assertions.Assert (not SF.Zpx.Present, "Float Zpx absent");
      AUnit.Assertions.Assert (not SL.Zpy.Present, "Long_Float Zpy absent");
      AUnit.Assertions.Assert (SF.Area = 0.0 and SL.Area = 0.0, "defaults");
      AUnit.Assertions.Assert (Index (Version, ".") = 2, "Version shape");
   end Test_Constants;

   use AUnit.Assertions;
   use Ricemath_Fixture;
   --  Given each fixture and type, reading and replay use the Go counts and row tolerance.
   procedure Check_File (Path : String; Rows : Natural; Eps : Long_Float) is
      Tab : constant Table := Read (Path);
      V : Long_Float;
      P : Boolean;
   begin
      Assert (Row_Count (Tab) = Rows, "Go row count: " & Path);
      Assert (Column (Tab, "item") = 1 and Column (Tab, "absent") = 0, "columns");
      for R in 1 .. Row_Count (Tab) loop
         if Field (Tab, R, Column (Tab, "error")) = "-" then
            for C in 6 .. Column (Tab, "k") - 1 loop
               declare
                  Name : constant String := Field_Name (Tab, C);
               begin
                  Parse (Field (Tab, R, C), V, P);
                  Assert (Matches (Tab, R, Name, V, Eps, P), "replay " & Path & R'Image & Name);
                  if P and V > 0.0 and (Name = "area" or Name = "j") then
                     Assert (not Matches (Tab, R, Name, V * 2.0, Eps), "wrong result");
                  elsif P and Name = "theta" then
                     Assert (Matches (Tab, R, Name, V + Long_Float (Ada.Numerics.Pi), Eps),
                             "angle wraps by pi");
                  end if;
               end;
            end loop;
         end if;
      end loop;
   end Check_File;
   procedure Test_Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad_fixture.tsv";
      Tab : constant Character := Character'Val (9);
      Seen, P : Boolean := False;
      V : Long_Float;
   begin
      for I in 1 .. 3 loop
         declare
            Base : constant String := (case I is when 1 => "sections",
               when 2 => "torsion", when others => "plastic");
            Rows : constant Natural := (case I is when 1 => 544, when 2 => 110, when others => 15);
         begin
            Check_File ("tests/fixtures/" & Base & ".tsv", Rows, Long_Float'Model_Epsilon);
            Check_File ("tests/fixtures/" & Base & "_f32.tsv", Rows, Long_Float (Float'Model_Epsilon));
         end;
      end loop;
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & Tab & "b");
      Ada.Text_IO.Put_Line (File, "1" & Tab & "");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         declare
            Unused : constant Table := Read (Path);
         begin
            null;
         end;
      exception
         when E : Fixture_Error =>
            Seen := Ada.Exceptions.Exception_Message (E) = Path & ": line 4 has 1 fields, want 2";
      end;
      Assert (Seen, "bad row names line; empty trailing field is accepted");
      Assert (Field ((Columns => Line_Vectors.Empty_Vector,
         Rows => Line_Vectors.To_Vector ("x" & Tab, 1)), 1, 2) = "", "empty trailing field");
      Parse ("NaN", V, P);
      Assert (P and V /= V and Within (V, V, 32.0, 1.0E-16, 1.0), "NaN");
      Parse ("-inf", V, P);
      Assert (P and V < 0.0 and V * 0.5 = V, "-infinity");
      Assert (not Within (V, 1.0, 32.0, 1.0E-16, -V), "infinity against finite");
      Parse ("*", V, P);
      Assert (not P, "star");
      Parse ("2.5e-3", V, P);
      Assert (P and V = 0.0025, "number");
      Assert (Within (1.0, 1.0 + 4.0E-16, 4.0, 2.0E-16, 1.0), "inside tolerance");
      Assert (not Within (1.0, 1.1, 4.0, 2.0E-16, 1.0), "outside tolerance");
   end Test_Fixtures;
   generic
      type Real is digits <>;
   procedure Check_Math (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Math (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Math is new Ricemath_Sections.Libm (Real);
      use Math;
      V : Long_Float;
      P : Boolean;
      procedure Near (Got, Want : Real) is
      begin
         Assert (Within (Long_Float (Got), Long_Float (Want), 32.0,
            Long_Float (Epsilon), Long_Float (Real'Max (1.0, abs Want))), "float helper");
      end Near;
   begin
      --  Given both float types, helpers meet the fixture bound on Rust/Go test values.
      Near (Sqrt (2.0), Real (Long_Float'(1.4142135623730951)));
      Near (Sin (0.0), 0.0);
      Near (Cos (0.0), 1.0);
      Near (Atan2 (1.0, 0.0), Pi * Half);
      Near (Atan2 (0.0, 0.0), 0.0);
      Near (Atan2 (0.0, Real'Copy_Sign (0.0, -1.0)), Pi);
      Near (Atan2 (Real'Copy_Sign (0.0, -1.0), -1.0), -Pi);
      Near (Atan2 (1.0, -1.0), Pi * 0.75);
      Near (Atan2 (-1.0, -1.0), -Pi * 0.75);
      Near (Hypot (3.0, 4.0), 5.0);
      Near (Hypot (0.0, 0.0), 0.0);
      Near (Exp (0.0), 1.0);
      Near (Tanh (0.0), 0.0);
      Near (Mul_Add (Two, 3.0, One), 7.0);
      Assert (Mul_Add (One + Epsilon, One - Epsilon, -One) = -(Epsilon * Epsilon), "fused");
      Near (From_F64 (0.1), 0.1);
      Near (From_U32 (7), 7.0);
      Near (Real (To_F64 (Half)), Half);
      Near (Absolute (-2.5), 2.5);
      Assert (Is_Finite (Max) and not Is_Nan (Min_Positive), "constants");
      Parse ("nan", V, P);
      Assert (Is_Nan (From_F64 (V)), "NaN flag");
      Parse ("inf", V, P);
      Assert (not Is_Finite (From_F64 (V)), "infinite flag");
      for I in 1 .. 4 loop
         declare
            X : constant Real := Real (I) * Half;
         begin
            Near (Sin (X)**2 + Cos (X)**2, One);
            Near (Hypot (X, X), X * Sqrt (Two));
            Near (Tanh (X), (Exp (Two * X) - One) / (Exp (Two * X) + One));
            Near (Hypot (X * (Real'Last / 8.0), X * (Real'Last / 8.0)) / (Real'Last / 8.0), X * Sqrt (Two));
            Near (Hypot (X * Min_Positive, X * Min_Positive) / Min_Positive, X * Sqrt (Two));
         end;
      end loop;
   end Check_Math;
   procedure Test_Math_Float is new Check_Math (Float);
   procedure Test_Math_Long is new Check_Math (Long_Float);

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Error_Texts'Access, "Error texts equal the Rust text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Access, "Constants and structs, both float types");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Fixtures'Access, "Fixture reader and replay");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Math_Float'Access, "Float helpers");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Math_Long'Access, "Long_Float helpers");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Sections");
   end Name;
end Ricemath_Tests;
