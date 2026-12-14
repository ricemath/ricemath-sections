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
      --  Given every error, when formatted, then Rust Display text is returned.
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

   procedure Constants (Item : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (Item);
      package S renames Ricemath_Sections.Single;
      package D renames Ricemath_Sections.Double;
   begin
      --  Given both instances, when read, then constants equal Rust values.
      Assert (Version = "0.1.1", "crate version");
      Assert
        (S.Zero = 0.0 and S.One = 1.0 and S.Two = 2.0 and S.Half = 0.5,
         "Float exact constants");
      Assert
        (D.Zero = 0.0 and D.One = 1.0 and D.Two = 2.0 and D.Half = 0.5,
         "Long_Float exact constants");
      Assert (S.Pi = Float (16#1.921fb54442d18#E+0), "Float pi");
      Assert (D.Pi = 16#1.921fb54442d18#E+0, "Long_Float pi");
      Assert (S.Epsilon = 2.0**(-23) and D.Epsilon = 2.0**(-52), "epsilon");
      Assert
        (S.Min_Positive = 2.0**(-126) and D.Min_Positive = 2.0**(-1022),
         "smallest normal");
      Assert
        (S.Max = 16#0.ffffff#E+32 and D.Max = 16#0.fffffffffffff8#E+256,
         "largest finite");
      Assert
        (S.Mantissa_Digits = 24 and D.Mantissa_Digits = 53,
         "significand bits");
      Assert (Batch_Chunk = 64, "batch chunk");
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
