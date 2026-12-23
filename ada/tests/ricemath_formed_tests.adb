with Ada.Text_IO;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Ricemath_Sections.Formed;

package body Ricemath_Formed_Tests is
   use AUnit.Assertions;
   generic
      type Real is digits <>;
   procedure Replay (Kind : String);
   procedure Replay (Kind : String) is
      package F is new Ricemath_Sections.Formed (Real);
      use F;
      use Ada.Strings.Fixed;
      type Reals is array (Positive range <>) of Real;
      procedure File_Check (Path : String; Fillet : Boolean; Count : Natural) is
         Input : Ada.Text_IO.File_Type;
         Rows : Natural := 0;
      begin
         Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (Input) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (Input);
               Pos : Positive := Line'First;
               function Word return String is
                  Start : Positive;
               begin
                  while Pos <= Line'Last and then
                    (Line (Pos) = ' ' or Line (Pos) = ASCII.HT) loop
                     Pos := Pos + 1;
                  end loop;
                  Start := Pos;
                  while Pos <= Line'Last and then
                    Line (Pos) /= ' ' and Line (Pos) /= ASCII.HT loop
                     Pos := Pos + 1;
                  end loop;
                  return Line (Start .. Pos - 1);
               end Word;
            begin
               if Line'Length > 0 and then Line (1) /= '#' then
                  declare
                     K : constant String := Word;
                     Shape : constant String := Word;
                     Case_Id : constant String := Word;
                     V : Reals (1 .. 11);
                     R : Section_Result;
                  begin
                     if K = Kind then
                        for X of V loop
                           X := Real'Value (Word);
                        end loop;
                        if Fillet and Shape = "channel" then
                           R := Channel_Filleted (V (1), V (2), V (3), V (4), V (5));
                        elsif Fillet and Shape = "tee" then
                           R := Tee_Filleted (V (1), V (2), V (3), V (4), V (5));
                        elsif Fillet then
                           R := Angle_Filleted (V (2), V (1), V (3), V (5));
                        elsif Shape = "i" then
                           R := IShape_Symmetric_Tapered (V (1), V (2), V (3), V (4), V (5));
                        else
                           R := Channel_Tapered (V (1), V (2), V (3), V (4), V (5));
                        end if;
                        Assert (R.Ok, Path & Shape & Case_Id & " result");
                        declare
                           S : constant Geometry.Values.Section := R.Value;
                           Got : constant Reals := [S.Area, S.Cx, S.Cy, S.Ixx, S.Iyy, S.Ixy];
                           Scale : Real;
                        begin
                           for I in Got'Range loop
                              Scale := (if I = 6 then S.Polar else abs V (I + 5));
                              Assert (abs (Got (I) - V (I + 5)) <=
                                      128.0 * Real'Model_Epsilon * Scale,
                                      Kind & Shape & Case_Id & I'Image);
                           end loop;
                        end;
                        Rows := Rows + 1;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (Input);
         Assert (Rows = Count, "reference row count");
      end File_Check;
   begin
      File_Check ("tests/data/fillets.tsv", True, 21);
      File_Check ("tests/data/tapered.tsv", False, 14);
      Assert (not Channel_Filleted (10.0, 6.0, 1.0, 0.5, -1.0).Ok, "channel radius");
      Assert (not Tee_Filleted (10.0, 6.0, 1.0, 0.5, 2.75).Ok, "tee radius");
      Assert (not Angle_Filleted (6.0, 10.0, 0.5, -1.0).Ok, "angle radius");
      Assert (not IShape_Symmetric_Tapered (10.0, 6.0, 1.0, 0.5, 5.0).Ok, "I slope");
      Assert (not Channel_Tapered (10.0, 6.0, 1.0, 0.5, -0.1).Ok, "channel slope");
   end Replay;

   --  Given generated references, when native constructors run, then both types agree.
   procedure References (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Single is new Replay (Float);
      procedure Double is new Replay (Long_Float);
   begin
      Single ("f32");
      Double ("f64");
   end References;
   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, References'Access, "formed reference files and invalid inputs");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("formed");
   end Name;
end Ricemath_Formed_Tests;
