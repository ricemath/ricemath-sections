with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Sections;
with Ricemath_Sections.Errors;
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
      AUnit.Assertions.Assert (Batch_Chunk = 64, "Batch_Chunk");
      AUnit.Assertions.Assert (not SF.Zpx.Present, "Float Zpx absent");
      AUnit.Assertions.Assert (not SL.Zpy.Present, "Long_Float Zpy absent");
      AUnit.Assertions.Assert (SF.Area = 0.0 and SL.Area = 0.0, "defaults");
      AUnit.Assertions.Assert (Index (Version, ".") = 2, "Version shape");
   end Test_Constants;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Error_Texts'Access, "Error texts equal the Rust text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Access, "Constants and structs, both float types");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Sections");
   end Name;
end Ricemath_Tests;
