with Ada.Exceptions;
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

   --  The row counts of the Go reader tests on the same files.
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Expect is record
         Name : access constant String;
         Rows : Natural;
      end record;
      Plastic  : aliased constant String := "plastic";
      Sections : aliased constant String := "sections";
      Torsion  : aliased constant String := "torsion";
      Wanted   : constant array (1 .. 3) of Expect :=
        [(Plastic'Access, 15), (Sections'Access, 544), (Torsion'Access, 110)];
   begin
      for E of Wanted loop
         for Suffix in 1 .. 2 loop
            declare
               File : constant String :=
                 "tests/fixtures/"
                 & E.Name.all
                 & (if Suffix = 1 then ".tsv" else "_f32.tsv");
               Tab  : constant Ricemath_Fixture.Table :=
                 Ricemath_Fixture.Read (File);
            begin
               AUnit.Assertions.Assert
                 (Ricemath_Fixture.Row_Count (Tab) = E.Rows,
                  "row count of " & File);
               AUnit.Assertions.Assert
                 (Ricemath_Fixture.Column (Tab, "item") = 1
                  and then Ricemath_Fixture.Column (Tab, "k") > 5,
                  "columns of " & File);
            end;
         end loop;
      end loop;
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path : constant String := "target/ada/bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
      Tab  : constant Character := Character'Val (9);
      Seen : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & Tab & "b");
      Ada.Text_IO.Put_Line (File, "1" & Tab & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         declare
            Unused : constant Ricemath_Fixture.Table :=
              Ricemath_Fixture.Read (Path);
         begin
            null;
         end;
      exception
         when E : Ricemath_Fixture.Fixture_Error =>
            Seen :=
              Ada.Exceptions.Exception_Message (E)
              = Path & ": line 4 has 1 fields, want 2";
      end;
      AUnit.Assertions.Assert (Seen, "a bad row names its line");
   end Test_Bad_Row;

   procedure Test_Parse_Within (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V : Long_Float;
      P : Boolean;
   begin
      Ricemath_Fixture.Parse ("NaN", V, P);
      AUnit.Assertions.Assert (P and then V /= V, "nan");
      Ricemath_Fixture.Parse ("-inf", V, P);
      AUnit.Assertions.Assert
        (P and then V < 0.0 and then V * 0.5 = V, "-inf");
      Ricemath_Fixture.Parse ("*", V, P);
      AUnit.Assertions.Assert (not P, "star");
      Ricemath_Fixture.Parse ("2.5e-3", V, P);
      AUnit.Assertions.Assert (P and then V = 0.0025, "number");
      AUnit.Assertions.Assert
        (Ricemath_Fixture.Within (1.0, 1.0 + 4.0e-16, 4.0, 2.0e-16, 1.0),
         "inside tolerance");
      AUnit.Assertions.Assert
        (not Ricemath_Fixture.Within (1.0, 1.1, 4.0, 2.0e-16, 1.0),
         "outside tolerance");
   end Test_Parse_Within;

   procedure Test_Hypot (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Math is new Ricemath_Sections.Libm (Long_Float);
      use Math;
      Big : constant Long_Float := 1.0E300;
   begin
      AUnit.Assertions.Assert (Hypot (3.0, 4.0) = 5.0, "3 4 5");
      AUnit.Assertions.Assert (Hypot (-4.0, 3.0) = 5.0, "sign");
      AUnit.Assertions.Assert (Hypot (0.0, -7.0) = 7.0, "zero");
      AUnit.Assertions.Assert
        (Ricemath_Fixture.Within
           (Hypot (3.0 * Big, 4.0 * Big),
            5.0 * Big,
            32.0,
            Long_Float'Model_Epsilon,
            5.0 * Big),
         "no overflow");
      AUnit.Assertions.Assert
        (Ricemath_Fixture.Within
           (Hypot (3.0E-300, 4.0E-300),
            5.0E-300,
            32.0,
            Long_Float'Model_Epsilon,
            5.0E-300),
         "no underflow");
      AUnit.Assertions.Assert
        (Hypot (Long_Float'Value ("1.0E308") * 10.0, 1.0) > Long_Float'Last,
         "inf");
   end Test_Hypot;

   generic
      type Real is digits <>;
   procedure Check_Math;

   procedure Check_Math is
      package Math is new Ricemath_Sections.Libm (Real);
      use Math;
      procedure Near (Got, Want : Real) is
      begin
         AUnit.Assertions.Assert
           (Ricemath_Fixture.Within
              (Long_Float (Got),
               Long_Float (Want),
               32.0,
               Long_Float (Real'Model_Epsilon),
               Long_Float (Real'Max (1.0, abs Want))),
            "elementary helper value" & Long_Float'Image (Long_Float (Got)));
      end Near;
   begin
      --  Values from the Rust Float tests and Go principal/rotation helpers.
      Near (Sqrt (4.0), 2.0);
      Near (Sin (0.0), 0.0);
      Near (Cos (0.0), 1.0);
      Near (Atan2 (0.0, 1.0), 0.0);
      Near (Atan2 (1.0, 0.0), Pi * 0.5);
      Near (Atan2 (0.0, 0.0), 0.0);
      Near (Atan2 (0.0, Real'Copy_Sign (0.0, -1.0)), Pi);
      Near (Atan2 (Real'Copy_Sign (0.0, -1.0), -1.0), -Pi);
      Near (Atan2 (1.0, -1.0), Pi * 0.75);
      Near (Atan2 (-1.0, -1.0), -Pi * 0.75);
      Near (Hypot (3.0, 4.0), 5.0);
      Near (Hypot (0.0, 0.0), 0.0);
      Near (Exp (0.0), 1.0);
      Near (Tanh (0.0), 0.0);
      Near (Mul_Add (2.0, 3.0, 1.0), 7.0);
      AUnit.Assertions.Assert
        (Mul_Add (1.0 + Epsilon, 1.0 - Epsilon, -1.0) = -(Epsilon * Epsilon),
         "one rounding in multiply-add");
      Near (From_F64 (0.1), 0.1);
      Near (From_U32 (7), 7.0);
      Near (Real (To_F64 (0.5)), 0.5);
      Near (Absolute (-2.5), 2.5);
      Near (Epsilon, Real'Model_Epsilon);
      AUnit.Assertions.Assert
        (Is_Finite (Max) and not Is_Nan (Min_Positive), "finite constants");
      declare
         V : Long_Float;
         P : Boolean;
      begin
         Ricemath_Fixture.Parse ("nan", V, P);
         AUnit.Assertions.Assert (Is_Nan (From_F64 (V)), "NaN flag");
         Ricemath_Fixture.Parse ("inf", V, P);
         AUnit.Assertions.Assert
           (not Is_Finite (From_F64 (V)), "infinite flag");
      end;
      for I in 1 .. 4 loop
         declare
            X : constant Real := Real (I) * 0.5;
         begin
            Near (Sin (X)**2 + Cos (X)**2, 1.0);
            Near (Hypot (X, X), X * Sqrt (2.0));
            Near (Tanh (X), (Exp (2.0 * X) - 1.0) / (Exp (2.0 * X) + 1.0));
         end;
      end loop;
   end Check_Math;

   procedure Test_Math (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check_Float is new Check_Math (Float);
      procedure Check_Long is new Check_Math (Long_Float);
   begin
      Check_Float;
      Check_Long;
   end Test_Math;

   procedure Check_Replay_File (Path : String; Eps : Long_Float) is
      use Ricemath_Fixture;
      Tab     : constant Table := Read (Path);
      V       : Long_Float;
      P       : Boolean;
      Checked : Natural := 0;
   begin
      for R in 1 .. Row_Count (Tab) loop
         if Field (Tab, R, Column (Tab, "error")) = "-" then
            for C in 6 .. Column (Tab, "k") - 1 loop
               declare
                  Name : constant String := Field_Name (Tab, C);
               begin
                  Parse (Field (Tab, R, C), V, P);
                  AUnit.Assertions.Assert
                    (Matches (Tab, R, Name, V, Eps, P),
                     "replay " & Path & R'Image & " " & Name);
                  if P
                    and then V > 0.0
                    and then (Name = "area" or else Name = "j")
                  then
                     AUnit.Assertions.Assert
                       (not Matches (Tab, R, Name, V * 2.0, Eps),
                        "reject wrong " & Path & R'Image & " " & Name);
                  end if;
               end;
            end loop;
            Checked := Checked + 1;
         end if;
      end loop;
      AUnit.Assertions.Assert (Checked > 0, "success rows replayed");
   end Check_Replay_File;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Fixture;
      Tab : constant Table := Read ("tests/fixtures/sections.tsv");
      V   : Long_Float;
      P   : Boolean;
      package Math is new Ricemath_Sections.Libm (Long_Float);
   begin
      --  Given all six files, replay fields with each type's epsilon.
      for I in 1 .. 3 loop
         declare
            Base : constant String :=
              (case I is
                 when 1      => "sections",
                 when 2      => "torsion",
                 when others => "plastic");
         begin
            Check_Replay_File
              ("tests/fixtures/" & Base & ".tsv", Long_Float'Model_Epsilon);
            Check_Replay_File
              ("tests/fixtures/" & Base & "_f32.tsv",
               Long_Float (Float'Model_Epsilon));
         end;
      end loop;
      for R in 1 .. Row_Count (Tab) loop
         if Field (Tab, R, Column (Tab, "error")) = "-"
           and then Field (Tab, R, Column (Tab, "theta")) /= "*"
         then
            Parse (Field (Tab, R, Column (Tab, "theta")), V, P);
            AUnit.Assertions.Assert
              (Matches
                 (Tab, R, "theta", V + Math.Pi, Long_Float'Model_Epsilon),
               "angle wraps by pi");
            Parse (Field (Tab, R, Column (Tab, "area")), V, P);
            AUnit.Assertions.Assert
              (not Matches (Tab, R, "area", V * 2.0, Long_Float'Model_Epsilon),
               "reject wrong area");
            exit;
         end if;
      end loop;
      Parse ("inf", V, P);
      AUnit.Assertions.Assert
        (not Within (V, 1.0, 32.0, Long_Float'Model_Epsilon, V),
         "infinity cannot match a finite result");
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Error_Texts'Access, "Error texts equal the Rust text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Access, "Constants and structs, both float types");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Row_Counts'Access, "Row counts equal the Go reader");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Access, "A bad row names its line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Parse_Within'Access, "Parse and Within");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Hypot'Access, "Scaled hypot");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Math'Access, "Float helpers, both float types");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Access, "Replay uses each row tolerance");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Sections");
   end Name;
end Ricemath_Tests;
