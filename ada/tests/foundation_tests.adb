with Ada.Command_Line;
with AUnit.Assertions;
with Ricemath_Sections;
with Ricemath_Sections.Single;
with Ricemath_Sections.Double;

--  AUnit uses dispatch and heap storage outside SPARK.

package body Foundation_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ricemath_Sections;

   procedure Errors (Item : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Constants (Item : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Errors (Item : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (Item);
   begin
      --  Given every error, then formatting equals Rust Display text.
      Assert
        (Text ((Invalid_Input, 5, 1, "width", "x")) = "invalid input width: x",
         "invalid input text");
      Assert
        (Text ((Too_Few_Vertices, 0, 0, 2))
         = "a polygon needs at least 3 vertices, got 2",
         "count text");
      Assert
        (Text ((Too_Few_Vertices, 0, 0, 0))
         = "a polygon needs at least 3 vertices, got 0",
         "zero count");
      Assert (Text ((Zero_Area, 0, 0)) = "the area is 0", "zero area text");
      Assert
        (Text ((Out_Of_Range, 3, 0, "ixx"))
         = "result ixx is out of the range of the float type",
         "range text");
      Assert (Text ((Success, 0, 0)) = "", "success text");
   end Errors;

   generic
      type Real is digits <>;
   procedure Check_Real (Actual, Expected : Real; Message : String);

   procedure Check_Real (Actual, Expected : Real; Message : String) is
   begin
      Assert (Actual = Expected, Message);
   end Check_Real;

   procedure Constants (Item : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (Item);
      package S renames Ricemath_Sections.Single;
      package D renames Ricemath_Sections.Double;
      procedure Check_S is new Check_Real (Float);
      procedure Check_D is new Check_Real (Long_Float);
      procedure Check_Integer (Actual, Expected : Positive);
      procedure Check_Integer (Actual, Expected : Positive) is
      begin
         Assert (Actual = Expected, "integer constant");
      end Check_Integer;
   begin
      --  Given both instances, then constants equal the Rust values.
      Assert (Version = Ada.Command_Line.Argument (1), "Cargo version");
      Check_S (S.Zero, 0.0, "Float zero");
      Check_S (S.One, 1.0, "Float one");
      Check_S (S.Two, 2.0, "Float two");
      Check_S (S.Half, 0.5, "Float half");
      Check_D (D.Zero, 0.0, "Long_Float zero");
      Check_D (D.One, 1.0, "Long_Float one");
      Check_D (D.Two, 2.0, "Long_Float two");
      Check_D (D.Half, 0.5, "Long_Float half");
      Check_S (S.Pi, 3.14159265358979323846, "Float pi");
      Check_D (D.Pi, 3.14159265358979323846, "Long_Float pi");
      Check_S (S.Epsilon, 2.0**(-23), "Float epsilon");
      Check_D (D.Epsilon, 2.0**(-52), "Long_Float epsilon");
      Check_S (S.Min_Positive, 2.0**(-126), "Float smallest normal");
      Check_D (D.Min_Positive, 2.0**(-1022), "Long_Float smallest normal");
      Check_S (S.Max, 16#0.ffffff#E+32, "Float largest finite");
      Check_D (D.Max, 16#0.fffffffffffff8#E+256, "Long_Float largest finite");
      Check_Integer (S.Mantissa_Digits, 24);
      Check_Integer (D.Mantissa_Digits, 53);
      Check_Integer (Batch_Chunk, 64);
   end Constants;

   overriding
   procedure Register_Tests (Item : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (Item, Errors'Access, "Rust error texts");
      Register_Routine (Item, Constants'Access, "Rust constants: both types");
   end Register_Tests;

   overriding
   function Name (Item : Test) return AUnit.Message_String is
      pragma Unreferenced (Item);
   begin
      return AUnit.Format ("Ada foundation");
   end Name;
end Foundation_Tests;
